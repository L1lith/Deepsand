---
title: Frequently asked questions
description: Short answers about projects, permissions, data and updates.
outline: false
aside: false
---

# Frequently asked questions

Choose a category to open it. Every section can be closed again.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Privacy, files, and data</span>
<span class="faq-topic-copy">What the sandbox can see, where your conversations live, and what a grant changes.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Models, keys, and secrets</span>
<span class="faq-topic-copy">Choosing a model, paying less, thinking effort, and keeping credentials out of model requests.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Running projects and Docker</span>
<span class="faq-topic-copy">Docker recovery, offline use, and why a sandbox or Docker Desktop goes to sleep.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Previews and permissions</span>
<span class="faq-topic-copy">The assistant's previews, question forms, and the requests that hold the sandbox still.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal and quitting</span>
<span class="faq-topic-copy">Newlines, copying and interrupting, attachments, and leaving without a hidden process.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Updates, tools, and security</span>
<span class="faq-topic-copy">Updating the app, using the command line, and reporting a security problem responsibly.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Tasks, agents, and appearance</span>
<span class="faq-topic-copy">Task queues, host-controlled completion review, subagents, themes and sound effects.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Privacy, files, and data</h2></summary>
<div class="faq-category-body">

### Does DeepCode see my home directory?

No. The sandbox sees the project directory at `/workspace` and the directories you explicitly grant. The rest of the host filesystem is not mounted.

### What happens when I approve a directory request?

Deepsand adds the directory as a grant, recreates the container with the new mount attached, and resumes the DeepCode session. A running sandbox cannot gain a bind mount without being recreated.

### Where are my conversations stored?

Conversation history, sessions, attachments and generated skills live in a per-project Docker volume. The project folder on disk contains only your code and files.

Removing a project from Deepsand does not delete that volume. Wiping a project's DeepCode data removes the volume but leaves the project folder untouched.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Models, keys, and secrets</h2></summary>
<div class="faq-category-body">

### Where are API keys and secrets stored?

Secrets are encrypted at rest with a key held by the operating system's keystore, and are injected into the sandbox as environment variables only when it starts. The interface shows names and lengths, never the stored values.

Credentials can also be inherited from your host DeepCode configuration. They are not copied into the project folder.

### Are secrets sent to the model?

Known project secrets and the model API key are replaced with `[SECRET REDACTED]` in the model request body before it leaves the sandbox. Text files that Deepsand copies in are redacted the same way. This catches the common accident where the agent echoes a token or attaches a `.env` file, but it is not a guarantee: transformed or very short values, binary or compressed files, and requests that do not pass through the model client can still get through. Workspace file content is redacted when it enters a model request; the file on disk is not changed, so local tools can still use it.

### Can each project use a different model?

Yes. A project can inherit the host configuration or override the model, base URL and credentials in its own settings. The header selector can also choose a model for the project; **Defer to Config** means the project does not pin one.

### Which model should I use to keep costs down?

Use a flash model for most tasks. Deepsand defaults to `deepseek-v4-flash`, which is the cheaper choice for everyday coding, explanations and edits. Reserve `deepseek-v4-pro` for work where flash is clearly struggling or you need its extra capability, because the pro model costs more to run.

Switch models from the project header or with `/model` in the DeepCode terminal. If you are trying Deepsand for the first time, start with flash and only move to pro when you have a task that needs it.

### What is the peak-pricing badge in the header?

When a project uses DeepSeek's own API endpoint (`api.deepseek.com`), the header shows **DeepSeek surge pricing** during DeepSeek's peak windows and **DeepSeek off-peak** otherwise. The peak windows are 01:00–04:00 UTC and 06:00–10:00 UTC on weekdays; weekends and Chinese public holidays are off-peak, though the Chinese holiday calendar is not tracked. Projects using another provider's base URL do not show the badge.

Hover over the badge for a day-by-day chart of the hours in your local time zone, or click to pin it. Times use 12-hour AM/PM form, minutes are shown only when non-zero, and a bright marker on today's row shows the current time. See [Desktop features](./desktop#deepseek-pricing-indicator).

### What does the thinking slider do?

The thinking slider is next to the model selector in the project header. It controls how much reasoning the model does before it answers.

| Stop | What it means |
| --- | --- |
| **Off** | Do not think before answering. Fastest, but the least careful. |
| **Quick** | A little thinking, for small well-specified edits. |
| **Balanced** | Moderate thinking. The middle stop and the sensible default for real work. |
| **Deep** | Think as hard as the model can. Slowest and most expensive. |
| **Default** | Defer to the host `settings.json`; if it says nothing, DeepCode falls back to Balanced. |

