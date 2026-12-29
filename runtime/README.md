# The sandbox runtime

This directory is the **inside** of the sandbox. Everything Deepsand claims about
containment is either enforced by the files here or by the mount list that
`crates/deepsand-core/src/policy.rs` builds against them.

```
runtime/
├─ Dockerfile                    the whole universe the sandbox can see
├─ deepcode-version.txt          the DeepCode CLI version this release pins
├─ bin/
│  ├─ entrypoint.sh              settings, egress rules, privilege drop, exec
│  ├─ netfilter.sh               the network policy, installed as root
│  ├─ ffdec.sh                   the JPEXS FFDec CLI, for exports MCP does not wrap
│  ├─ mcp-reverse.sh             starts mcp-reverse from its writable copy in the state volume
│  ├─ zero-breach.sh             the spyware triage CLI, with the image's indicator sets
│  ├─ patch-deepcode-ink.mjs     repaints one viewport where Ink rewrote the conversation
│  ├─ patch-deepcode-mentions.mjs  builds the @-index after the first frame, not during it
│  ├─ patch-deepcode-footer.mjs   keeps a running command to one footer line, input visible
│  ├─ patch-deepcode-activity.mjs reports when the prompt is waiting, for idle pausing
│  ├─ patch-deepcode-agents.mjs  publishes the agent tree/feeds and watches focus requests
│  ├─ patch-deepcode-mcp-status.mjs  defers DeepCode 0.8's MCP status callback until ready
│  ├─ patch-deepcode-mcp-timeout.mjs  lets prompt tools wait for the operator
│  ├─ patch-deepcode-redact-model.mjs  removes known secrets from model requests
│  ├─ patch-deepcode-session-images.mjs  strips compacted images and externalizes ReadImage
│  ├─ patch-deepcode-prompt-input.mjs  keeps unsent drafts across history and deletes words
│  ├─ patch-deepcode-update-dialogue.mjs  disables DeepCode's own upgrade prompt and npm check
│  └─ deepsand-mcp-bridge.mjs    the API DeepCode asks permission through
├─ skills/
│  ├─ deepsand-permissions/
│  │  └─ SKILL.md                playbook DeepCode loads when it needs access
│  ├─ deepsand-toolbox/
│  │  └─ SKILL.md                what tools this sandbox has and how to ask for one
│  ├─ deepsand-tasks/
│  │  └─ SKILL.md                task-queue workflow and multi-agent subagent delegation
│  ├─ deepsand-rea/
│  │  └─ SKILL.md                REA's playbook, installed only when rea is selected
│  ├─ deepsand-dejared/
│  │  └─ SKILL.md                Dejared's playbook, installed only when dejared is selected
│  ├─ deepsand-ffdec/
│  │  └─ SKILL.md                FFDec's playbook, installed only when ffdec is selected
│  ├─ deepsand-mcp-reverse/
│  │  └─ SKILL.md                mcp-reverse's playbook, installed only when it is selected
│  └─ deepsand-zero-breach/
│     └─ SKILL.md                the spyware triage playbook, installed only when it is selected
├─ seccomp-hardened.json         opt-in additive seccomp profile
└─ scripts/
   ├─ build-image.mjs            docker build with the configured tag
   ├─ test-mcp-bridge.mjs        drives the bridge against a simulated broker
   └─ make-icon.mjs              regenerates the app icon from code
```

## Building

```bash
node runtime/scripts/build-image.mjs                      # uses the tag in Deepsand's state
node runtime/scripts/build-image.mjs deepsand/runtime:dev # or an explicit tag
DEEPSAND_BUILD_ARGS="--build-arg INSTALL_BUILD_TOOLS=1" node runtime/scripts/build-image.mjs
```

`INSTALL_BUILD_TOOLS=1` adds `build-essential`, `python3` and `pkg-config`, which
roughly doubles the image. It is off by default because most projects install
their own toolchains, and a smaller image is a smaller attack surface.

### How the tool plan reaches the build

