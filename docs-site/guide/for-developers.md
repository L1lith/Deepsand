---
title: Under the hood
description: Architecture, isolation, permission flow, networking, and the command-line tools behind Deepsand.
---

# Under the hood

This page is for developers who want the technical shape of the system. If you are looking for a plain-language explanation, start with [What is Deepsand?](./what-is-deepsand).

## Architecture

Deepsand is a Tauri desktop app with three main layers:

- **The window** is a SolidJS interface. It renders state and sends intents; it does not decide policy.
- **The Tauri layer** exposes desktop commands and translates the same command surface to a loopback HTTP server for remote clients.
- **`deepsand-core`** owns the rules. Path validation, the `docker run` plan, the permission broker, the egress proxy, the encrypted secret store, and the state store all live there.

The desktop app and the command-line driver `deepsandctl` use the same core, so they cannot drift apart on a security decision.

## Agent previews

The MCP bridge exposes two display tools when the project's resolved mode enables them: `deepsand_present_html` for a static page and `deepsand_show_image` for one image or a carousel. `deepsand_core::presentation` is the gate between the agent and the privileged window.

The module sanitises HTML, builds the iframe document and its CSP, resolves image paths inside `/workspace` or a grant, checks the image format and total size, and validates the action answer. The window renders the HTML in an empty-sandbox iframe and renders actions natively outside it. Both tools accept the same native controls: `actions` for buttons and text fields, and `questions` as shorthand for one optional comment or a series of questions. A presentation answer carries any typed values, the selected image index and count for a carousel, and it is data for the model rather than a permission decision.

The display tools are per-project tri-state capabilities (Default / Enabled / Disabled) and are not part of the permission-request queue. `Default` resolves through the custom global defaults first and Deepsand's built-in defaults second; image display's built-in default is on and HTML previews' is off. An explicit project answer wins over both. Blocking one stores the capability disabled for the project and answers any waiting presentation immediately.

## One project, one container

Each project gets its own Docker container and its own state volume. The project directory is mounted at `/workspace`; other host directories require explicit grants.

`policy::plan_run` builds the complete `docker run` argv in one place. The Activity tab shows that exact plan, including the mounts, capabilities, network mode and read-only paths.

The container is deliberately constrained:

- The root filesystem is read-only, with sized tmpfs mounts for `/tmp` and `/run`.
- The response spool and state directory are mounted read-only.
- Container-runtime sockets are rejected by name.
- Capabilities are dropped before DeepCode runs, and `no-new-privileges` is set.
- Container-runtime sockets and other forbidden mounts fail closed rather than producing a weaker plan.

## Idle, sleep and restored requests

Idleness is a resource decision in `deepsand_core::idle`, not a security one. Five quiet minutes pause the container; thirty quiet minutes with every sandbox already paused stop Docker Desktop. The first stage needs the operator's quiet clock and the activity report written by `runtime/bin/patch-deepcode-activity.mjs`. A pending popup uses the request's own RFC 3339 `created_at` as its clock when the operator has been quiet, and `note_popup_activity` resets that clock on pointer or key events inside a popup. Missing, stale or busy evidence means the sandbox stays awake.

The explicit quit paths reuse the same machinery. With `AppSettings::stop_docker_on_quit` on — the default — Quit to Desktop, the tray's Quit, and a real window close request a Docker Desktop stop; `shutdown_cleanup` claims that request once, after every session and orphan is gone, and refuses when the probe is not Docker Desktop or the container inventory is non-empty, because `docker desktop stop` ends every container on the machine. The request is a flag rather than an exit hook, so an update restart never sets it. A fifteen-second wait bounds the stop, and the same `idle-docker-stopped` marker makes the next launch report `idle_sleep` and start Docker Desktop on the first Run.

Before an idle session is stopped, `stop_broker` writes its unanswered request ids to a host-only `deferred-requests.json` sidecar. The request files stay in the spool. On the next Run the last conversation is resumed, the broker re-announces each request with `deferred: true`, and `deepsand_check_request` remains the collector. Answering a restored popup queues a replay prompt; once the CLI is at a non-busy prompt, the host submits it as a new user turn. The suspended MCP call itself is not replayed. A request file cannot claim `deferred`, and the sidecar lives in the state directory, which the sandbox sees read-only.

The activity report also carries `turnBusy`, separate from `busy`: `busy` includes background processes, while `turnBusy` excludes them, and `promptReady`, which is true only once a resumed session has finished loading and the prompt input is the active surface. A replay waits for `turnBusy` to clear and for `promptReady` (bounded), so a dev server left running does not stop the queued answer and a half-loaded TUI or native question form is never mistaken for a ready prompt. `spawn_session` marks any request already in the spool as deferred before the new CLI exists, so a crash that never ran `stop_broker` still delivers the operator's answer as a replay. The MCP timeout patch also filters Deepsand prompt tool calls out of DeepCode's trailing pending batch on resume, so the restored prompt is not re-executed and reopened after the operator answers it.

## Startup, auto-continue and container cleanup

Whether a project starts on launch (`auto_resume_on_launch` / per-project `resume_on_launch`) and whether a start continues its conversation (`auto_continue_on_start`, on by default, with a per-project override) are separate decisions. When `--last` is used, the start path reads DeepCode's `sessions-index.json` from the state volume through `Docker::volume_session_index` (a read-only `/bin/cat` throwaway container), selects the entry with the greatest `updateTime` and applies `deepsand_core::deepcode_state::auto_continue_skip`. Only `processing`, `pending` and `failed` get `/continue`; `completed`, `interrupted` and operator-waiting states do not, and an unreadable index skips rather than guessing. A restored popup answer, a request left in the spool, or a `manual-stop.json` marker (set by Ctrl+T, Esc, Stop, or terminating a GUI prompt) also skips the synthetic prompt. A restored prompt or popup answer is submitted only once `promptReady` reports the prompt input is ready, with the text and Enter sent separately and a bounded retry if the CLI coalesces them.

