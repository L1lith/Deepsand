# Architecture

Deepsand runs [DeepCode](https://github.com/lessweb/deepcode-cli) inside a Docker
container and makes it impossible for that container to reach anything the
operator did not explicitly share.

Three processes are involved, and it is worth being precise about which one is
allowed to decide what.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ HOST                                                                         │
│                                                                              │
│   ┌───────────────────────────┐        ┌──────────────────────────────────┐  │
│   │ Deepsand desktop (Tauri)  │        │ deepsandctl (headless)           │  │
│   │  SolidJS UI  ──IPC── Rust │        │  same core, no display           │  │
│   └─────────────┬─────────────┘        └────────────────┬─────────────────┘  │
│                 │                                       │                    │
│                 └──────────────┬────────────────────────┘                    │
│                                ▼                                             │
│                    ┌───────────────────────┐                                 │
│                    │ deepsand-core (Rust)  │  ← the only place policy lives  │
│                    │  paths / policy       │                                 │
│                    │  store / broker       │                                 │
│                    │  proxy / session      │                                 │
│                    └───────┬───────────────┘                                 │
│                            │ docker run (one argv, no shell)                 │
│        ┌───────────────────┴────────────────────┐                            │
│        │ bind mounts            │ spool dirs     │ named volume               │
│        ▼                        ▼                ▼                            │
│  ┌───────────────────────────────────────────────────────────────┐           │
│  │ SANDBOX CONTAINER                                             │           │
│  │  entrypoint.sh  → settings, egress rules, setpriv drop        │           │
│  │  deepcode (uid 1000, no capabilities)                         │           │
│  │    └─ MCP server: deepsand-mcp-bridge.mjs                     │           │
│  └───────────────────────────────────────────────────────────────┘           │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Where the rules live

| Concern | Enforced by | Notes |
| --- | --- | --- |
| Which host paths may ever be mounted | `crates/deepsand-core/src/paths.rs` | Symlinks resolved first, then a denylist of system, credential and Deepsand-own directories. |
| What the container is allowed to be | `crates/deepsand-core/src/policy.rs` | Emits the one and only `docker run` argv. Refuses to build a weakened one. |
| Privilege and filesystem hardening at runtime | `runtime/bin/entrypoint.sh` | Materialises settings, drops every capability and the bounding set, `exec`s as uid 1000. |
| Network policy | `runtime/bin/netfilter.sh` | Kernel rules inside the container's own net namespace, installed before the drop. |
| The permission protocol | `runtime/bin/deepsand-mcp-bridge.mjs` + `crates/deepsand-core/src/broker.rs` | The sandbox can *ask*; only the host can *answer*. |
| Allowlist egress | `crates/deepsand-core/src/proxy.rs` | Hostname allowlist, host-side DNS, private-address refusal. |

The GUI contains no policy. That is deliberate: it means the desktop app and the
headless CLI cannot drift apart, and a reviewer can read the whole boundary in
four files.

## Starting a sandbox

1. **Validate.** The workspace and every grant are canonicalised (symlinks
   resolved) and run through the path guards. This happens again at plan time,
   not only when the user clicks, so a grant recorded before a policy change can
   never be honoured afterwards.
2. **Generate.** `deepsand-core::settings` writes three files into Deepsand's
   private data directory (never the user's project):
   - `config/settings.json` — the DeepCode configuration, including the MCP
     server entry and the merged credential resolution.
   - `config/AGENTS.md` — standing instructions that tell the contained model how
     its sandbox behaves and how to ask for more.
   - `state/sandbox.json` + `state/grants.json` — what the sandbox is allowed to
     know about itself.
3. **Plan.** `policy::plan_run` produces the argv. If anything is unsafe it
   returns an error instead of a plan.
4. **Run.** `docker run` is spawned under a real PTY (ConPTY on Windows), and the
   PTY is what the terminal pane renders. The host broker thread starts watching
   the request spool.

## The permission protocol

Two directories, and the difference between them is the entire security model:

| Host | Container | Mode |
| --- | --- | --- |
| `<data>/projects/<id>/ipc/requests` | `/deepsand/ipc/requests` | **read-write** |
| `<data>/projects/<id>/ipc/responses` | `/deepsand/ipc/responses` | **read-only** |
| `<data>/projects/<id>/state` | `/deepsand/state` | **read-only** |

The sandbox can write a request. It cannot write an answer, because the answer
directory is mounted read-only. It can only ever ask.

A request is produced by `runtime/bin/deepsand-mcp-bridge.mjs`, which DeepCode
spawns as an MCP server. The bridge publishes `<id>.json` atomically and polls
for a reply.

```
model                bridge               spool                Deepsand             operator
  │                    │                    │                      │                   │
  ├─ mcp__deepsand__ ─▶│                    │                      │                   │
  │  request_directory │                    │                      │                   │
  │  _access           ├─ write req.json ──▶│                      │                   │
  │                    │                    ├─ poll (400 ms) ─────▶│                   │
  │                    │                    │                      ├─ dialog ─────────▶│
  │                    │                    │                      │◀─ allow/deny ─────┤
  │                    │◀─ read resp.json ──┤◀─ write resp.json ───┤                   │
  │◀─ "APPROVED, at    │                    │                      │                   │
  │    /grants/brand" ─┤                    │                      │                   │
```

Two details follow from how DeepCode is built:

* **MCP `tools/call` is capped at 60 s, except the prompt tools.** The image's
  `prompt-timeout-exempt` patch (`runtime/bin/patch-deepcode-mcp-timeout.mjs`) sets
  `timeoutMs = 0` for `deepsand_present_html`, `deepsand_show_image` and the
  `deepsand_request_*` tools, and `McpClient.sendRequest` treats zero as no timer. The
  bridge's production `DEEPSAND_WAIT_MS=0` waits for the answer in that same call. A
  positive budget still returns `PENDING` with a request id for
  `deepsand_check_request`; a `notifications/cancelled` withdraws the request.
* **Bind mounts cannot be added to a live container.** So an approval recreates
  the container. Session state lives in a named volume at
  `/home/deepcode/.deepcode`, and DeepCode's `--last` flag resumes the previous
  session for that project. `--last` calls `process.exit(1)` when there is no
  session, so Deepsand *verifies* the session index exists in the volume before
  using it.

## The two prompts

The bridge exposes one request tool per kind of need. The two prompts the product
was built around are the first two; the rest are the same decision with different
targets.

| Tool | Dialog |
| --- | --- |
| `deepsand_request_directory_access` | **"DeepCode is trying to access C:\\Users\\me\\Documents\\brand"** — the sandbox named a path, so the dialog shows that exact path. |
| `deepsand_request_resource` | **"DeepCode is requesting access to the my-website repo"** — the sandbox knows *what* but not *where*, so the operator gets a folder picker. It is told only where the result appears inside itself, never the host path. |
| `deepsand_request_network_access` | **"DeepCode is asking to reach registry.npmjs.org"** — the operator sees the destination and the command that failed. |
| `deepsand_request_tool` | **"DeepCode is asking for a tool: puppeteer"** — the dialog shows the catalogue's own description, and an approval means the next image build installs it. |
| `deepsand_request_packages` | **"DeepCode is asking for Debian packages: graphviz"** — installed as root by the next image build. |
| `deepsand_request_secret` | The operator supplies or confirms the name and value; the value is handed back to the sandbox. |
| `deepsand_sandbox_info` | Not a prompt: lets the model see what it can currently reach instead of guessing or hunting. |
| `deepsand_list_tools` | Not a prompt: enumerates the host's tool catalogue with descriptions, installed status, availability and cost. The host writes it into the read-only snapshot, so the list cannot drift from the Tools panel. |
| `deepsand_present_html` | Not a permission prompt: shows a sanitised, scriptless static preview with native buttons, text fields or a `questions` form. Off unless the project enables it; the operator can close it or block the capability. |
| `deepsand_show_image` | Not a permission prompt: shows one validated image or a carousel of up to 12, from the workspace or a grant, with optional captions, native actions or a `questions` form. Off unless the project enables it. |
| `deepsand_check_request` | Not a prompt: collects a late answer for a permission request or a presentation. |
| `deepsand_list_requests` | Not a prompt: lists requests and where each one stands, for a call that timed out. |

A presentation is not a permission decision, but it is still a question the agent is
waiting on: while its panel is open the sandbox is held exactly as it is for a permission
dialog, and it is thawed when the operator submits, closes or blocks it. `questions` is
shorthand for a series of text fields; the panel submits their values together, and a
text-only form gets one Send button.

A path named in a request is only ever used to *prefill* a dialog. Whatever the
operator approves is validated from scratch on the host.

## Idle handling

Idleness is a resource decision, not a security one, and it has two stages in
`deepsand_core::idle`.

After five quiet minutes a live sandbox is paused with `docker pause`. The rule needs both the
operator's own quiet clock and a fresh activity report from the patched CLI saying the prompt is
waiting; a missing, stale or busy report means the sandbox stays awake. An open permission or
presentation popup uses the request's own `created_at` as its clock once the operator has been
quiet: the agent is blocked on the operator rather than working, and the idle reason must not be
lost just because a dialog is on screen. `note_popup_activity` resets the quiet clock on pointer
and key events inside a popup, so reading or filling in a long form is not mistaken for being
away. The report is written to `/deepsand/ipc/requests/activity/agent.json` by
`runtime/bin/patch-deepcode-activity.mjs`. It is a hint the sandbox can write, so it decides no
permission, mount or network rule, and the host fails closed. The first keystroke thaws the
sandbox before the byte is written; a permission or presentation freeze is untouched, because
only the idle reason can be taken back by input.

After thirty quiet minutes with no active session, no start and no build in flight, every
idle-paused session is stopped deliberately and Docker Desktop itself is stopped to free its
VM. A running container the app cannot account for -- another app's, another Deepsand instance
or an orphan -- keeps the VM alive. `docker_status` reports the stop as `idle_sleep` rather
than an unreachable daemon, and `start_session_impl` starts Docker Desktop again before it
plans a Run.

The explicit quit actions reuse that machinery. **Quit to Desktop** and the tray's **Quit** set
a request when `AppSettings::stop_docker_on_quit` is on (the default);
`shutdown_cleanup` claims it once, after every session and orphan is stopped, then stops Docker
Desktop only if the probe says it is the running Desktop and the container inventory is empty.
The same unaccounted-container guard applies as in the idle stage, because `docker desktop stop`
ends every container on the machine. The stop is waited on for fifteen seconds, so a closed
window cannot sit behind a Docker command, and the same `idle-docker-stopped` marker makes the
next launch report `idle_sleep` and start Docker Desktop on the first Run. An update restart
never sets the request: it exits and reopens in place, and taking the VM down for that would be
a restart nobody asked for.

A waiting popup is not a reason to keep the VM alive. Before the session is stopped, its request
ids are written to a host-only deferred sidecar, and the request files stay in the spool
because only answering or closing removes one. The next Run resumes the last conversation, the
broker re-announces the request as `deferred`, and the popup says it was restored. Answering it
writes the normal response and queues a replay prompt; once the resumed CLI is at a non-busy
prompt, the app sends `deepsand_check_request <id>` as a user turn. The old MCP call cannot be
replayed, but the answer reaches the same conversation instead of vanishing. A request file
writable by the sandbox cannot claim `deferred`; only the sidecar can.

## Secret redaction

`deepsand_core::redaction` builds an exact-value matcher from a project's secrets, the app-wide
model key and the project's override key. It matches the raw value, the JSON-escaped form and
URL/form encodings, longest first, and ignores values shorter than eight characters. The host
uses it on text files it copies into the sandbox; workspace files are never rewritten, because
that would modify the operator's project.

The image's `patch-deepcode-redact-model.mjs` wraps DeepCode's OpenAI `fetch` and rewrites only
the request body before TLS. It reads `deepsandRedactionNames` from the generated settings --
names only -- and the corresponding values from the environment, plus `env.API_KEY`. The
Authorization header is not touched. `PENDING`, permission decisions and the audit trail are
separate controls. This is accident reduction: transformed values, short values, binary files
and other HTTP clients remain outside it.

## Network policy

| Mode | Container flags | Effect |
| --- | --- | --- |
| `internet` (default) | `--cap-add=NET_ADMIN` | Public internet reachable. RFC1918, loopback, link-local, CGNAT, multicast and reserved ranges rejected at the kernel, except DNS to the configured resolvers. |
| `none` | normal bridge + in-container rules limited to the proxy | Only the model API is reachable. `--network=none` was dropped deliberately: with no interfaces the sandbox could not reach the proxy on the host, so it could not reach its own model API and the mode was unusable. |
| `restricted` | project bridge network + `DEEPSAND_PROXY_ADDR` | Only the Deepsand allowlist proxy is reachable. The proxy resolves names itself and refuses anything landing in private address space. |
| `full` | neither | No restriction, including the host's own services. |

The default exists because "the local network" is exactly where the interesting
things are: the host's own services, the router's admin page, and cloud metadata
at `169.254.169.254`.

## Why filesystem isolation is the strong guarantee

Everything above is policy, and policy can be argued with. The filesystem
containment is not policy: inside the container, the host's filesystem *does not
exist*. There is no path, no symlink and no mount that reaches it, because
Docker never gave the container a reference to it.

The concrete consequences:

* A symlink inside a shared directory pointing at `../../..` resolves inside the
  container's own mount namespace. There is nothing there.
* A path traversal in a file read escapes a mount only if a mount exists to
  escape to. There is no mount onto the host.
* The docker socket is not mounted, so the sandbox cannot ask the daemon for a
  new container with different flags. `policy.rs` additionally refuses to build a
  plan containing anything socket-shaped, as a defence against a future bug.
* The `:ro` on the response spool means the sandbox cannot forge an approval even
  though it can write files next to it.

See [SECURITY.md](SECURITY.md) for the escape analysis and the known limits.