The app turns a project's tool selection into build arguments, and three of them are
**comma-separated lists**: `APT_PACKAGES`, `NPM_GLOBALS` and `CARGO_INSTALLS`. Commas
rather than spaces because a build argument is a single argv entry and needs no quoting.

The Dockerfile splits them **once**, at the top of the step that uses them, into the same
names. Do it there and not at each use. The apt branch used to expand `$APT_PACKAGES`
directly, so apt was handed the whole list as one package name:

```
E: Unable to locate package curl,git,jq,ripgrep,unzip,zip
```

Every project whose tools needed an apt package failed to build an image, in four
seconds, with an error that named none of this. `crates/deepsand-core/tests/runtime_dockerfile.rs`
now asserts the split happens before every use, so a new list-valued argument that
forgets to be split fails a unit test instead of a build. The same file is why a failed
build now reports the last lines of its own output.

## The container's startup sequence

`entrypoint.sh` runs as root for exactly three reasons, in this order:

1. **Materialise the settings.** `/etc/deepsand/settings.json` (mounted `:ro` from
   Deepsand's private data directory) is copied to
   `$HOME/.deepcode/settings.json`. Copying rather than mounting directly means
   the sandbox cannot write back to a host-owned file, and the home volume
   always ends up with a usable one. `/etc/deepsand/AGENTS.md` is handled the
   same way.
2. **Install the egress policy.** `netfilter.sh` runs in the container's own
   network namespace. This is *fail-closed*: if the rules cannot be installed the
   container exits rather than running with an open network, unless
   `DEEPSAND_NETFILTER_OPTIONAL=1` was set explicitly.
3. **Adopt the state volume.** A freshly created named volume is root-owned, so
   ownership is fixed before the drop.

Then it drops everything with

```
setpriv --reuid=1000 --regid=1000 --clear-groups \
        --inh-caps=-all --ambient-caps=-all --bounding-set=-all --no-new-privs
```

and `exec`s DeepCode. After that point nothing in the container can run
`iptables`, regain a capability, or become root.

## The TUI renderer patch

The installed CLI renders its TUI with Ink. Ink has a fallback for a frame that is as tall
as, or taller than, the terminal: clear the screen **and the scrollback**
(`ESC[2J ESC[3J ESC[H`) and rewrite the whole static conversation plus the live frame. The
fallback itself is necessary -- a frame taller than the viewport cannot be rewritten in place,
because its top is off screen and moving the cursor up clamps at the first row -- but as a
steady state it is catastrophic. A tall live frame (the process-output panel, a long prompt, a
session list) hits it on every status tick: the screen cannot be read or scrolled, the PTY sees
tens of megabytes of rewritten conversation, and the app's xterm has only one screen to show
for it.

`bin/patch-deepcode-ink.mjs` leaves the rule alone and replaces **what the repaint writes**: the
viewport only (`ESC[H ESC[2J`, never `ESC[3J`), the live frame's last `rows` lines when it is
taller than the screen -- the same lines upstream leaves visible -- and, when the frame fits
again, the last screenful of history above it, bottom-aligned. So a repaint costs one viewport,
never scrolls, and never writes the conversation twice. `--check` also proves the normal
(erase-and-rewrite) path is still byte-for-byte upstream's: only that one branch differs. The
same run undoes the earlier predicate-only patch, because a rebuild that cannot reach the
registry keeps the CLI copy the image already has.

The Dockerfile applies the patch after installing the CLI and then runs `--check`. If the
bundled renderer changes shape, `--apply` refuses and fails the build. Do not weaken that
failure into a warning: an unpatched image looks fine until the next tall view. `--self-test`
runs without the CLI and without Docker, and asserts the bytes: one screenful per repaint, no
scrollback wipe, no scrolling, and a repaint that does not grow with the conversation.

## The mention-index patch

The prompt's `@`-file completion index is built by walking the whole workspace, and upstream
builds it in the **initialiser of a `useState`** -- which runs during the component's first
render, so Ink has no frame to paint until the walk finishes. On a local filesystem that is
milliseconds. The workspace here is a Docker Desktop bind mount, where one directory entry costs
milliseconds: measured from inside a container, 39,192 entries took **2m35s**, and the CLI
painted nothing for the first ~90 seconds of a resume. The operator sees an empty pane with no
status bar and no cursor, and reasonably calls it a hang.

Three things are wrong there, and `bin/patch-deepcode-mentions.mjs` fixes each on its own terms:

* Starting empty is enough, because three lines below the initialiser upstream already runs the
  same scan in a mount effect. The first frame stops walking anything.
* The walk descends into dot-directories (`.toolchain`, `.cargo`, `.venv`, `.npm`), which are
  tool state rather than source. This workspace carries a 31,000-file `.toolchain`; the scan's
  cap is on *items* (20,000), so the toolchain consumed the budget and `ui/` and `crates/` were
  never indexed at all. `@` completion was slow *and* wrong. Hidden directories are now skipped
  except the ones that hold source (`.github`, `.vscode`, `.devcontainer`, `.storybook`,
  `.well-known`, `.deepcode`, `.claude`); hidden *files* are untouched, so `.env.example` is
  still offered.
* Upstream reran the scan on mount and on every busy-to-idle transition, and walked the whole
  workspace synchronously each time. The patched refresh caches entries for the same project root
  for 30 seconds, schedules the scan through `setTimeout(0)` only when a mention token actually
  needs the index, and clears the cache on busy instead of scanning again. Binary asset
  extensions (images, audio, video, fonts, archives, PDF, executables, object/library files)
  are skipped as well, so they cannot consume the 20,000-item budget.

The index is a completion aid, so skipping entries removes nothing from the sandbox: the model
can still read any path it names. `--apply` refuses a bundle it does not recognise, and also
refuses if the mount effect that fills the index has gone (starting empty would then leave it
empty forever). `--check` proves the installed copy carries all edits. `--self-test` runs the
scanner **from the file being patched** against a temporary tree: real source and
`.github/workflows` are found, a 300-file `.toolchain` and a hidden symlink are not, hidden
files still are, a binary PNG is skipped while `logo.svg` is kept, and the shipped noisy list
still applies.

## The busy-footer patch

While a tool runs, the prompt's footer shows `loadingText`. For a Bash call, upstream builds
that from `(elapsed) ${first.command}` -- the **whole** command, newlines included. A heredoc
that is 30 lines long therefore becomes a 30-line footer. That footer is taller than the
terminal, and because the prompt input is rendered just above it, the renderer's last-screenful
rule shows the footer's tail and pushes the input off the top of the screen: a wall of shell
script, no input box, and no `esc to interrupt` hint (upstream only shows that hint when there
is no loading text).

`bin/patch-deepcode-footer.mjs` collapses whitespace in the command before the footer is built,
so the footer is one line regardless of the command's shape; the footer's existing
`truncate-end` then truncates it horizontally. It also moves `esc to interrupt` in front of the
command, so the way out stays visible when the command is truncated. `--apply` refuses a bundle
whose `buildProcessLoadingText` or `busyStatusText` shape it does not recognise, and `--check`
proves the installed copy carries both edits. `--self-test` compiles the patched function from
the text that will be written and asserts that a 40-line command comes out as one line.

## The activity-report patch

The host pauses a sandbox that has been idle for five minutes, but the PTY cannot tell a model
thinking, a tool executing and a prompt waiting apart: all three are silence. `bin/patch-deepcode-activity.mjs`
adds an effect to the CLI's `App` component that writes
`/deepsand/ipc/requests/activity/agent.json` with `busy`, `turnBusy`, `promptReady`,
`activeStatus`, `subagentsActive`, `contextTokens`, the time that state began and a heartbeat
timestamp. The file sits in the already-writable request mount under a directory, so the request
scanner ignores it and no new mount is needed.

`busy` includes background processes and active background subagents, so a dev server or a
running subagent keeps the sandbox from being idle-paused. `turnBusy` excludes background
processes but includes active subagents. `promptReady` is the readiness signal for queued
prompts: it stays false until the startup resume effect has finished loading the session,
while a native question, permission or plan prompt owns the screen, while active subagents are
running, and while the main session is `waiting_for_agent`; a task-queue prompt also requires
`activeStatus != "waiting_for_agent"` and `subagentsActive == 0`. The host still requires
`turnBusy` to be false, so a background server does not block a replay. `contextTokens` is the
main session's active token count, reported for diagnostics, not policy. It is a resource
hint, never an authorisation. The sandbox can write it; it decides
no permission, mount or network rule, and a missing, stale or busy report means "do not
pause". A pending popup uses the request's own RFC 3339 `created_at` as its clock once the
operator has been quiet, and the host's `note_popup_activity` (called on pointer or key events
inside a popup) resets that clock; this is what lets a popup count as idle when it is ignored
without treating a question form the operator is filling in as absent. After thirty quiet
minutes, when every sandbox is already paused and no unaccounted-for container is running, the
host stops Docker Desktop and preserves any unanswered requests for replay.