Container cleanup is serialised against starts. Startup orphan cleanup and the periodic sweep skip while `AppState::any_starting()` holds `begin_start`, and both take `AppState::cleanup_gate` before re-checking; the start path holds that gate around `check_host_sharing`. Removing a bind-mounted container while the sharing probe runs `docker create` + `docker cp` can wedge Docker Desktop's file-sharing layer, and the probe timeout would leave another stale container for the next launch. `Docker::remove_container` returns whether the container is actually gone, and a failed removal stops the sweep instead of spending a leash per container.

## Attachments, host health and terminal input

`attachments::dropped_file_dir` is the single rule for where a dropped file is copied: small files go to the RAM-backed `/tmp/deepsand-incoming`, while files above `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) go to `/home/deepcode/.deepcode/attachments` in the persistent state volume so a large upload cannot exhaust the container's memory. Files at or above 128 MiB are returned for confirmation first, and an outside-project and large-file warning are combined into one dialog. Uploads into a paused popup thaw the container only for the host copy; pasted or picked bytes are capped at 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` keeps an unsent prompt draft in refs across history navigation and parses xterm's modified Delete sequences so `Ctrl+Delete` and `Ctrl+Backspace` delete whole words in both the prompt and the free-text answer view. The window adds a floating find bar on `Ctrl+F` and routes typed keys to the terminal unless another text input owns the keyboard.

`deepsand_core::deepseek_pricing` owns DeepSeek's official host check and its UTC weekday peak windows; `get_deepseek_pricing` resolves a project's credentials the same way a start does, and the header chart converts those windows to local time. The peak marker and 12-hour formatting live in the window, so no extra provider credential or network request is involved.

On Windows, `host_health.rs` reads the build number, recent unexpected-shutdown events and the last bugcheck. `deepsandctl doctor` prints them, the app logs warnings at startup and shows a non-blocking warning dialog below Docker Desktop's supported build.

See [Desktop features](./desktop) for the operator-facing behaviour.

## Permissions

The sandbox can ask for more access, but it cannot grant it. A permission request is written to a spool; the host broker validates it and pauses the container. The operator sees the request and decides.

Approving a directory request recreates the container with the new bind mount and resumes the session. A refusal is one of two answers, and the model is told which: **Don't ask again** is final, while **Not now** declines this time and says the model may ask again later. A final refusal is stored on the project and enforced by the host: no mount is ever created for the path or anything under it, and a refused host becomes a deny rule covering its subdomains. Blocks are listed in Permissions and can be lifted there, because a decision with no way back is a trap rather than a choice.

A request for something the sandbox already has is refused with an explanation. There is no automatic approval path, because a silent approval would be consent the operator never gave.

DeepCode normally puts a 60-second limit on every MCP tool call. A prompt is a conversation, so the runtime patch `runtime/bin/patch-deepcode-mcp-timeout.mjs` exempts the permission and preview tools from that limit; every other MCP call keeps it. The same patch removes those prompt tools from `getTrailingPendingToolCallMessage`, so a resumed conversation treats a previously unanswered prompt call as interrupted instead of running it again. The bridge waits for the answer in the same call, and an interrupted turn sends `notifications/cancelled`, which withdraws the request so the popup cannot outlive its turn. `PENDING` and `deepsand_check_request` remain the fallback for a late answer and for restored popups.

## Secret redaction

`deepsand_core::redaction` builds an exact-value matcher from the project's secrets, the app-wide model key and a project's own key override. It matches the raw value, its JSON-escaped form and its URL/form-encoded forms, longest first, and ignores values shorter than eight characters.

The host applies it to text files it copies into the sandbox. Files already in the workspace are never rewritten. The image's `runtime/bin/patch-deepcode-redact-model.mjs` wraps DeepCode's OpenAI `fetch`, reads `deepsandRedactionNames` from the generated `settings.json`, and rewrites only the request body before TLS. The Authorization header is untouched, because it is what authenticates the model call.

This is accident reduction, not a boundary. It does not cover transformed values, very short values, binary or compressed files, another HTTP client, or a provider that already saw an earlier turn. `PENDING` and permission handling remain separate controls.

## Networking

Network policy has four modes:

| Mode | Behaviour |
| --- | --- |
| `none` | Only the model endpoint through the Deepsand egress proxy. |
| `allowlisted` | The model endpoint, the proxy, and named hosts, addresses and ports. |
| `internet` | Internet access, with local and private ranges blocked inside the container. |
| `full` | Internet access without the local-network block. |

A hostname entry is resolved by the proxy, which refuses private, loopback, link-local and reserved results. An address entry is enforced directly by the container, which is what lets a database client or other non-HTTP program connect. A named port is published on the host loopback only.

## Secrets and updates

Secrets are encrypted at rest with a key held by the operating system keystore. They are passed to the container through an environment file, never as a command-line value, and are injected only when the sandbox starts.

Release builds verify signed updates before installing them. The signing key is never stored in the repository.

## Command line

`deepsandctl` provides the headless surface:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` prints the exact `docker run` argv without starting a container, which is useful for reviewing a changed policy.

## Read more

- [The full security model](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Architecture notes](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [How the sandbox works](./security)