Keep the slider on **Balanced** for most tasks. It is the middle setting, and it gives good results without paying for the slowest, most expensive reasoning on every request. Move to **Deep** only for genuinely difficult problems, and use **Off** or **Quick** for small, predictable edits.

### Does Deepsand only work with DeepSeek?

No. DeepSeek is the default because it is the model and endpoint Deepsand ships with, but Deepsand configures the DeepCode CLI with a model name, base URL and API key. You can point it at another provider that exposes an API the CLI can call, commonly an OpenAI-compatible endpoint.

Set the provider's base URL and model in **Settings → Credentials**, or in a project's own credentials, and store that provider's API key in the same place. The sandbox's network policy must also allow the provider's endpoint.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Running projects and Docker</h2></summary>
<div class="faq-category-body">

### What if Docker Desktop is not running or has stopped responding?

Deepsand cannot start a sandbox without the Docker engine. If Docker Desktop is stopped, pressing **Run** starts it and waits for the engine; the status strip says it is starting rather than asking you to start the daemon yourself. Deepsand re-checks when the window regains focus.

Sometimes Docker Desktop is still running but its engine has stopped responding. Restarting Deepsand does not fix that; Docker Desktop itself needs to be restarted.

Docker can also answer its control plane (`version`, `ps`, `create`) while its file-sharing layer stops servicing the `docker cp` call behind Deepsand's mount probe. The probe waits 15 seconds and then reports the container runtime as not answering rather than blaming the directory. Deepsand keeps container cleanup from running while a start is in progress, so removing a stale container cannot race the probe and wedge the same layer.

- **Use the in-app control when it appears.** If Deepsand detects Docker Desktop, it shows **Restart Docker Desktop…** in the status strip or terminal warning. That control restarts the Docker engine, including the WSL process it uses on Windows, and waits until a container can start again.
- **Windows:** right-click the Docker whale in the notification area and choose **Restart**. If that option is missing, open Docker Desktop, select **Troubleshoot**, then **Restart Docker Desktop**.
- **macOS:** click the Docker whale in the menu bar and choose **Restart**.
- **Linux:** open the Docker Desktop menu, select **Troubleshoot**, then **Restart Docker Desktop**. If you use Docker Engine instead of Docker Desktop, restart its service, for example `sudo systemctl restart docker`.