`--apply` refuses a bundle whose `runningProcesses` state or startup effect shape it does not
recognise; `--check` proves the installed copy carries the effect and the startup gate;
`--self-test` runs the injected effect against a temporary directory and applies the patch to
a fixture twice.

## The agent-tree and focus patch

DeepCode runs subagents as sessions in one CLI process, so only one of them can be the live
terminal at a time. `bin/patch-deepcode-agents.mjs` adds two effects to the CLI's `App` component:

* the current tree is published to `/deepsand/ipc/requests/activity/agents.json`, and each
  session's bounded recent visible messages to `activity/feeds/<sessionId>.json` (at most 80
  events, text and descriptions capped, image payloads omitted);
* a host-written `/deepsand/state/agents/focus.json` request is watched every 350 ms. The state
  mount is read-only inside the container, so only the host can create it. The patch validates
  the session id, checks it against `sessionManager.listAgentTree`, and calls the CLI's own
  `handleSelectSession`; this is view-only, never a permission.

Both published files live under the scanner-ignored activity directory and are untrusted hints.
The host's `agents.rs`/broker reader rejects symlinks, oversized files, NULs, unsafe ids and
mismatched feed session ids, and caps every string and list. The desktop UI uses them for the
Agents tab tree and transcript panes; the single `TerminalPane` is shown as a dock when the
operator focuses an agent. `--self-test` exercises the snapshot/feed writer and the focus
watcher against a temporary directory, and applies the patch twice to a fixture.

