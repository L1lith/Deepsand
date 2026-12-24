<div align="center">

<img src="assets/icon.png" width="96" height="96" alt="Deepsand icon" />

# Deepsand

**A coding assistant with its own room.**

Deepsand runs [DeepCode](https://github.com/lessweb/deepcode-cli) inside a Docker container that sees one project and only what you explicitly share with it. When the assistant needs more, it has to ask.

[![Latest release](https://img.shields.io/github/v/release/L1lith/Deepsand?label=release)](https://github.com/L1lith/Deepsand/releases)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-2dd4bf)](#install)
[![Docs](https://img.shields.io/badge/docs-deepsand.webslc.com-2dd4bf)](https://deepsand.webslc.com)
[![License](https://img.shields.io/badge/license-ESMV-4d6bfe)](https://github.com/L1lith/ESMV)

[Download](https://deepsand.webslc.com/download) · [Documentation](https://deepsand.webslc.com) · [Security model](docs/SECURITY.md) · [Architecture](docs/ARCHITECTURE.md)

</div>

![Deepsand's main window](assets/readme/app.png)

## Why Deepsand

A chat window can suggest a patch. It cannot run the tests, look at the rendered page, or tell you which file it changed.

Deepsand gives the assistant a **real project, real tools and a real terminal** without handing it the rest of your computer. The project is mounted at `/workspace`. Your grants are mounted separately and read-only unless you say otherwise. Everything else is absent, not merely hidden.

- **Contained by default.** A read-only root filesystem, a hardened seccomp profile, no container-runtime socket and no host home directory.
- **Ask first.** A folder, a host or a tool outside the sandbox reaches you as a prompt. Approving a folder recreates the container with the mount and resumes the conversation.
- **Useful, not locked down.** A real PTY, npm and Rust tools, screenshots through Xvfb and Puppeteer, Debian packages on request, and a headless driver for everything.
- **Auditable.** The whole security boundary lives in `deepsand-core`, and the Activity tab shows the exact `docker run` arguments.

## What you can do

| | |
| --- | --- |
| **Work in a real project** | Choose a folder, press Run, and talk to DeepCode in the built-in terminal. It can edit, run commands and test the result. |
| **Share only what is needed** | Grant another directory, a hostname or one address and port. A hostname goes through the filtering proxy; an address can be reached directly for a database or other non-HTTP client. |
| **Give it tools** | Pick from the capability catalogue or ask for a Debian package. The selection is baked into the project image and rebuilt when it changes. |
| **Keep credentials out of the repository** | The app-wide API key lives in the operating system keystore, and project secrets are encrypted at rest. Keys never enter the project folder. Known values are also redacted from copied text attachments and model request bodies before they leave the sandbox; this is accident reduction, not a guarantee against a transformed or short value. |
| **See the result** | With image display on, the assistant can show a screenshot or an image carousel in the app window; with HTML previews enabled, it can also show a static page, with optional buttons, text fields or a short question form. |
| **See DeepSeek pricing at a glance** | When the project uses DeepSeek's own API, a header badge shows whether surge or off-peak pricing is active. Hover over it for the weekly hours chart in your local time zone, or click to pin it; a bright marker tracks the current time. |
| **Leave cleanly** | Close to the tray when you want a background session, or use **Quit to Desktop** to remove the tray icon, close the window and stop every sandbox. Quitting also quits Docker Desktop by default, after the sandboxes are gone, so its VM does not stay resident; Deepsand leaves it running when another container is still using it. **Settings → Closing** turns this off. |

## See what the assistant made

Image display is on by default; HTML previews are opt-in. Each capability has three answers in **Tools → Agent interface**: **Default**, **Enabled** and **Disabled**. **Default** follows your custom global defaults in **Settings → New project defaults** and then Deepsand's built-in defaults (image on, HTML off). A project's own **Enabled** or **Disabled** choice wins.

- **HTML previews** are sanitised on the host and rendered in a scriptless, networkless iframe. The agent cannot run code in Deepsand's window.
- **Images** can be a single PNG, JPEG, GIF or WebP from the project or a grant, or a carousel of up to 12 with captions.
- **Buttons and text fields** are rendered natively below the preview. The assistant can also ask for a single optional comment or a short series of questions; the labels are its own wording, and all controls are optional.
- **Fullscreen** is remembered separately for HTML and images. The red **×** closes a preview, and the **…** menu can block the capability for the project.
- **Restored automatically** — an unanswered permission request or preview is cached when the session stops or Docker Desktop sleeps, then re-opened on the next Run. Your answer is fed back into the resumed conversation.

![An image carousel shown by the assistant](assets/readme/preview.png)

A preview is data for the model, never a permission grant. Answering one cannot add a mount, allow a host or reveal a secret.

## Idle time

Deepsand pauses an idle sandbox after five quiet minutes and stops Docker Desktop after thirty quiet minutes when every sandbox is already idle. A popup counts as activity while you are using it; an unanswered one is preserved and restored on the next Run rather than being lost with the session.

## Resuming work

**Settings → Behaviour** separates two decisions. **Resume projects on launch** (off by default) starts projects that were running when Deepsand last closed. **Continue automatically on start** (on by default) sends `/continue` when a start resumes an earlier conversation, whether you pressed Run or the project resumed on launch.

Deepsand reads DeepCode's own session state before sending anything: an unfinished turn (`processing`, `pending` or `failed`) is continued, while a completed task, a session waiting for your answer, an unreadable state, or a turn you stopped yourself (`Ctrl+T`, `Esc`, **Stop**, or **Terminate agent run**) is left alone. A restored popup answer already queued takes precedence, and Deepsand waits until the resumed CLI has finished loading its prompt before submitting either the answer or `/continue`. If the session is sitting on a restored GUI prompt, no `/continue` is sent because answering the prompt is the continuation. Each project can override auto-continue in **Permissions → On launch**.

## Terminal essentials

- `Enter` sends. `Shift+Enter` or `Ctrl+J` inserts a newline, and pasted multi-line text keeps its line breaks.
- `Ctrl+C` (or `Ctrl+Shift+C`) copies the terminal selection. `Ctrl+T` interrupts the running turn or command; `Esc` also interrupts the current model turn.
- `Ctrl+F` opens a terminal find bar that highlights every match and shows the current position. `Ctrl+Delete` and `Ctrl+Backspace` delete the next or previous word. An unsent prompt draft is restored when you step back past the newest history entry with `Down`.
- Drag files onto the terminal or paste a screenshot or file. Deepsand inserts the sandbox path as text. Files from outside the permitted directories are copied after you confirm; large files (over 128 MB) ask before copying and are stored in the sandbox's persistent attachments volume rather than its RAM-backed temporary folder, and pasted or picked payloads are capped at 25 MB.

See [Using the DeepCode terminal](https://deepsand.webslc.com/guide/deepcode-terminal) for the full shortcut and attachment behaviour.

## How it works

1. Deepsand builds one `docker run` command from the project policy. You can read it in **Activity**.
2. The DeepCode CLI starts inside the container under a real PTY.
3. Permission requests go through a write-only spool. The host validates the request, pauses the container and asks you.
4. Grants, tools, network rules, secrets and model credentials stay with the project.

The sandbox can ask. It can never answer its own request: the answer directory is mounted read-only.

## Install

Download the installer for Windows, macOS or Linux from the [downloads page](https://deepsand.webslc.com/download). The page detects your operating system and lists the assets from the latest published release.

You need **Docker Desktop**, or Docker Engine on Linux. Docker must be running before a sandbox can start.

### Build from source

Requires Node.js 22 or newer and Rust 1.90 or newer.

```bash
git clone https://github.com/L1lith/Deepsand
cd Deepsand
npm install
npm run runtime:build   # build the sandbox image once, ~3 minutes
npm run app:dev         # development window with hot reload
npm run app:build       # signed installer for this platform
```

A release build signs its updater artifacts. Set `TAURI_SIGNING_PRIVATE_KEY` to the key file or its contents before running `npm run app:build`; the build stops rather than producing an update nobody can verify.

## Headless use

The desktop app is a shell over `deepsand-core`. The same policy is available without a display:

```bash
deepsandctl doctor
deepsandctl project add my-website /path/to/my-website
deepsandctl plan my-website --offline
deepsandctl run my-website
deepsandctl watch my-website
deepsandctl grants my-website add /path/to/brand --purpose "site palette"
deepsandctl network my-website restricted
deepsandctl requests my-website
```

`deepsandctl plan --offline` prints the complete container plan without needing Docker running, and is the easiest way to audit a project's boundary.

## Security model

The promise is narrow and testable: **the sandbox can reach the project, the directories you grant and the destinations you allow, and nothing else.**

- `/workspace` and grants are the only host mounts.
- Container-runtime sockets are rejected by name.
- The root filesystem is read-only; the reply spool and state are mounted `:ro`.
- Privileges are dropped before DeepCode runs, with `no-new-privileges`.
- A hardened seccomp profile is applied by default, and the applied profile is checked against the image's recorded digest.
- A refused permission is enforced by the host, not just by the model's compliance.
- An allowlisted hostname goes through the proxy, which refuses private-address results; an allowlisted address is reached directly for non-HTTP clients.

Read [docs/SECURITY.md](docs/SECURITY.md) for the full model and the tests that assert it. Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the design.

## Documentation

The user guide is at [deepsand.webslc.com](https://deepsand.webslc.com), in English and 16 other languages.

- [What is Deepsand?](https://deepsand.webslc.com/guide/what-is-deepsand)
- [Getting started](https://deepsand.webslc.com/guide/getting-started)
- [Using the DeepCode terminal](https://deepsand.webslc.com/guide/deepcode-terminal)
- [Desktop features](https://deepsand.webslc.com/guide/desktop) — previews, carousels, quitting, startup, updates, Docker shares and remote access
- [How the sandbox works](https://deepsand.webslc.com/guide/security)
- [Under the hood](https://deepsand.webslc.com/guide/for-developers)
- [FAQ](https://deepsand.webslc.com/guide/faq)

## Releases and updates

Pushing to the `release` branch, or running the **release** workflow from the Actions tab, builds installers for Windows, Linux (x86_64 and ARM64) and macOS (Apple Silicon and Intel), signs them, and opens a **draft** GitHub release. The installer downloads and the update manifest only go live when that draft is published.

The app checks for updates itself; **Settings → Updates** has the current version, a check button and the install control. Installing an update restarts Deepsand and stops running sandboxes.

Release notes live in [`docs/release-notes`](docs/release-notes). The three version fields — `package.json`, `src-tauri/tauri.conf.json` and the workspace `Cargo.toml` — must move together. See [AGENTS.md](AGENTS.md#releases) for the release checklist.

## Credits

Deepsand is an independent wrapper and is not affiliated with the DeepCode project. It drives the published `@vegamo/deepcode-cli` package inside a container; DeepCode source is never vendored into this repository.

[ESMV licensed](https://github.com/L1lith/ESMV).
