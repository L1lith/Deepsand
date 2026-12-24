---
title: Desktop features
description: Agent previews, image and file fields, terminating a run, resuming and auto-continuing projects, quitting completely, startup and tray behaviour, tool updates, Docker Desktop recovery and shares, Windows compatibility and remote access.
---

# Desktop features

This page covers features that are useful once Deepsand is installed. If you are still setting up your first project, start with [Getting started](./getting-started).

## Agent previews

The assistant can show a page or an image in Deepsand's own window instead of describing it only in the terminal. The content is rendered by the host, not by the sandbox.

**Image display is on by default** for new projects; **HTML previews are opt-in**. Each capability has three answers in **Tools → Agent interface**: **Default**, **Enabled** and **Disabled**:

- **HTML previews** — a static page for a mockup, a layout choice or a visual comparison.
- **Image display** — one image or a carousel of up to 12 images from the project or a shared folder.

**Default** follows your custom global default in **Settings → New project defaults**, then Deepsand's built-in default (image on, HTML off). The project's own **Enabled** or **Disabled** choice wins. Existing projects from before this setting was introduced keep the answer they already had until you change it.

Catalogue tools use the same three-way answer. **Tools → Configure global defaults…** sets the custom Default for each tool; new projects start at Default, and a project's own Enabled or Disabled choice still wins.

### What the preview can show

An HTML preview is sanitised on the host. JavaScript never runs, and the preview cannot load remote pages, forms or files from your computer. This is deliberate: an agent should be able to show you a result without receiving a live browser inside the privileged window.

An image preview accepts PNG, JPEG, GIF and WebP files from `/workspace` or a shared folder. The host validates the file and sends the window image data, never a host path. A carousel can carry several images; use the arrows, the dots or the left and right arrow keys to browse them.

### Buttons, text fields, image fields and file fields

The assistant may add buttons, text fields, image fields, file fields or a short question form below a preview. These controls are optional, and the assistant chooses their labels. A button sends its action id; a text field sends what you type. A carousel answer also tells the assistant which image you were looking at.

An **image field** opens the native image picker or accepts a dropped PNG, JPEG, GIF or WebP file. A **file field** accepts any file. Either can also accept a dropped folder: Deepsand asks whether to give the folder read access, give it read/write access, or copy it into the sandbox's temporary incoming folder. A file or folder inside `/workspace` or a grant is named where the sandbox already sees it; anything from elsewhere is copied to `/tmp/deepsand-incoming` after you confirm. Large files follow the terminal's rules: over 64 MiB they go to the disk-backed attachments folder in the sandbox's persistent state volume instead of the RAM-backed `/tmp`, files of 128 MiB or larger ask for size confirmation first, and the outside and large-file questions are combined into one dialog when both apply. Pickers and pasted bytes are capped at 25 MB. Only sandbox paths are returned to the model, never a host path.

Both HTML previews and images can also carry a **question form**: one optional comment, or a short series of questions submitted together. Each question gets a native label and optional placeholder or multiline field outside the preview. The answer arrives with the rest of the presentation answer; it is still data for the model, not a permission decision.

The three possible answers are:

- **Submitted** — you chose a button or sent a field. The assistant receives the choice and any text or attachment paths.
- **Closed** — you dismissed the preview without choosing. The assistant is told not to reopen the same one.
- **Blocked** — you also turned this display capability off for the project. That is final for the project; turn it back on in **Tools** if you change your mind.

A preview is **not a permission dialog**. Answering one never grants a folder, a network destination or a secret. When the assistant needs access, that still uses the normal permission request.

### Fullscreen, terminating and blocking

Use the four-corner button to expand a preview to the whole window, and the red **×** to close it. The **…** menu contains **Terminate agent run** and **Block for this project**.

**Close** dismisses the popup and lets the model continue with the result. **Terminate agent run** stops the current turn instead: Deepsand closes the request, thaws the sandbox if the popup was holding it, and sends the same Esc interrupt as the terminal. The project and its container keep running. Blocking turns the display capability off for the project, and that is final until you turn it back on in **Tools**.

Deepsand remembers fullscreen separately for HTML previews and images, so the next preview of the same kind opens the way you last left it.

### Restored popups