## Waiting for a person

DeepCode puts a 60 s timer on every MCP `tools/call`. A permission or preview request is a
conversation: the operator may take longer than a minute, and the sandbox is paused while they
read it. `bin/patch-deepcode-mcp-timeout.mjs` exempts only the Deepsand prompt tools from that
budget by giving them `timeoutMs = 0`, and teaches `McpClient.sendRequest` that `0` means "no
timer". Every other MCP call keeps the 60 s default. It also filters Deepsand prompt tool calls
out of `getTrailingPendingToolCallMessage`: a prompt call left pending in a resumed session
already became a restored popup, and re-executing it would reopen the same dialog after the
operator answered it. It is treated as an interrupted tool call instead, whose synthetic result
the OpenAI message converter already provides; the replay prompt's `deepsand_check_request`
carries the answer.

The bridge has the other half. With `DEEPSAND_WAIT_MS=0` (what production plans pass) it waits
for the answer in the same `tools/call` instead of returning `PENDING` at 45 s. A positive value
is still a fallback budget for a caller that wants one, and `deepsand_check_request` remains the
collection path for a late answer and for restored popups.

An interrupted turn sends `notifications/cancelled`. The bridge marks the waiting call, reads
any answer that arrived first, and otherwise deletes its request file so the host drops the
popup and thaws the sandbox. Without that, a no-timeout call could outlive the turn that asked
for it.

