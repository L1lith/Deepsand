---
title: Using the DeepCode terminal
description: How to use the DeepCode CLI inside Deepsand, its main slash commands and keyboard shortcuts.
---

# Using the DeepCode terminal

Deepsand runs the [DeepCode CLI](https://github.com/lessweb/deepcode-cli) inside the sandbox. The **Terminal** tab is a live DeepCode session: type a request in normal language, or use one of DeepCode's slash commands to control the session.

You do not install DeepCode on your own machine. Deepsand starts the CLI in the project's container, where it can see `/workspace` and the directories you have shared.

Learn more on the [DeepCode project home page](https://deepcode.vegamo.cn/) or in the [DeepCode repository](https://github.com/lessweb/deepcode-cli).

## Start a session

1. Select a project in the sidebar.
2. Press **Run**.
3. Wait for the sandbox to start. If the image is missing, Deepsand builds it first and shows the build output in **Activity**.
4. The DeepCode terminal appears when the CLI is ready.

Stopping the sandbox ends the container. Starting the project again resumes the previous DeepCode conversation when one exists.

## Agent and Shell modes

The terminal has two modes, selected above the terminal:

- **Agent** is the DeepCode session described on this page.
- **Shell** opens `bash -l` as the sandbox user inside the same running container. It sees `/workspace` and the project's grants, and it is useful for inspecting files or running a command without asking the model.

Switching between the modes leaves the agent's process and conversation alone. Deepsand repaints the terminal on a switch rather than leaving an empty pane. **Shell** mode still runs inside the sandbox's read-only root and permission boundary; it cannot install packages or reach anything the container does not already have.

## Tasks and agents

The **Tasks** tab is a queue of work for the agent. You can write a task, attach files or folders, choose **Auto-send**, and set a per-task **Completion** rule. The agent reads the same queue through its task tools, can claim tasks, ask questions on them (the task is parked as **Waiting for answer** so the agent can continue elsewhere), and can suggest follow-up tasks in a non-blocking card. A task's completion rule can allow silent completion or require image approval; the global default is in **Settings → Agent → Task completion**. See [Tasks and completion approval](./desktop#tasks-and-completion-approval) for the full flow.

DeepCode can delegate independent work to subagents inside the same CLI process. The **Agents** tab shows the agent tree and read-only transcripts for those subagents, and lets you open a transcript pane or focus the shared terminal on one agent. That terminal is the same session as the **Terminal** tab, not a second agent. Subagents share the project's sandbox and permissions, so they cannot gain access the parent agent does not have.

## Ask DeepCode to do something

Type a normal request and press **Enter**. For example:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode can read and edit files in the workspace, run commands, and use the tools selected for the project. You stay in control: when it needs something outside the workspace, Deepsand pauses the sandbox and asks you first.

## Main slash commands

Slash commands start with `/`. Typing `/` on its own opens the command menu.

| Command | What it does |
| --- | --- |
| `/new` | Start a fresh conversation |
| `/resume` | Choose a previous conversation to continue |
| `/fork` | Fork the current conversation |
| `/continue` | Continue the active conversation, or pick one to resume |
| `/model` | Switch the model, thinking mode and reasoning effort |
| `/raw` | Toggle the display mode: Normal, Lite or Raw scrollback |
| `/init` | Create an `AGENTS.md` file with project instructions |
| `/skills` | List the skills available to DeepCode |
| `/mcp` | Show MCP server status and available tools |
| `/undo` | Restore code, the conversation or both to an earlier point |
| `/exit` | Quit DeepCode |

A project may already have an `AGENTS.md`; check before using `/init` so you do not replace instructions that are already there.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Enter` | Send the prompt |
| `Shift+Enter` | Insert a newline instead of submitting |
| `Ctrl+J` | Insert a newline |
| `Ctrl+C` or `Ctrl+Shift+C` | Copy the terminal selection |
| `Ctrl+T` | Interrupt the running model turn or process |
| `Esc` | Interrupt the current model turn |
| `Ctrl+F` | Open or close the terminal find bar |
| `Ctrl+Delete` | Delete the word after the cursor |
| `Ctrl+Backspace` | Delete the word before the cursor |
| `Ctrl+V`, `Ctrl+Shift+V` or `Shift+Insert` | Paste text, an image or files |
| `Up` / `Down` | Browse prompt history without losing an unsent draft |
| `Ctrl+D` twice | Quit DeepCode |

`Enter` sends. `Shift+Enter` and `Ctrl+J` insert a line break, and pasted multi-line text is normalised to line feeds so it keeps its lines instead of submitting once per line. This matters because a terminal cannot put Shift into the byte Enter sends; Deepsand translates the shortcut into the same newline path the CLI already understands.

`Ctrl+C` copies the selection, and with no selection it does nothing: it is no longer the interrupt. Use `Ctrl+T` to interrupt a running turn or command; `Esc` still interrupts the current model turn as well. After interrupting, you can type another request; the sandbox is not restarted.

`Ctrl+Delete` and `Ctrl+Backspace` delete whole words in the prompt and in free-text question answers. If you start typing a draft, press `Up` to look at history, and then press `Down` back past the newest entry, your unsent draft returns exactly as you typed it.

## Searching the terminal

Press `Ctrl+F` to open the find bar over the top-right corner of the terminal. It focuses the search field immediately and highlights every match in the terminal buffer while you type, with a counter showing the active match and total.

- `Enter` moves to the next match and `Shift+Enter` to the previous one.
- The arrow buttons do the same when the field is not focused.
- `Esc` or the **×** button closes the find bar and clears the highlights.

Opening the find bar remembers what had focus and closing returns focus there; if that element is gone, focus returns to the terminal. The bar floats over the terminal, so opening or closing it does not resize the pane or send a resize signal to the running process. Searching covers the terminal's scrollback buffer, not only what is currently on screen.

## Pasting files and screenshots

`Ctrl+V` (or `Ctrl+Shift+V`, `Shift+Insert`, or the context menu's **Paste**) handles text, images and files:

- Text is inserted into the prompt, without submitting it. Multi-line text keeps its line breaks.
- An image or file from the clipboard is copied into the sandbox and its path is inserted into the prompt.
- Review the inserted text or path and press `Enter` when you are ready to send it.

## Dropping files and folders into the terminal

Drag one or more files onto the terminal and their paths are inserted into the prompt as text; nothing is sent until you press `Enter`.

- A file inside the project folder, or inside a directory you have shared with the project, is referred to where the sandbox already sees it (`/workspace/...` or `/grants/...`). Nothing is copied.
- A small file from anywhere else is copied into `/tmp/deepsand-incoming` inside the sandbox, and Deepsand asks first. That folder is not part of any repository, so a dropped file cannot end up in a commit, and it disappears when the sandbox is recreated. The dialog has a **Don't warn me again** switch, which is the same setting as **Settings → General → Behaviour → Warn before dropping files from outside the project**.
- A file larger than 64 MiB does not go into the RAM-backed `/tmp` temporary filesystem, where a very large upload could exhaust the container's memory. It goes to the sandbox's disk-backed attachments folder in its persistent state volume instead. Files of 128 MiB or larger also ask for confirmation and show their size before anything is copied; if a file is both large and from outside the project, one dialog asks both questions. Large files are never placed in your project folder.
- A dropped folder opens a decision instead: **Give read access**, **Give read/write access**, **Copy it in**, or **Cancel**. A grant adds the folder to the project's permissions and may restart the sandbox so it can be mounted; a copy goes to `/tmp/deepsand-incoming` immediately. Symlinks and special files are skipped, and large folders are bounded.
- Pasted or picked bytes (a clipboard image or a file chosen with the native picker) are capped at 25 MB; a larger pick is refused with a message before any bytes are copied.
- **Cancel** returns to the same terminal or popup without attaching anything, and leaves any text already typed in place.
- If one file cannot be attached, the others are still inserted and the reason is reported; a bad drop does not discard the good ones.
- When Deepsand copies a text file in, it replaces known project secrets and the model key with `[SECRET REDACTED]`. A file already in the project is never rewritten; model requests are redacted separately as a backstop.

## Previews from the assistant

The terminal is not the only place DeepCode can communicate. If the project's agent-interface mode is enabled — image display is on by default, while HTML previews are opt-in — the assistant can show a static HTML preview, a screenshot, or a carousel of images in an overlay over the terminal. For an ordinary preview it can add buttons, text fields, image fields, file fields or a short question form below the preview, with its own wording for those controls.

When an image finishes an active task, the assistant can instead pass `task_review: { task_id }`. Deepsand then adds its own fixed **Mark task complete** and **Mark task not complete** buttons with localized labels and fixed green/red styling. The assistant supplies only the task id: it cannot set the labels, colours, outcome or approval flag, and it cannot add button actions alongside a task review. Your click updates the task queue itself: complete marks the task done, while not complete keeps it open and blocks the assistant's own completion tool for that task until you approve a later review. A task can require image approval per task or through **Settings → Agent → Task completion**. See [Host-controlled task review](./desktop#host-controlled-task-review).

A preview is not a permission dialog. It cannot run JavaScript, load remote content, read host files or grant access. The red **×** closes it, the four-corner button makes it fullscreen, and the **…** menu can terminate the current agent run or block that display capability for the project. **Terminate agent run** closes the popup and sends Esc to the agent; the project stays running. Closing normally lets the model continue with the result. Fullscreen is remembered separately for HTML and images.

If an unanswered preview or permission request is open when the session stops, the app closes or Docker Desktop sleeps, Deepsand caches it and reopens it on the next Run. The popup says it was restored; answering it feeds the decision back into the resumed conversation, and Deepsand submits that queued answer once the CLI is idle. Input typed during the submission waits until it finishes. See [Desktop features](./desktop) for the restored-popup and idle-time behaviour.

## Staying up to date

The DeepCode CLI is installed inside the sandbox image, and the sandbox cannot update itself. Deepsand pins the CLI version for each release in `runtime/deepcode-version.txt`; the image records that pin and the image tag includes the runtime revision, so changing the pin rebuilds the CLI layer on the next Run. The terminal therefore opens on the version that release was tested with rather than following npm on every start.

## Sessions, models and undo

- `/new` starts over with a clean conversation. The project files are not deleted.
- `/resume` and `/continue` bring back an earlier conversation.
- `/model` changes the model, thinking mode and reasoning effort for the session. The project header also has a model selector and a thinking slider; **Balanced** is the middle stop and the recommended setting for most work.
- `/undo` restores code, the conversation or both to an earlier point. It is the quickest way to back out of a change you did not want.

The conversation history lives in the project's Deepsand state volume, not in your repository.

## Permissions and the sandbox

The terminal is inside the container, so it sees the project at `/workspace` and the directories you explicitly shared, and nothing else on your computer.

When DeepCode asks for another directory, a network destination, a tool or another resource, Deepsand freezes the sandbox and shows a permission dialog.

- **Grant access** applies the request and resumes the session.
- **Not now** refuses it this time; DeepCode may ask again later.
- **Don't ask again** refuses it, and Deepsand then refuses that path (and everything under it) or that host (and its subdomains) itself, not just in words. Every block is listed in Permissions, where you can lift it again.
- Approving a directory recreates the container with the new mount.

Read [How the sandbox works](./security) before sharing a directory that contains sensitive files.

## If the terminal does not start

- **The image is missing:** Deepsand builds it first. Watch **Activity** for build progress.
- **Docker Desktop is not running or is stuck:** start it and wait for the engine to finish starting. If Docker Desktop is running but its engine is not answering, restart Docker Desktop. Use the in-app **Restart Docker Desktop…** control when Deepsand shows it. Otherwise, on Windows right-click the Docker whale in the notification area and choose **Restart**; on macOS use the Docker menu bar icon; on Linux open Docker Desktop's **Troubleshoot** menu. Restarting Docker Desktop ends every container on the machine. See [the Docker FAQ](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **The API key is missing or rejected:** open **Settings → Credentials** and save a valid key.
- **DeepCode exited:** press **Run** again. The previous session can be resumed with `/resume`.

## Related pages

- [Getting started](./getting-started)
- [Get a DeepSeek API key](./deepseek-api)
- [How the sandbox works](./security)
- [DeepCode project home page](https://deepcode.vegamo.cn/)