An unanswered permission request or preview is not thrown away when the session stops, the app closes, or Docker Desktop goes to sleep. The host caches the request; on the next Run it resumes the last conversation and reopens the popup with **“Restored from an earlier session. Your answer will resume the conversation.”**

Answering it records the normal decision and queues the answer back into the resumed conversation. The old in-container tool call is never re-executed, so the same dialog cannot reopen after you answer it; the decision is delivered to the model rather than lost with the stopped process. Once the resumed CLI reports that its session has loaded and its prompt input is ready, Deepsand submits the queued message itself and retries if the first submit is coalesced. Typed input waits until that submission finishes instead of joining it. A restored popup answer is not followed by an automatic `/continue`, because the answer is already the continuation.

## Idle time and statuses

Deepsand pauses a sandbox after five quiet minutes. Reading or filling in a popup counts as activity; an unanswered popup is treated as idle once it has been open for the same period, and its request is cached for the next Run.

After thirty quiet minutes, when every sandbox is already idle, Deepsand stops Docker Desktop to free its memory. A container it cannot account for — another app's, another Deepsand instance or an orphan — keeps the VM running.

The window shows the state in three places:

- **Project list:** **asking** for a pending request, **held** while a decision is open, and **idle** when the sandbox is paused for inactivity.
- **Terminal bar:** “paused while idle — type to resume”, “paused while waiting for your answer”, or “resuming…” during the first keystroke.
- **Docker status:** **Docker asleep** after the second stage, with a **Start Docker Desktop** button. The power menu's Docker action changes between **Start** and **Restart** in the same way.

## Quit to Desktop and the tray

The power button at the bottom of the left sidebar opens a small menu with **Minimize to Tray**, a Docker action that shows **Start Docker Desktop** when it is asleep and **Restart Docker Desktop** when it is running, and **Quit to Desktop**. Quit is a real exit: it removes the tray icon, closes the window and stops the sandboxes. It does not leave a process hidden in the taskbar.

Quitting also quits Docker Desktop by default, after the sandboxes are stopped, so Docker's VM does not stay resident. Docker Desktop is only stopped when no other container is using it, because stopping it ends every container on the machine. **Settings → Closing → Quit Docker Desktop when Deepsand quits** turns this off; the tray's **Quit and stop the sandboxes** follows the same rule.

The normal close button follows **Settings → Closing**:

- With **close to tray** off, closing the window stops the sandboxes and quits, and the Docker Desktop setting applies as it does for the power menu.
- With it on, the window hides and the tray icon is the way back; Docker Desktop is left alone.

**Settings → Starting up** controls whether Deepsand starts off, with a window, or in the background without one. A background start keeps the tray icon available so the window can be opened.

## Resuming projects and continuing conversations

Two separate settings in **Settings → Behaviour** control what happens when a project starts:

- **Resume projects on launch** (off by default) starts every project that was running when Deepsand last closed. The per-project **On launch** switch in **Permissions** remains available for starting only that project.
- **Continue automatically on start** (on by default) sends `/continue` when a start resumes an earlier conversation with `--last`, whether you pressed **Run** or the project resumed on launch.

Before sending `/continue`, Deepsand reads DeepCode's own session index from the project's state volume and checks the status of the conversation `--last` will open. Only unfinished turns — `processing`, `pending` or `failed` — are continued. A `completed` session is left alone because the task already finished, `interrupted` records a deliberate stop, and states that belong to an operator answer (`waiting_for_user`, `ask_permission`, `permission_denied`) are not given a synthetic turn. An unreadable state skips auto-continue rather than guessing.

A fresh session never receives `/continue`. It is also skipped when a restored popup answer is already queued, when the session is sitting on a restored GUI prompt (answering that prompt is the continuation), or when a permission or preview popup appears first, or when you stopped the previous run yourself with `Ctrl+T`, `Esc`, **Stop**, or **Terminate agent run**. Deepsand waits for the resumed CLI to report that its prompt input is ready before submitting `/continue` or a queued answer, retries a submit that was coalesced with the prompt, and holds typed input until the submission finishes instead of letting it join the message. Automatic continue spends model tokens without a fresh prompt, so it can be turned off globally or overridden per project in **Permissions → On launch** (**Use global setting**, **Always continue**, or **Never auto-continue**).