`--self-test` checks the prompt-tool list, the no-timer form, the pending-tool filter and the
fail-closed refusals. `--apply` refuses a bundle whose `executeMcpTool` call, request timer or
`getTrailingPendingToolCallMessage` method has changed shape; `--check` proves the installed
copy carries the exemption and the filter.

## Redacting known secrets

A secret the agent already has can be echoed into a message or a tool result. The host owns the
values: `crates/deepsand-core/src/redaction.rs` builds a matcher of exact values, longest first,
plus JSON-escaped and URL/form-encoded variants. Values shorter than eight characters are not
matched; a four-character value would redact ordinary prose.

The host uses that matcher for **copied text attachments** before they enter the sandbox. A file
already in the workspace is never rewritten; editing the operator's project to hide a token
would be a worse bug than the leak. Binary files and files with NUL bytes are left alone. Dropped
files above 32 MB keep the streaming path and are not scanned.

The model request is the other plaintext path out of the sandbox. `bin/patch-deepcode-redact-model.mjs`
wraps DeepCode's OpenAI `fetch` and rewrites only `init.body`; the Authorization header is left
alone. It reads `deepsandRedactionNames` from `/etc/deepsand/settings.json` (names only), then
the corresponding values from the sandbox environment, and also includes `env.API_KEY`. No new
secret-bearing file is created. A secret added mid-session is picked up on the next start.

This is accident reduction, not a boundary. An agent can split, encode or transform a value, and
a different HTTP client is outside the wrapper. `--apply` refuses an unknown OpenAI fetch shape;
`--check` proves the installed copy carries the wrapper. DeepCode 0.8.0 adds attribution headers
inside the same `fetch` wrapper; the patch hands `withAttributionHeaders` the *redacted* headers so
a rewritten `content-length` is not discarded, and it still accepts the 0.7.x shape.

## Keeping screenshots out of the session file

DeepCode stores image attachments as base64 `data:` URLs in a session message. Compaction marks
a message `compacted: true` and filters it out of every later request, but it never removes the
bytes. A measured session was 355 MiB with 589 images: 560 of them, and 242 MB of the 264 MB of
decoded image data, were already in compacted messages. Loading the session still read and parsed
the whole JSONL before the filter ran, which is the memory spike that could take the VM with it.

`bin/patch-deepcode-session-images.mjs` fixes all four places:

* **Compaction** strips `contentParams` image payloads when it marks a message compacted and
  leaves a text placeholder. The message is not sent any more, so the model sees no change.
* **Existing sessions** are migrated once at startup, one line at a time, through a temporary
  file that is synced and renamed only when a line changed. The whole file is never a string in
  memory. `~/.deepcode/.deepsand-session-images-v1` makes it a one-time pass; a read error leaves
  the marker absent so the next start retries.
* **ReadImage** writes its payload to `images/<sessionId>/` and stores a `file://` URL. The
  request builder hydrates that URL to a data URL only while building the request, so the bytes
  do not return to the JSONL. If the write fails, the old data URL is kept rather than losing the
  image.
* **error.log** replaces any `data:` value with its prefix and a size marker. The full request
  dump once put base64 into `error.log` and grew it to 381 MB.

The patch is fail-closed. `--apply` refuses a bundle whose compaction, ReadImage, request-image
or logger shape it does not recognise; `--check` proves every edit, including that prompt-image
hydration in `attachPromptImagesForRequest` was not replaced by the ReadImage edit; `--self-test`
exercises the strip, the streaming migration, the externalized file, base64 redaction and a
fixture bundle. The Dockerfile runs all three after the CLI install.

## The prompt-input patch