Restarting Docker Desktop ends every container on the machine, including containers unrelated to Deepsand. Deepsand offers the restart but does not do it automatically. See [Docker's troubleshooting documentation](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) for the platform-specific menu.

On Windows, Docker Desktop requires Windows 10 22H2 (build 19044) or newer. If Deepsand warns that this build is unsupported or that the host has a history of unexpected shutdowns, that is a host problem rather than a project failure; `deepsandctl doctor` prints the Windows build, recent unexpected-shutdown records and the last bugcheck. The warning never blocks a start and can be turned off in **Settings → General → Behaviour**.

### How do I make projects come back when Deepsand opens?

Two switches in **Settings → General → Behaviour** control startup:

- **Resume projects on launch** (off by default) starts projects that were running when Deepsand last closed. The per-project **On launch** switch in **Permissions** starts only that project.
- **Continue automatically on start** (on by default) sends `/continue` when any start resumes an earlier conversation with `--last`, so unfinished work can pick up without a prompt.

Before sending `/continue`, Deepsand reads DeepCode's own session state from the project volume. It continues only an unfinished turn (`processing`, `pending` or `failed`). A `completed` task is left alone, `interrupted` records a deliberate stop, and a session waiting for your answer (`waiting_for_user`, `ask_permission`, `permission_denied`) is not given a synthetic turn. It is also skipped when there is no earlier conversation, when you stopped the last run yourself (`Ctrl+T`, `Esc`, **Stop**, or **Terminate agent run**), when a restored popup answer is already queued, when the session is sitting on a restored GUI prompt, or when a permission or preview popup is waiting for your answer. Deepsand waits until the resumed CLI has loaded its prompt input before submitting `/continue` or a queued answer, and holds typed input until that submission finishes. Each project can override the global auto-continue setting in **Permissions → On launch** (**Use global setting**, **Always continue** or **Never auto-continue**). Automatic continue starts sandboxes and may spend model tokens, so the global setting can be turned off.

### Can I use Deepsand without internet access?

The model needs its endpoint. With the `none` network mode, only that endpoint is reachable through the Deepsand proxy. Package installs and other network access will fail unless you allow the hosts they need.

### Why did the sandbox pause or Docker Desktop go to sleep?

After five quiet minutes Deepsand pauses the sandbox to save CPU. After thirty quiet minutes, when every sandbox is already paused, it stops Docker Desktop to free the VM's memory. Interacting with a popup counts as activity, so reading or filling one in does not trigger the idle timer. The project list shows **idle** or **held**, and the Docker status shows **Docker asleep** with a Start button; the next Run wakes it automatically.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Previews and permissions</h2></summary>
<div class="faq-category-body">

### What are HTML previews and image display?

They let the assistant show something in the Deepsand window instead of describing it only in the terminal: a static page mockup, a screenshot, a chart, or a carousel of images. Image display is on by default; HTML previews are off by default. Each has three answers in **Tools → Agent interface**: **Default**, **Enabled** and **Disabled**. **Default** follows your custom global default in **Settings → Agent → New project defaults**, then Deepsand's built-in default, and a project's own **Enabled** or **Disabled** choice wins.

An HTML preview is sanitised on the host, runs no JavaScript, and cannot load remote pages or files from your computer. An image preview accepts PNG, JPEG, GIF and WebP from the project or a shared folder. A carousel can hold up to 12 images, browsable with arrows, dots or the arrow keys.

For ordinary preview controls, the assistant may add buttons, text fields, image fields and file fields, and either kind of preview can carry a short question form: one optional comment or a series of questions submitted together. They are optional, and their labels are the assistant's own wording. The exception is an image task review: Deepsand renders its own fixed **Mark task complete** and **Mark task not complete** buttons, and the assistant supplies only the task id. Image and file fields accept a native picker or a drop; a dropped folder can be granted read or read/write access, or copied into the sandbox's temporary incoming folder. A preview answer is not a permission: it never grants a folder, network destination or secret. Use the **…** menu to terminate the current agent run or block a display capability for the project; blocking is final until you turn it back on in Tools. See [Desktop features](./desktop) for the full flow.

### Why do buttons inside an HTML preview do nothing?

They are part of a static page, not live controls. JavaScript is disabled deliberately, so an agent cannot run code in Deepsand's privileged window. If the assistant wants a choice, it must add host-rendered buttons, text fields or a question form below the preview; those are the controls that send an answer.

### What happens to an open preview or permission request when Deepsand closes?

Deepsand caches it. On the next Run it resumes the last conversation and reopens the popup with a **Restored from an earlier session** note. Answering it feeds the decision back into that resumed conversation; the old in-container tool call is never re-executed, so the popup does not reopen after you answer it. Deepsand waits until the resumed CLI reports that its prompt input is ready, then submits the queued answer and retries if the first submit is coalesced, so the work is not lost with the stopped process. Input typed during the submission is held and delivered afterward. A restored popup answer is not followed by an automatic `/continue`; the answer is already the continuation.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal and quitting</h2></summary>
<div class="faq-category-body">

### How do I add a newline to a prompt?

Press `Shift+Enter` or `Ctrl+J` where you want the break. `Enter` alone sends the prompt. Pasted multi-line text is inserted with its line breaks intact rather than being sent one line at a time.

### What does Ctrl+C do now?

It copies the terminal selection. With no selection it does nothing, and it never interrupts. Use `Ctrl+T` to interrupt the running turn or command; `Esc` also interrupts the current model turn. `Ctrl+Shift+C` is another copy shortcut.

Interrupting a turn also withdraws any permission request or preview that turn was waiting on, so the popup does not outlive the conversation that asked for it.

### How do I search the terminal?

Press `Ctrl+F`. A find bar opens over the terminal and takes keyboard focus; typing highlights every match in the scrollback and shows the current position and total. `Enter` moves to the next match, `Shift+Enter` to the previous one, and `Esc` closes the bar and returns focus to where it was before. Opening or closing the bar does not resize the terminal.

`Ctrl+Delete` and `Ctrl+Backspace` delete the next or previous word in the prompt and in free-text question answers. If you press `Up` to browse prompt history and then `Down` back past the newest entry, any unsent draft you were typing is restored.

### Can I use a normal shell?

Yes. Above the terminal, switch from **Agent** to **Shell**. Shell mode opens `bash -l` as the sandbox user in the same running container, with the project at `/workspace` and the same grants. It is useful for inspecting files or running a command without asking the model. The agent keeps its own process and conversation, and switching back repaints the terminal instead of leaving it blank. The shell is still inside the read-only root and permission boundary, so it cannot install packages or reach anything the container does not already have.

### How do I attach a screenshot or a file?

Drag one or more files or folders onto the terminal, or paste a screenshot or file with `Ctrl+V`. Deepsand inserts the sandbox path into the prompt as text; review it and press `Enter` to send. A file inside the project or a granted folder is referenced where the sandbox already sees it. A small file from anywhere else is copied into an ephemeral incoming folder after you confirm, and the **Don't warn me again** choice is in **Settings → General → Behaviour**. A dropped folder opens a choice between a read grant, a read/write grant, copying it in, or cancelling; cancelling leaves the prompt's text in place.

Files larger than 64 MiB go to the sandbox's disk-backed attachments folder in its persistent state volume instead of the RAM-backed `/tmp`. Files of 128 MiB or larger show their size and ask for confirmation before copying; the same dialog handles the outside-project question when both apply. Pasted or picked files are capped at 25 MB. A very large file placed in the project folder is already visible at `/workspace` and needs no copy at all.

### How do I quit Deepsand completely?

Use the power button at the bottom of the left sidebar and choose **Quit to Desktop**. It removes the tray icon, closes the window and stops the sandboxes, even when **close to tray** is turned on. The same menu has **Minimize to Tray** and a Docker action that starts or restarts Docker Desktop. Quitting also quits Docker Desktop by default, after the sandboxes are stopped and only when no other container is running, so the VM does not stay resident; **Settings → General → Closing → Quit Docker Desktop when Deepsand quits** turns it off. The tray's **Quit and stop the sandboxes** follows the same rule. The normal close button follows **Settings → General → Closing** instead.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Updates, tools, and security</h2></summary>
<div class="faq-category-body">

### How do I update Deepsand?

Open **Settings**, then **Updates**, and check for a newer version. Release builds download signed updates and restart the app after installing one. Installing an update stops running sandboxes.

### Is there a command-line interface?

Yes. `deepsandctl` provides headless commands such as `doctor`, `plan`, `run`, `watch`, `requests` and `network`. The desktop app and the CLI share the same policy code in `deepsand-core`.

### How do I report a security issue?

Do not open a public issue for a security problem. Contact the maintainers privately through the repository's security reporting channel and include enough detail to reproduce the problem.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Tasks, agents, and appearance</h2></summary>
<div class="faq-category-body">

### How do I queue tasks for the agent?

Open the **Tasks** tab, write a task in the composer and choose **Auto-send** if the agent should start it as soon as it is at its prompt. You can attach files or folders, edit or reorder tasks, answer an agent's question, and accept or dismiss suggested follow-up tasks. The queue is data for the agent, not a permission: nothing in a task can widen what the sandbox can reach. See [Tasks and completion approval](./desktop#tasks-and-completion-approval).

### What are task-review buttons and image approval?

When an image finishes an active task, Deepsand can show its own fixed **Mark task complete** and **Mark task not complete** buttons below the image. Their labels and green/red styling are controlled by Deepsand, not the assistant, which supplies only the task id. Complete marks the task done; not complete keeps it open and blocks the assistant's `deepsand_task_complete` tool for that task until you approve a later review.

Choose **Settings → Agent → Task completion** to make **Allow silent completion** (default) or **Require image approval** the global default. Each task can override it with its **Completion** selector. A task-review click is never a permission grant; it only updates the task list.

### What is the Agents tab?

It shows the main DeepCode agent and the subagents it runs inside the same CLI process. The tree lists status and token usage, and you can open read-only transcripts for several agents. Selecting an agent focuses the shared terminal on that session; it does not start a second agent. Subagents inherit the same project sandbox and permissions and cannot grant extra access.

### How do I change the theme or turn on sound effects?

Open **Settings → Theme** to choose Midnight, Candy Dusk, Daylight, Frutiger Aero, Sunset Ember, T-Rex Runner or Vaporwave Sunset. Themes apply immediately, and **Theme motion** or **Animation speed** can tone down or remove decorative animations. The Vaporwave theme also has palette, horizon speed (60–160 BPM) and CRT scanline controls.

Open **Settings → Sound effects** to enable alert sounds (off by default), choose a sound and volume per event, upload custom audio up to 8 MB per file, and limit playback to when you are away from the keyboard, when the window is unfocused, or both. Themes and sounds are local preferences and never change the sandbox.

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