## DeepSeek pricing indicator

When the selected project's resolved model API is DeepSeek's own endpoint (`api.deepseek.com`, including its versioned paths), the header shows a **DeepSeek surge pricing** or **DeepSeek off-peak** badge. Projects pointed at another provider get no badge, even if they name a DeepSeek model.

DeepSeek's official API charges peak rates during two weekday windows — **01:00–04:00 UTC** and **06:00–10:00 UTC**, Monday through Friday. Weekends and Chinese public holidays are off-peak; the indicator does not track the Chinese holiday calendar, and the chart says so.

- **Hover** over the badge to show the weekly chart while the pointer stays on the badge or chart.
- **Click** to pin the chart open until you click the badge again, click elsewhere, or press Escape.
- The chart is arranged by day in your local time zone, with the peak ranges in 12-hour AM/PM form. Minutes are shown only when they are non-zero, so `11PM` is shown rather than `11:00PM`, while a half-hour zone shows `6:30AM`.
- A bright vertical marker on today's row shows the current local time and moves with the clock, including onto the next day's row after midnight.

## Updates and cached tools

**Settings → Updates** shows the current version, checks for a newer release and installs signed updates. Installing an update restarts Deepsand and stops running sandboxes.

Deepsand keeps the tools it builds in a cache so the next image build can copy them instead of compiling or downloading them again. The cache is safe to leave alone:

- An entry is rebuilt after two weeks.
- The app asks npm and crates.io what they offer for the cached versions shortly after startup and every six hours. **Check now** runs the same check immediately.
- A cache entry that is wrong for the build is discarded, not trusted. The DeepCode CLI is pinned to the release's tested version and is part of the runtime revision, so changing the pin rebuilds that layer on the next Run.

## Docker Desktop shares

Docker Desktop records every folder used as a bind mount and does not remove entries when a folder disappears. A long list of stale entries can make its Windows file-sharing layer slower and more likely to hang.

**Settings → Docker Desktop shares** shows how many shares are configured and how many no longer exist. **Prune stale shares** stops Docker Desktop, backs up its settings file, removes only shares whose paths are missing, starts Docker Desktop again and verifies that the engine answers. Existing paths are never removed.

This is a maintenance action, not something Deepsand does during normal use. Pruning stops every container on the machine while Docker Desktop restarts.

## When Docker Desktop stops answering

Before a sandbox starts, Deepsand runs a bounded read probe against every host directory it is about to mount. Docker Desktop can still answer its control plane (`version`, `ps`, `create`) while its file-sharing layer stops servicing the `docker cp` call behind that probe. The probe waits 15 seconds, then reports the container runtime as not answering rather than blaming the directory, and the status strip and error box offer **Restart Docker Desktop** and retry.

Deepsand does not restart Docker Desktop automatically, because that ends every container on the machine. It also keeps container cleanup from running during a start: the startup orphan sweep and the periodic sweep skip while a start is in flight, and a cleanup already in progress finishes before the mount probe begins, so deleting a stale bind-mounted container cannot race the probe.

## Windows compatibility warning

Docker Desktop requires Windows 10 22H2 (build 19044) or newer. On an older Windows build, or when the host has a history of unexpected shutdowns or bugchecks, Deepsand shows a warning after the window opens. It never blocks a start: **Continue anyway** dismisses it for that launch, and **Don't show this again** turns it off in **Settings → Behaviour → Warn when this Windows build is unsupported by Docker Desktop**. A host freeze on an unsupported build is a host problem; `deepsandctl doctor` prints the Windows build, recent unexpected-shutdown records and the last bugcheck so it can be diagnosed after a reboot.

## Remote access

**Settings → Remote access** can serve the Deepsand window to another device over HTTP. It is off by default.

When enabled, each listener has a bearer token, a lockout after repeated failed attempts and an optional lifetime across restarts. Keep the default lifetime off unless you need a long-running remote session: a window opened for one afternoon should not still be open next month.

Remote clients can use the same project and terminal surface, but they cannot replace the host's model credential, install an update or quit the host process. Those remain desktop-only actions.

## Related pages

- [Using the DeepCode terminal](./deepcode-terminal)
- [How the sandbox works](./security)
- [Frequently asked questions](./faq)