DeepCode's prompt input has two small missing key contracts. An unsent draft is saved when Up
enters history, but `useHistoryNavigation` held the draft and cursor in React state, so two keys
arriving in one render tick read the stale values and Down rewrote the history entry instead of
restoring the draft. `bin/patch-deepcode-prompt-input.mjs` keeps both in refs, so stepping past
the newest history entry always puts the unsent draft back. Separately, xterm encodes
Ctrl+Delete as CSI `3;5~` (or modifyOtherKeys `27;5;3~`), which `parseTerminalInput` did not
recognise; the patch marks it as delete+ctrl and the prompt and free-text question answer call
`deleteWordAfter` (and `deleteWordBefore` for Ctrl+Backspace) instead of removing one character.
DeepCode 0.7.2 moved that free-text answer editor into the shared `SingleLineInput` component,
so the patch accepts either that module or the older inline `AskUserQuestionPrompt` branch and
refuses an unknown shape. It is fail-closed, idempotent, and its self-test runs the patched
history hook and key parser compiled from the text it will write.

## No version upgrade dialogue

The DeepCode CLI is pinned in the image and updated with a Deepsand build, never by npm inside
the sandbox. Upstream still runs `npm view` on startup and, when it finds a newer version, renders
an Ink prompt before the TUI exists. That prompt is useless here -- the rootfs is read-only and
there is no npm egress -- and it is actively harmful during a startup replay, when Deepsand holds
operator input until the CLI reports `promptReady`. `bin/patch-deepcode-update-dialogue.mjs` makes
`promptForPendingUpdate` return `{ installed: false }` immediately and `checkForNpmUpdate` return
without spawning anything, so neither a stale `update-check.json` nor a fresh registry check can
open the dialogue. `--apply` refuses a bundle whose update-check functions changed shape;
`--check` proves both early returns; `--self-test` compiles and runs the patched functions from
the text that will be written.

## The MCP status callback patch

DeepCode 0.8.0 constructs `SessionManager` inside the App's `useMemo`, and its constructor calls
`mcpManager.prepare(...)` synchronously. `prepare` emits a `"starting"` status through
`onMcpStatusChanged`, whose callback in the App reads `sessionManager.getMcpStatus()` -- the
variable the `useMemo` has not finished binding yet. With any MCP server configured (Deepsand
always adds its bridge), that is a temporal-dead-zone `ReferenceError` before the first frame,
exit code 1, and an auto-restart loop. `bin/patch-deepcode-mcp-status.mjs` wraps the status read
in `queueMicrotask`, so it runs after the assignment and still reports the same snapshot. The
patch is fail-closed, idempotent, and its `--self-test` runs both the patched callback (must
deliver the status after the `const sessionManager` line) and the unpatched callback (must throw
in the same fixture), then applies twice and refuses an unknown callback shape.

## The MCP bridge

`deepsand-mcp-bridge.mjs` is a stdio MCP server that DeepCode spawns because
Deepsand puts it in the generated `settings.json` under `mcpServers`. It is
deliberately powerless:

* it can **write** request files into `/deepsand/ipc/requests`
* it can **read** replies from `/deepsand/ipc/responses`
* it can **read** its own description from `/deepsand/state`

The last two are mounted read-only, which is the entire security model of the
permission system in one mount flag: the sandbox can ask, but it cannot answer.

It exposes these tools:

| Tool | Purpose |
| --- | --- |
| `deepsand_sandbox_info` | What can I currently reach? Also the network policy, the image's tools and packages, and why. |
| `deepsand_list_tools` | Enumerate the catalogue: ids, descriptions, installed status, availability and cost. The list is written by the host from its compiled-in table, so it cannot drift from the operator's Tools panel. |
| `deepsand_request_directory_access` | "I need `C:\Users\me\brand`" — the operator sees the exact path. |
| `deepsand_request_resource` | "I need the my-website repo but can't see where it is" — the operator gets a folder picker. |
| `deepsand_request_network_access` | "This destination is blocked" — the operator sees the host, the port and the command that failed. |
| `deepsand_request_tool` | "I need a tool the image does not carry" — the operator approves an id from `deepsand_list_tools`, and the image is rebuilt. |
| `deepsand_request_packages` | "I need a Debian package this image does not have" — installed by the next image build. |
| `deepsand_request_secret` | "I need a key or token" — the operator approves the name and value. |
| `deepsand_present_html` | Show a static preview with native buttons, text fields or a `questions` form. Off unless the project enables it; scripts never run. |
| `deepsand_show_image` | Show one image, or a carousel of up to 12, from the workspace or a grant. Captions, native actions and a `questions` form are optional. Off unless the project enables it. |
| `deepsand_check_request` | Collect the answer to a request or presentation that came back as `PENDING`. |
| `deepsand_list_requests` | List this sandbox's requests and where each one stands. |
| `deepsand_tasks_list` | Compact task manifest (id, short title, status, owner, flags); pass `task_id` for one task in full. |
| `deepsand_task_claim` | Claim a task for an agent name and return its full text; parallel subagents use this to avoid duplicate work. |
| `deepsand_task_add` | Add a pending follow-up task for the operator. Agent-added tasks never auto-submit. |
| `deepsand_task_complete` | Mark one task done with an optional bounded summary. |
| `deepsand_task_skip` | Skip an unnecessary or already-handled task with a stored reason. |
| `deepsand_task_ask` | Park one task as waiting with a question, returning immediately without holding the sandbox, so the agent can continue another task and read the answer later. |
| `deepsand_suggest_tasks` | Propose a set of follow-up tasks in a non-blocking operator popup. Accepted entries become pending tasks with auto-send off. |

Task actions are written to `requests/tasks/<id>.json` and results to `responses/tasks/<id>.json`:
subdirectories of the same two spools, so they cannot be mistaken for permission requests. The
host validates them as hostile input, applies them to the project store, and writes the task
snapshot before the result so a tool call that immediately lists tasks sees its own change. A
task question is not a modal presentation and does not freeze the sandbox; permission and
presentation requests still hold it as before. Task prompts from the host are deliberately
short coordinator prompts; the full task text is fetched with the task tools and can stay in a
subagent's own session context. Task attachment paths are sandbox paths only: host paths stay on
the host, and outside attachments are copied into the sandbox when the task is dispatched.

`deepsand_suggest_tasks` writes a standalone suggestion file under
`requests/suggestions/<id>.json` (`sug_` prefix). It is not a request and creates no response
file: the call returns immediately, the operator's non-blocking popup decides whether to accept
edited entries (added pending with auto-send off) or dismiss them, and nothing the sandbox writes
there can approve access.

An open presentation holds the sandbox exactly as a permission dialog does: the agent
cannot work ahead of an answer the operator has not given yet.

If the session is stopped while a request is open, the host writes its id to a
`deferred-requests.json` sidecar before forgetting the in-memory pending set; the request file
stays in the spool. The next Run resumes the last conversation, re-announces it as `deferred`,
and answering it queues a prompt that tells the resumed model to collect the answer with
`deepsand_check_request`. The suspended MCP call is not replayed, but the decision is not lost.
The answer is delivered only once the CLI reports `promptReady`, and its Enter is retried
until the activity report shows the turn started: a coalesced text-plus-Enter read otherwise
leaves the response sitting in the input box. A start left on an open request never gets an
automatic `/continue` (the answer's replay is the continuation), and neither does one left on
a manual stop — Ctrl+T, Esc, terminating a presentation, or Stop — which the host records in
the project's host-only state directory so the decision survives a restart.

The image exempts the prompt tools from DeepCode's 60 s MCP cap, so the bridge's normal
`DEEPSAND_WAIT_MS=0` waits for the answer and returns it in the same `tools/call`. A positive
budget still returns `PENDING` with a request id, which `deepsand_check_request` collects; that
is the fallback for an older image and for a caller that explicitly asks for a deadline.

## Agent Skills

The sandbox ships three always-on Agent Skills, `deepsand-permissions`,
`deepsand-toolbox` and `deepsand-tasks`, installed under
`/home/deepcode/.agents/skills/` by the Dockerfile. The first is the playbook for
asking for access: which request tool to use, how to read an approval reply, and how
to handle `PENDING`. The second is what tools this sandbox has, what each one costs,
how to ask for one, and how to show the operator an image or HTML preview — including
host-controlled `task_review` controls whose labels, colours and task-completion
outcome the agent cannot set. The third covers the task queue and delegating
independent tasks to DeepCode subagents, including claim ownership, attachments,
completion, the per-task and global `silent` / `image-approval` completion policy,
the `deepsand_show_image` `task_review` workflow (and the host's refusal of agent
completion for `image-approval` tasks or after a `not_complete` review), and the
non-blocking task-suggestion popup.

A tool that carries its own skill gets it only when that tool was selected for the
image. The Dockerfile stages `skills/` outside the discovery roots, installs the
always-on skills, copies a tool's skill (`deepsand-rea`, `deepsand-dejared` or
`deepsand-ffdec`) inside the `case` that matches that tool's id, and then removes the
staging tree. A skill is
instructions the model may act on, so shipping one for a tool the image does not
contain is worse than shipping none: the model reads a playbook for a capability it
cannot use. That is the same rule as the image's `deepsand.tools` label, and
`runtime/skills/deepsand-toolbox` is kept up to date with the catalogue so the model
can request a tool it does not have yet.

**Why a skill and not just `AGENTS.md`.** DeepCode teaches the sandbox about its
permissions through three channels, and they are not equally reliable:

| Channel | Reach |
| --- | --- |
| MCP tool descriptions | Always present — the tools are in the model's tool list every turn. This is why the model always knows the request tools exist. |
| `AGENTS.md` | **Conditional.** DeepCode loads `<project>/AGENTS.md` or `<project>/.deepcode/AGENTS.md` if either exists, and only falls back to `~/.deepcode/AGENTS.md` when the project has neither. Most real repositories ship their own `AGENTS.md`, so the user-level file is silently ignored in exactly the projects that need it most. |
| Agent Skills | Discovered from four roots independently of `AGENTS.md`, and selected by the model from each skill's name and description. |

So the tool descriptions carry the essentials and the skill carries the depth. The
generated `AGENTS.md` cross-references the skill, but nothing depends on that file
being loaded.

### Where DeepCode looks for skills

Scanned in this order, deduplicated by name, first match wins:

```
<project>/.deepcode/skills/<name>/SKILL.md    project, native
<project>/.agents/skills/<name>/SKILL.md      project, interoperable
~/.deepcode/skills/<name>/SKILL.md            user, native
~/.agents/skills/<name>/SKILL.md              user, interoperable
bundled:<name>/SKILL.md                       shipped inside the CLI package
```

Plus `enabledSkills` in settings, which can disable a skill by name.

Deepsand installs at **user level** so nothing is ever written into the operator's
repository. A skill is only picked up if it is a directory containing a readable
`SKILL.md` whose frontmatter has a `name` and a `description`, which is why the
Dockerfile asserts both and fails the build otherwise. Adding
`metadata: { allow-implicit-invocation: false }` to the frontmatter would hide a
skill from automatic selection and require an explicit slash command instead.

### Verifying it

DeepCode's own resolver scans the same roots, so it can be used as the authority.
Note that the bundled `find-skill.js` in `skill-digester` is written as CommonJS
inside a `"type": "module"` package, so running it directly fails; copy it to a
`.cjs` name first:

```bash
docker run --rm --entrypoint sh deepsand/runtime:0.1.0 -c '
  FS=/usr/local/lib/node_modules/@vegamo/deepcode-cli/bundled/skill-digester/scripts/find-skill.js
  cp "$FS" /tmp/find-skill.cjs
  node /tmp/find-skill.cjs deepsand-permissions /workspace'
```

It resolves to `~/.agents/skills/deepsand-permissions/SKILL.md`, scope `user`.

### Testing the bridge

The bridge only talks to the host through those three directories, so the host
broker can be simulated exactly:

```bash
node runtime/scripts/test-mcp-bridge.mjs
```

The checks cover the handshake, both prompts, approval and denial rendering,
the pending path, hostile input, the task queue tools, and a bridge whose spool has gone missing.
