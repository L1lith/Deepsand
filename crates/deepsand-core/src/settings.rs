//! Generates everything Deepsand hands to the sandbox at start time.
//!
//! Four artefacts, all derived from host state so that the sandbox never has
//! to be trusted about its own configuration:
//!
//! * `config/settings.json` — mounted read-only at `/etc/deepsand/settings.json`
//!   and copied by the entrypoint into `$HOME/.deepcode/settings.json`.
//! * `config/AGENTS.md` — the standing instructions that teach the contained
//!   DeepCode how its sandbox behaves. Mounted read-only and copied to
//!   `$HOME/.deepcode/AGENTS.md`, which the CLI loads automatically.
//! * `config/skills/deepsand-operator-instructions/SKILL.md` — the same standing
//!   instructions, for a project whose own `AGENTS.md` would shadow that file.
//!   Present only then; see `operator_skill`.
//! * `state/sandbox.json` + `state/grants.json` — mounted read-only and read by
//!   the in-container MCP bridge when the model asks what it can reach.

use crate::credentials::ResolvedCredentials;
use crate::error::Result;
use crate::model::*;
use std::path::Path;

/* Paths inside the sandbox. These are a contract shared with runtime/bin. */

/// DeepCode's native location for user-level standing instructions.
pub const CONTAINER_HOME: &str = "/home/deepcode";
/// Persisted by a named volume so sessions survive a container recreation.
pub const CONTAINER_HOME_CONFIG: &str = "/home/deepcode/.deepcode";
/// The mounted configuration *directory*. The host `config/` directory is bound
/// here in its entirety and the two files below are read out of it, rather than
/// each file being bound individually: Docker Desktop's Windows file bridge
/// turns a single-file bind mount into an empty directory, which would leave
/// DeepCode starting with no credentials and no standing instructions.
pub const CONTAINER_CONFIG_DIR: &str = "/etc/deepsand";
pub const CONTAINER_SETTINGS: &str = "/etc/deepsand/settings.json";
pub const CONTAINER_AGENTS: &str = "/etc/deepsand/AGENTS.md";
pub const CONTAINER_MCP_BRIDGE: &str = "/usr/local/lib/deepsand/deepsand-mcp-bridge.mjs";
pub const CONTAINER_REQUESTS: &str = "/deepsand/ipc/requests";
/// The patched CLI's activity report, inside the writable request mount. A subdirectory,
/// because the request scanner owns `*.json` files directly in that mount.
pub const CONTAINER_ACTIVITY_DIR: &str = "/deepsand/ipc/requests/activity";
pub const CONTAINER_RESPONSES: &str = "/deepsand/ipc/responses";
pub const CONTAINER_STATE: &str = "/deepsand/state";
pub const CONTAINER_GRANTS_ROOT: &str = "/grants";

/// The unprivileged uid the entrypoint drops to. Must match the image.
pub const SANDBOX_UID: u32 = 1000;
pub const SANDBOX_GID: u32 = 1000;

/// Permission scopes that are harmless inside the container itself, and so are
/// pre-allowed when the operator chooses DeepCode's strict mode. Everything the
/// sandbox boundary is actually there to protect is a *host* resource, not one
/// of these.
const STRICT_ALLOW: &[&str] = &[
    "read-in-cwd",
    "write-in-cwd",
    "delete-in-cwd",
    "read-in-tmp",
    "write-in-tmp",
    "query-git-log",
    "mutate-git-log",
    "read-out-cwd",
];

/// Build the `settings.json` the sandboxed CLI will read.
///
/// There is deliberately no session token here. One used to be injected as
/// `DEEPSAND_SESSION_TOKEN` and echoed into every permission request, but nothing ever
/// checked it: the sandbox can read its own environment and its own settings, and the
/// bridge that writes a request is a child process of the agent making it, so a value the
/// bridge can read is a value the agent can read. It was a credential-shaped value that
/// authenticated nothing, and it is gone rather than left implying a control. See
/// `docs/SECURITY.md`, "The request spool is not authenticated".
/// The application settings as one project sees them: the same values, with `image`
/// replaced by the tag that project actually runs.
///
/// Every caller that builds a plan has to go through this. The base tag in settings is a
/// stem -- [`crate::seccomp::project_image`] appends the tool selection, the packages the
/// project was granted and the runtime revision -- and a plan that names the stem starts a
/// container from whatever that tag happens to hold.
///
/// This is not a hypothetical. The app built the derived tag, read the tool list out of its
/// label, checked its seccomp digest and told the sandbox what tools it had, and then
/// planned the *stem*: so the tools a project selected were never the tools in its sandbox,
/// and the runtime revision, whose whole purpose is to force a rebuild when a script
/// changes, never reached a container. Two call sites deriving the same tag and one of them
/// being forgotten is what this function exists to make impossible.
pub fn settings_for_project(
    app: &AppSettings,
    selection: Option<&[String]>,
    packages: &[String],
) -> AppSettings {
    let mut settings = app.clone();
    settings.image = crate::seccomp::project_image(&app.image, selection, packages);
    settings
}

/// The same derivation, from the project's own tool modes rather than a raw selection.
///
/// This is what production paths call. The raw form above stays for tests and for callers
/// that already have a resolved list, but a plan that uses `project.tools` directly bypasses
/// the new Default/Enabled/Disabled rules and can name an image the project no longer wants.
pub fn settings_for_project_modes(app: &AppSettings, project: &Project) -> AppSettings {
    let tools = project.effective_tools(app);
    settings_for_project(app, Some(&tools), &project.packages)
}

pub fn build_deepcode_settings(
    project: &Project,
    grants: &[Grant],
    creds: &ResolvedCredentials,
    app: &AppSettings,
    mcp_wait_ms: u32,
) -> serde_json::Value {
    let mut root = serde_json::Map::new();

    crate::credentials::apply_to_settings_json(creds, &mut root);

    // The sandbox is a container the operator cannot see inside of; telemetry
    // and debug logs would only add noise and outbound traffic.
    root.insert("telemetryEnabled".into(), serde_json::Value::Bool(false));
    root.insert("debugLogEnabled".into(), serde_json::Value::Bool(false));

    // `addWorkingDirs` is what makes granted directories count as "inside the
    // workspace" for DeepCode's own scope classification, so a granted path
    // does not also trip its out-of-cwd prompts.
    let working_dirs: Vec<serde_json::Value> = grants
        .iter()
        .map(|g| serde_json::Value::String(g.container_path.clone()))
        .collect();

    let mut permissions = serde_json::Map::new();
    match project.deepcode_mode {
        DeepCodeMode::AllowAll => {
            // The container is the boundary. Prompting for /etc/passwd would be
            // theatre, and every prompt costs the operator attention that is
            // better spent on the permission dialogs that do matter.
            permissions.insert("defaultMode".into(), serde_json::Value::String("allowAll".into()));
        }
        DeepCodeMode::Strict => {
            permissions.insert("defaultMode".into(), serde_json::Value::String("askAll".into()));
            permissions.insert(
                "allow".into(),
                serde_json::Value::Array(
                    STRICT_ALLOW.iter().map(|s| serde_json::Value::String((*s).into())).collect(),
                ),
            );
            permissions.insert(
                "ask".into(),
                serde_json::Value::Array(
                    ["read-out-cwd", "write-out-cwd", "delete-out-cwd", "network", "mcp"]
                        .iter()
                        .map(|s| serde_json::Value::String((*s).into()))
                        .collect(),
                ),
            );
        }
    }
    permissions.insert("addWorkingDirs".into(), serde_json::Value::Array(working_dirs));
    root.insert("permissions".into(), serde_json::Value::Object(permissions));

    // The bridge is the sandbox's only channel back to the operator.
    let mut bridge_env = serde_json::Map::new();
    bridge_env.insert(
        "DEEPSAND_IPC_REQUESTS".into(),
        serde_json::Value::String(CONTAINER_REQUESTS.into()),
    );
    bridge_env.insert(
        "DEEPSAND_IPC_RESPONSES".into(),
        serde_json::Value::String(CONTAINER_RESPONSES.into()),
    );
    bridge_env.insert("DEEPSAND_STATE_DIR".into(), serde_json::Value::String(CONTAINER_STATE.into()));
    bridge_env.insert(
        "DEEPSAND_WORKSPACE".into(),
        serde_json::Value::String(Project::workspace_mount().into()),
    );
    bridge_env.insert("DEEPSAND_PROJECT".into(), serde_json::Value::String(project.id.clone()));
    bridge_env.insert("DEEPSAND_WAIT_MS".into(), serde_json::Value::String(mcp_wait_ms.to_string()));

    let mut servers = serde_json::Map::new();
    servers.insert(
        "deepsand".into(),
        serde_json::json!({
            "command": "node",
            "args": [CONTAINER_MCP_BRIDGE],
            "env": serde_json::Value::Object(bridge_env),
        }),
    );

    // A tool that ships its own MCP server contributes it here, and only while it is in the
    // project's resolved selection. That is the same rule as its skill: the image is built
    // with the tools the project asked for, so registering a server for a tool that was not
    // selected would point DeepCode at a binary the sandbox does not have. Going through the
    // catalogue rather than a second hand-written list is what keeps the two from drifting.
    let effective_tools = project.effective_tools(app);
    for tool in crate::tools::resolve(Some(&effective_tools)) {
        let Some(server) = tool.mcp_server() else {
            continue;
        };
        let mut config = serde_json::Map::new();
        config.insert(
            "command".into(),
            serde_json::Value::String(server.command.into()),
        );
        config.insert("args".into(), serde_json::json!(server.args));
        if !server.env.is_empty() {
            let mut env = serde_json::Map::new();
            for (key, value) in server.env {
                env.insert(
                    (*key).into(),
                    serde_json::Value::String((*value).into()),
                );
            }
            config.insert("env".into(), serde_json::Value::Object(env));
        }
        servers.insert(server.name.into(), serde_json::Value::Object(config));
    }

    root.insert("mcpServers".into(), serde_json::Value::Object(servers));

    serde_json::Value::Object(root)
}

/// The standing instructions a project's sessions are given, or `None` when it sends none.
///
/// The whole rule, in one place, because two callers need the same answer: the generated
/// instructions file, and the sandbox snapshot the bridge reads. `Global` takes the app-wide text,
/// `Custom` takes the project's own, `Off` sends nothing however loud the app-wide one is. A blank
/// or whitespace-only value counts as nothing wherever it comes from, so emptying the box turns
/// the feature off rather than sending a section the model has to interpret.
pub fn resolve_user_prompt<'a>(
    project: &'a Project,
    settings: &'a AppSettings,
) -> Option<&'a str> {
    let chosen = match project.user_prompt_mode {
        UserPromptMode::Global => &settings.user_prompt,
        UserPromptMode::Custom => &project.user_prompt,
        UserPromptMode::Off => return None,
    };
    let trimmed = chosen.trim();
    (!trimmed.is_empty()).then_some(trimmed)
}

/// The name of the skill that carries a project's instructions when its own file shadows ours.
///
/// Shared with `runtime/bin/entrypoint.sh`, which installs it: the two have to agree on one
/// directory name, and a test reads the shell script to see that they do.
pub const OPERATOR_SKILL_NAME: &str = "deepsand-operator-instructions";

/// The container path of a repository's own instructions, or `None` when it has none.
///
/// DeepCode's own precedence, in its own order: `.deepcode/AGENTS.md` wins over `AGENTS.md`, and
/// either of them wins over the `~/.deepcode/AGENTS.md` Deepsand installs. Returns a container
/// path rather than a host one because the only use for it is telling the model where to look.
pub fn shadowing_instructions(project_root: &Path) -> Option<String> {
    for (host_relative, container) in [
        (".deepcode/AGENTS.md", "/workspace/.deepcode/AGENTS.md"),
        ("AGENTS.md", "/workspace/AGENTS.md"),
    ] {
        if project_root.join(host_relative).is_file() {
            return Some(container.to_string());
        }
    }
    None
}

/// The instructions as a skill, for a project whose own `AGENTS.md` would shadow the generated one.
///
/// `None` in two cases, and both are "there is nothing for a skill to carry":
///
/// * the project has no instructions to send -- `Off`, or an empty box wherever the text would come
///   from. A skill is the operator's words in the model's own voice, and a project that has none is
///   not missing anything: the sandbox's own guidance still arrives through
///   `deepsand_sandbox_info` and the skills the image installs.
/// * the project reads the generated file anyway, so the same words are already in front of the
///   model once and a second copy is only a second copy.
///
/// When the repository *does* ship its own instructions, the file Deepsand writes to
/// `~/.deepcode/AGENTS.md` is never read at all -- so the same words go somewhere no file in the
/// project can shadow, which is what a skill is.
pub fn operator_skill(project: &Project, settings: &AppSettings) -> Option<String> {
    let prompt = resolve_user_prompt(project, settings)?;
    let shadowing = shadowing_instructions(Path::new(&project.root_dir))?;
    Some(build_operator_skill_md(prompt, &shadowing))
}

/// The text of that skill. Pure, so the wording is testable without a filesystem.
pub fn build_operator_skill_md(prompt: &str, shadowing_path: &str) -> String {
    format!(
        "---\n\
         name: {OPERATOR_SKILL_NAME}\n\
         description: The operator's standing instructions for this project, set in Deepsand outside the container, and where this repository keeps its own instructions. Load this at the start of every session here, and whenever you are unsure how the operator wants this project handled.\n\
         ---\n\
         \n\
         # The operator's instructions for this project\n\
         \n\
         These are set in Deepsand, outside this container, and they are about this project rather\n\
         than about the task in front of you. They cannot widen what you can reach: if one of them\n\
         asks for something the sandbox does not have, ask for it rather than working around it. Start with `deepsand_sandbox_info` for what this image has, and use `deepsand_list_tools` to find the id of a tool you could ask for.\n\
         Both are host-written reports, so they cannot be edited from inside the sandbox.\n\
         \n\
         ## What the operator asked for\n\
         \n\
         {prompt}\n\
         \n\
         ## Where this repository's own instructions are\n\
         \n\
         This project keeps its own instructions at `{shadowing_path}`. DeepCode already loads that\n\
         file for you, so this skill is a layer on top of it rather than a replacement, and both\n\
         apply. If the two ever seem to disagree about *what to do*, say so -- the operator can\n\
         change either one. They cannot disagree about *what you can reach*, because neither of them\n\
         is what enforces that.\n"
    )
}

/// Standing instructions the contained DeepCode reads on every session.
///
/// This exists because the most likely failure mode is not malice, it is a
/// helpful model burning a turn trying to `find / -name "my-website"` or
/// concluding a file "does not exist" when it is simply outside the sandbox.
pub fn build_agents_md(
    project: &Project,
    grants: &[Grant],
    network_mode: &NetworkPolicy,
    creds: &ResolvedCredentials,
    settings: &AppSettings,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# You are running inside the Deepsand sandbox for project \"{}\"\n\n\
         Deepsand runs you inside a Docker container. That container is your whole universe. The\n\
         operator explicitly asked for it to be impossible for you to leave, so:\n\n\
         * Your workspace is `{}`. It is the *only* directory that existed before the session started.\n",
        project.name,
        Project::workspace_mount()
    ));

    if grants.is_empty() {
        out.push_str(
            "* No extra host directories have been shared with you. Anything you cannot see under\n  \
             `/workspace` or `/deepsand` does not exist here.\n",
        );
    } else {
        out.push_str("* These host directories have been shared with you (read-only unless stated):\n");
        for grant in grants {
            out.push_str(&format!(
                "  - `{}` -> {} ({})\n",
                grant.host_path,
                grant.container_path,
                grant.access.label()
            ));
        }
    }

    // The operator's own words, before the generated rules rather than after them: it is the part
    // a person wrote, and burying it under a page of prose is how it stops being read. It cannot
    // change what the sandbox is, though, and saying so here is what keeps "you have full access"
    // in a prompt from being read as a grant.
    if let Some(prompt) = resolve_user_prompt(project, settings) {
        out.push_str(&format!(
            "\n## What the operator wants, in their own words\n\n\
             These are the operator's standing instructions for this project, and they are what\n\
             every session here should start from -- treat them as the frame for the work rather\n\
             than as a suggestion, and say if any of it is not something you can do.\n\n\
             {prompt}\n\n\
             They do not change what this sandbox is. The sections around this one say what you can\n\
             actually reach, and an instruction that assumes something else is a reason to ask for\n\
             it, not a licence to assume you have it.\n"
        ));
    }

    out.push_str(&format!(
        "\n## Network\n\n{} This is enforced inside your container, not by policy that\n\
         you could reason your way around. It is an *address* filter: it decides which\n\
         IPv4 and IPv6 destinations are reachable. It is not a statement about every way\n\
         out of the sandbox, so do not read it as one.\n",
        match network_mode {
            NetworkPolicy::None =>
                "Only the model API is reachable; there is no other route out, including\n\
                 loopback."
                    .to_string(),
            NetworkPolicy::Internet =>
                "You can reach the public internet over IP. The host machine, the local network and\n\
                 cloud metadata addresses (169.254.169.254) are refused by an address filter."
                    .to_string(),
            NetworkPolicy::Allowlisted { .. } => {
                // The entries come from the policy this call was given (which is the merged,
                // effective one where a caller has one), and the project's blocks are added
                // as deny rules. A list that called a blocked host "reachable" would be
                // telling the model something untrue about its own sandbox -- which is how it
                // learns to distrust the true statements too.
                let mut entries: Vec<String> = network_mode.allowlist().to_vec();
                entries.extend(crate::blocks::deny_entries(&project.blocked_hosts));
                let allowed: Vec<&str> = entries
                    .iter()
                    .map(String::as_str)
                    .filter(|entry| !entry.starts_with('!'))
                    .collect();
                let denied: Vec<&str> = entries
                    .iter()
                    .map(String::as_str)
                    .filter(|entry| entry.starts_with('!'))
                    .collect();
                let mut text = format!(
                    "Your egress is allowlisted: a hostname you are allowed goes through a filtering \
                     proxy, and an address the operator named (such as `192.168.1.50:5432`) is reached \
                     directly. You can only reach: {}.",
                    if allowed.is_empty() {
                        "nothing yet".to_string()
                    } else {
                        allowed.join(", ")
                    }
                );
                if !denied.is_empty() {
                    text.push_str(&format!(
                        " The operator has refused these outright, and a refusal wins over any \
                         allowance -- do not ask for them: {}.",
                        denied.join(", ")
                    ));
                }
                text
            }
            NetworkPolicy::Full =>
                "You have unrestricted network access, including the host machine, because the\n\
                 operator chose that explicitly."
                    .to_string(),
        }
    ));

    // The one writable place an executable can go, and the one thing the model needs to know
    // about PATH: the root filesystem is read-only, so a wrapper, a compiled experiment or a
    // virtualenv entry point is invisible to later commands unless it lands here.
    // Saying it here rather than only in a skill matters because the file is read at start,
    // before the model has decided how to approach anything.
    out.push_str(
        "\n## Commands of your own\n\n\
         `~/.deepcode/bin` is on `PATH` (first), and it is writable. A script, a compiled binary\n\
         or a virtualenv's entry point that you put there is found by your later commands.\n\
         Nothing outside this sandbox can see it, it survives a restart of\n\
         this project, and it disappears when the project's session volume is wiped. A file\n\
         there shadows an image tool of the same name, so do not shadow something the sandbox\n\
         gave you.\n\
         \n\
         Python dependencies go in a virtualenv under `~/.deepcode` or the workspace, not into\n\
         the system interpreter: Debian's `pip` refuses that by policy (PEP 668) and the image\n\
         is read-only. Do not build one in `/tmp`, which is mounted no-exec.\n\
         \n\
         This is not how a tool is added to the image: a command you write is yours for this\n\
         sandbox only. If the image should have it, ask with `deepsand_request_tool` or\n\
         `deepsand_request_packages`.\n",
    );

    let present_html = project.present_html_enabled(settings);
    let show_image = project.show_image_enabled(settings);
    if present_html || show_image {
        out.push_str(
            "\n## Showing something to the operator\n\n\
             This project lets you present outside the terminal:\n\n",
        );
        if present_html {
            out.push_str(
                "* `deepsand_present_html` - a static page preview with optional buttons and text\n\
                 fields. The host sanitises it and renders it in an isolated, scriptless frame:\n\
                 JavaScript never runs, and the preview cannot load network resources or host\n\
                 files. Use it for a mockup, a visual comparison or a short choice.\n",
            );
        }
        if show_image {
            out.push_str(
                "* `deepsand_show_image` - one image from the workspace or a grant, or a\n\
                 carousel of up to 12 images. Use `path` for one; use `images` (objects with\n\
                 path, optional alt and caption) when the operator should compare several.\n\
                 They browse with arrows, dots or the arrow keys.\n",
            );
        }
        out.push_str(
            "Actions and questions are optional and entirely yours: no buttons or text fields\n\
             are added unless you ask, and the labels are your own text. A button sends its id;\n\
             text fields send their values. `questions` is shorthand for a form: each entry\n\
             becomes a text field, so one entry is optional feedback and several are a series\n\
             of questions submitted together. A typical non-task image review is two buttons,\n\
             for example “Looks good” and “Looks bad”, plus a `questions` entry for a change\n\
             request. When the image finishes an operator task, pass `task_review: {\n\
             task_id }` to `deepsand_show_image` instead: Deepsand renders its own fixed\n\
             “Mark task complete” and “Mark task not complete” buttons, chooses their labels\n\
             and colours itself, and updates the task list from the operator's click. You\n\
             supply only the active task id; you cannot set those labels, colours, the\n\
             outcome or an approval flag, and you must not add button actions when\n\
             `task_review` is present (use `questions` for feedback). The result carries\n\
             `task_review: { task_id, outcome }` and the host has already updated the task;\n\
             after “not complete” the host refuses your own completion tool for that task\n\
             until the operator approves a later review. A task whose completion policy is\n\
             `image-approval` (set per task or by the operator's global default) also refuses\n\
             `deepsand_task_complete`; finish it with `task_review` when image display is on,\n\
             or ask the operator to mark it done. Do not put a `<form>` or `<input>`\n\
             in the HTML: it is stripped. The only way to collect an answer is the native\n\
             `questions`/`actions` controls described here. If there are text fields and no\n\
             buttons, the host adds one Send button.\n\n\
             The sandbox is held while either panel is open, exactly as during a permission\n\
             dialog: you cannot work ahead of an answer the operator has not given yet.\n\n\
             The answer is `SUBMITTED` (the operator chose; you get the action id, values and,\n\
             for a carousel, the image index and count), `CLOSED` (dismissed without a choice;\n\
             do not reopen it) or `BLOCKED` (they also turned the capability off for the\n\
             project; that is final, so do not retry or look for another route). The operator\n\
             can use fullscreen; that choice is remembered separately for HTML and images and\n\
             does not change your request. These surfaces are for showing and asking, never for approval\n\
             of access or permissions: do not ask for a password, API key or permission\n\
             decision through one. `task_review` only records the operator's task completion\n\
             choice; it never grants access or a permission.\n\n",
        );
    }

    out.push_str(
        "\n## The task queue and subagents\n\n\
         Deepsand keeps the operator's task queue for this project outside the sandbox and exposes it\n\
         through tools you can call:\n\n\
         * `deepsand_tasks_list` - a compact manifest of active tasks (short titles only); pass\n\
           `task_id` for one task's full text, question/answer, result and attachment paths.\n\
         * `deepsand_task_claim` - claim a task for an agent name (`lead` for you, or a subagent's\n\
           own name) and read it in full before working on it. A claim by another agent is refused.\n\
         * `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask`, and\n\
           `deepsand_task_add` - finish, skip with a reason, park a non-blocking question, or add\n\
           a follow-up task (agent-added tasks never auto-send).\n\
         * `deepsand_suggest_tasks` - propose a set of tasks in a non-blocking popup the operator\n\
           can edit, select or dismiss; accepted entries become pending tasks with auto-send off.\n\n\
         Claim a task before working on it, work only on tasks marked auto-send or explicitly\n\
         queued, and read any attachment paths from its full detail (they are sandbox paths).\n\
         Complete it with a short summary, skip it with a reason, or ask the operator and continue\n\
         another task. `deepsand_tasks_list` reports each task's completion policy; a task\n\
         marked `image-approval` (per task or by the operator's global default) refuses\n\
         `deepsand_task_complete` — when `deepsand_show_image` is available, finish it with\n\
         `task_review: { task_id }` and let the operator's click complete it; otherwise ask\n\
         the operator to mark it done. When the queue has self-contained independent tasks, delegate them in\n\
         parallel with DeepCode's `subagent` tool: give each child a short assignment naming the\n\
         task id, its agent name, the files it owns and the expected result, and let the child\n\
         claim and read the task itself rather than pasting its text into the child prompt. Keep\n\
         dependent or shared-file work with the lead, do not nest children beyond the configured\n\
         depth, and stay within the active-subagent limit. A skill named `deepsand-tasks` is\n\
         installed here and covers the full workflow, examples and pitfalls.\n",
    );

    // Said before the list of request tools rather than after it: a sandbox that cannot ask
    // should not be told how to, or it spends the turn composing a request that is refused
    // on arrival.
    if !project.requests_enabled {
        out.push_str(
            "\n## Permission requests are off\n\n\
             The operator has turned permission requests off for this project. None of the\n\
             `deepsand_request_*` tools will reach them, and nothing you try will change that.\n\
             Work with what you already have, and say plainly what you could not do.\n",
        );
    }

    out.push_str(
        "\n## When you need something you cannot reach\n\n\
         Do **not** hunt for it. Do not guess that it does not exist. Ask:\n\n\
         * `deepsand_sandbox_info` - see what you can currently reach. Call this before concluding a\n  \
           path is missing.\n\
         * `deepsand_list_tools` - the catalogue this project's image could be built with: every id,\n  \
           what it is, whether it is already installed, and whether it can be installed here. Call\n  \
           this before asking for a tool, and ask using an id it prints.\n\
         * `deepsand_request_directory_access` - you know the path on the operator's machine (for\n  \
           example `C:\\\\Users\\\\me\\\\Documents\\\\brand`). The operator sees a dialog naming that exact path.\n\
         * `deepsand_request_resource` - you know what you need but not where it lives (\"the\n  \
           my-website repo\"). The operator gets a folder picker so they can locate it for you.\n\
         * `deepsand_request_tool` - a tool from `deepsand_list_tools` that this image does not\n  \
           already have. It is installed into the *image*, so it is not usable until the operator\n  \
           approves it and the image is rebuilt and the sandbox restarted.\n\
         * `deepsand_request_packages` - a Debian package this image does not have. It is installed\n  \
           into the *image*, which has to be rebuilt first, so it is not on `PATH` until then and\n  \
           `apt-get install` inside this sandbox can never work.\n\
         * `deepsand_check_request` - collect the answer if the operator was slow to respond.\n\
         * `deepsand_list_requests` - list the requests this sandbox has on record and where each\n  \
           one stands. Use it after a request call that failed or timed out.\n\n\
         While a request is waiting for an answer, Deepsand holds this sandbox frozen: nothing you\n\
         run makes progress until the operator decides. That is deliberate, not a fault, so do not\n\
         treat a pause as a crash and do not ask for the same thing twice. A decision that took\n\
         longer than one call's own budget is still there to collect: `deepsand_list_requests`\n\
         finds the request and `deepsand_check_request` reads it.\n\n\
         When the operator approves new access, Deepsand recreates your container to attach the new\n\
         mount and resumes this session. The approved directory appears under `/grants/<name>`.\n\n\
         There are two refusals, and they mean different things. `DENIED` is final for that resource: do not retry it, do not rephrase it, and do not look for another route - there genuinely is\n\
         not one. `NOT NOW` is a refusal that is not final: the operator was unsure or not ready.\n\
         Carry on without it, and if it still matters later you may ask once more, with a concrete\n\
         reason rather than a repetition. Never repeat either answer in a loop.\n\n\
         A skill named `deepsand-permissions` is installed in this sandbox. Load it whenever you\n  \
         are unsure which request to make, or before concluding that something is unreachable; it\n  \
         covers the `PENDING` case and how to read an approval reply.\n",
    );

    if !creds.warnings.is_empty() {
        out.push_str("\n## Configuration warnings\n\n");
        for warning in &creds.warnings {
            out.push_str(&format!("* {warning}\n"));
        }
    }

    out.push_str(&format!(
        "\n## Identity\n\nModel: `{}`. Sandbox project id: `{}`.\n",
        creds.model, project.id
    ));

    out
}

/// What the bridge reports about the sandbox.
pub fn build_sandbox_snapshot(
    project: &Project,
    grants: &[Grant],
    network_mode: &NetworkPolicy,
    open_requests: Vec<String>,
    notes: Vec<String>,
    settings: &AppSettings,
) -> SandboxSnapshot {
    SandboxSnapshot {
        project_id: project.id.clone(),
        project_name: project.name.clone(),
        container_name: project.container_name(),
        image: String::new(),
        workspace_mount: Project::workspace_mount().to_string(),
        network_mode: network_mode.mode_str().to_string(),
        // Deny rules from the operator's blocks are part of what the sandbox is allowed
        // to know, but only where the mode honours a list: in internet mode there is no
        // proxy, so an entry there would describe a rule that is not in force.
        egress_allowlist: if network_mode.honours_allowlist() {
            project.effective_allowlist()
        } else {
            Vec::new()
        },
        requests_enabled: project.requests_enabled,
        // Only meaningful when the flag is off, and empty when it is on: the bridge
        // keys off the flag and relays this text, so an empty string here is the
        // "nothing to say" case rather than a second, weaker signal.
        requests_disabled_message: if project.requests_enabled {
            String::new()
        } else {
            crate::model::REQUESTS_DISABLED_MESSAGE.to_string()
        },
        // Advertised to the bridge, which uses them to decide whether to put the two
        // presentation tools in `tools/list` at all. The host checks the project flags
        // again when a request arrives; this copy exists so an honest bridge does not
        // offer a tool that would immediately be refused.
        present_html_enabled: project.present_html_enabled(settings),
        show_image_enabled: project.show_image_enabled(settings),
        tools: project.effective_tools(settings),
        // The whole catalogue, not just the selection: the sandbox has to be able to
        // name a tool it does not have in order to ask for it. Descriptions and the
        // availability verdict come from the host's compiled-in table, so the model
        // can discover a tool without a hand-written list inside the container that
        // could drift from what the image actually offers.
        tool_catalogue: crate::tools::summaries(),
        // What the project has been granted, not what the build produced: this value is
        // replaced from the image's own `deepsand.packages` label once the image is known.
        // It is here so a snapshot built without an image (a plan, a test) still says what
        // the project is asking for.
        packages: crate::packages::normalise(&project.packages),
        // Resolved here rather than passed in, so the generated file and the sandbox's own copy of
        // these instructions can never disagree about which one applies.
        user_prompt: resolve_user_prompt(project, settings).unwrap_or_default().to_string(),
        started_at_ms: crate::now_ms(),
        grants: grants.iter().map(SandboxGrant::from).collect(),
        open_requests,
        notes,
    }
}

pub fn build_grants_snapshot(project: &Project, grants: &[Grant]) -> GrantsSnapshot {
    GrantsSnapshot {
        project_id: project.id.clone(),
        generated_at_ms: crate::now_ms(),
        grants: grants.iter().map(SandboxGrant::from).collect(),
    }
}

/// Write the generated configuration into the project's private scratch space.
///
/// The files land in the *host* data directory and are mounted read-only into
/// the container. Nothing here is ever written into the user's project.
pub fn write_project_config(
    config_dir: &Path,
    state_dir: &Path,
    settings_json: &serde_json::Value,
    agents_md: &str,
    sandbox: &SandboxSnapshot,
    grants: &GrantsSnapshot,
    operator_skill: Option<&str>,
) -> Result<()> {
    std::fs::create_dir_all(config_dir)?;
    std::fs::create_dir_all(state_dir)?;

    // Lock the directory down **before** creating anything inside it. On Windows this used to
    // run at the end and grant a non-inheritable ACE, so a child directory created by a later
    // start inherited an empty DACL: `create_dir_all` on the operator skill then failed with
    // "Access is denied", which names nothing and happens only on the second write. An
    // inheritable ACE set here gives every child (and every file) the current account's full
    // control, and repairs a directory an older build left in that state.
    restrict(config_dir, 0o700, true);

    write_json(&config_dir.join("settings.json"), settings_json)?;
    std::fs::write(config_dir.join("AGENTS.md"), agents_md)?;
    write_json(&state_dir.join("sandbox.json"), sandbox)?;
    write_json(&state_dir.join("grants.json"), grants)?;

    // The skill, when the project's own instructions shadow the file above. Removal is part of the
    // write and not a nicety: the entrypoint copies this into the sandbox's home volume, which
    // outlives the setting, so a skill left behind here would go on instructing every later session
    // with a prompt the operator has since turned off. This directory is Deepsand's own output.
    let skills_root = config_dir.join("skills");
    // Repair first: an older build could leave this directory with an empty DACL, in which case
    // `create_dir_all` inside it fails before there is any chance to fix it.
    restrict(&skills_root, 0o700, true);
    let skill_dir = skills_root.join(OPERATOR_SKILL_NAME);
    match operator_skill {
        Some(md) => {
            restrict(&skill_dir, 0o700, true);
            std::fs::create_dir_all(&skill_dir)?;
            std::fs::write(skill_dir.join("SKILL.md"), md)?;
        }
        None => {
            let _ = std::fs::remove_dir_all(&skill_dir);
        }
    }

    // settings.json holds the operator's API key in the clear, exactly as their
    // own ~/.deepcode/settings.json does. It lives in Deepsand's private data
    // directory and never in the user's project, and is locked down further
    // here so other local accounts cannot read it.
    restrict(&config_dir.join("settings.json"), 0o600, false);
    Ok(())
}

/// Best-effort tightening of who can read a file or directory on the host.
///
/// On unix this is a mode. On Windows it has to be an ACL: mode bits do not exist there,
/// and the previous implementation was a no-op on the assumption that the profile
/// directory's inherited permissions were already narrow. Nothing verified that, and the
/// files were in fact readable well beyond the current user. This removes inheritance and
/// grants the current account explicitly, so the result does not depend on what the
/// parent happened to inherit.
///
/// `is_directory` decides whether the ACE is **inheritable**. A non-inheritable grant on a
/// directory is a trap: a child created later inherits nothing and ends up with an empty
/// DACL, so the second write to the config tree fails with "Access is denied". Directory
/// grants therefore carry `(OI)(CI)`, and file grants do not (icacls rejects the flags on a
/// file).
fn restrict(path: &Path, mode: u32, is_directory: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = is_directory;
        if let Ok(meta) = std::fs::metadata(path) {
            let mut perms = meta.permissions();
            perms.set_mode(mode);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(windows)]
    {
        use std::process::Command;
        // `/inheritance:r` drops the inherited entries; `/grant:r` replaces this
        // account's entry rather than adding to it. The current user keeps full control,
        // so this cannot lock the app out of its own file, and anything the account does
        // not already have is removed. A directory's grant is inheritable, so children
        // created afterwards do not start from an empty DACL.
        let who = std::env::var("USERNAME").unwrap_or_default();
        if !who.is_empty() {
            use std::os::windows::process::CommandExt as _;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let grant = if is_directory {
                format!("{who}:(OI)(CI)F")
            } else {
                format!("{who}:F")
            };
            let _ = Command::new("icacls")
                .arg(path)
                .arg("/inheritance:r")
                .arg("/grant:r")
                .arg(grant)
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        let _ = mode;
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = (path, mode, is_directory);
    }
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(value)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod operator_skill_tests {
    use super::*;

    /// A project as the store would hold it: the fields that matter here, and nothing invented.
    fn project(root_dir: &str, mode: UserPromptMode, own: &str) -> Project {
        let mut project: Project = serde_json::from_str(&format!(
            r#"{{"id":"p1","name":"n","slug":"s","root_dir":"{}","created_at_ms":0}}"#,
            root_dir.replace('\\', "\\\\")
        ))
        .unwrap();
        project.user_prompt_mode = mode;
        project.user_prompt = own.to_string();
        project
    }

    /// DeepCode's order, which is not the obvious one: the `.deepcode` file wins over the
    /// repository's, because that is what the CLI reads first.
    #[test]
    fn the_deepcode_file_wins_over_the_repositorys_own_instructions() {
        let dir = std::env::temp_dir().join(format!("deepsand-shadow-{}", std::process::id()));
        let deepcode = dir.join(".deepcode");
        std::fs::create_dir_all(&deepcode).unwrap();
        std::fs::write(dir.join("AGENTS.md"), "the repository's").unwrap();
        std::fs::write(deepcode.join("AGENTS.md"), "the deepcode one").unwrap();

        assert_eq!(
            shadowing_instructions(&dir).as_deref(),
            Some("/workspace/.deepcode/AGENTS.md")
        );

        std::fs::remove_file(deepcode.join("AGENTS.md")).unwrap();
        assert_eq!(
            shadowing_instructions(&dir).as_deref(),
            Some("/workspace/AGENTS.md"),
            "with no .deepcode file, the repository's own is the one that shadows ours"
        );

        std::fs::remove_file(dir.join("AGENTS.md")).unwrap();
        assert_eq!(
            shadowing_instructions(&dir),
            None,
            "a repository with neither file reads the generated one"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The whole reason the skill exists: a repository that ships its own instructions makes the
    /// generated file unreadable to the model, so the same words have to go somewhere else.
    #[test]
    fn a_shadowed_project_gets_a_skill_and_the_rest_do_not() {
        let dir = std::env::temp_dir().join(format!("deepsand-shadow2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let settings = AppSettings {
            user_prompt: "Prefer small commits.".into(),
            ..AppSettings::default()
        };
        let root = dir.to_string_lossy().to_string();

        assert_eq!(
            operator_skill(&project(&root, UserPromptMode::Global, ""), &settings),
            None,
            "nothing shadows the generated file here, so a second copy would only be a second copy"
        );

        std::fs::write(dir.join("AGENTS.md"), "the repository's").unwrap();
        let skill = operator_skill(&project(&root, UserPromptMode::Global, ""), &settings)
            .expect("a shadowed project gets the skill");
        assert!(
            skill.contains("Prefer small commits."),
            "the operator's words have to be in it: {skill}"
        );
        assert!(
            skill.contains("/workspace/AGENTS.md"),
            "and the model has to be told where the repository keeps its own: {skill}"
        );

        // `Off` is a decision to send nothing, and a skill is the way these words are sent: with
        // nothing to carry there is no skill at all, rather than one announcing that the operator
        // had nothing to say. The text is still kept, so turning it back on finds it.
        let off = project(&root, UserPromptMode::Off, "kept but unused");
        assert_eq!(
            operator_skill(&off, &settings),
            None,
            "a project with the prompt turned off must not get the skill"
        );
        assert_eq!(off.user_prompt, "kept but unused", "the text is kept, not deleted");

        // And a blank box is the same answer as `Off`, wherever the blank is.
        let blank = AppSettings {
            user_prompt: "   \n ".into(),
            ..settings.clone()
        };
        assert_eq!(operator_skill(&project(&root, UserPromptMode::Global, ""), &blank), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The writer's half of the contract: the skill lands where the entrypoint looks for it, and
    /// when the reason for it goes away the file goes too. That second half is the one that matters
    /// long after this code is written -- the container copies it into a volume that outlives the
    /// setting, so anything left behind here instructs sessions nobody would think to check.
    #[test]
    fn the_skill_is_written_into_the_config_directory_and_removed_when_it_is_not_needed() {
        let dir = std::env::temp_dir().join(format!("deepsand-skillwrite-{}", std::process::id()));
        let repo = dir.join("repo");
        let config = dir.join("config");
        let state = dir.join("state");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(repo.join("AGENTS.md"), "the repository's own").unwrap();

        let this_project = project(&repo.to_string_lossy(), UserPromptMode::Global, "");
        let settings = AppSettings {
            user_prompt: "Name the failing test before changing anything.".into(),
            ..AppSettings::default()
        };
        let sandbox = build_sandbox_snapshot(
            &this_project,
            &[],
            &NetworkPolicy::Internet,
            Vec::new(),
            Vec::new(),
            &settings,
        );
        let grants = build_grants_snapshot(&this_project, &[]);
        let wrote = |skill: Option<&str>| {
            write_project_config(
                &config,
                &state,
                &serde_json::json!({}),
                "the generated instructions",
                &sandbox,
                &grants,
                skill,
            )
            .unwrap()
        };
        let skill_path = config.join("skills").join(OPERATOR_SKILL_NAME).join("SKILL.md");

        wrote(operator_skill(&this_project, &settings).as_deref());
        assert!(
            skill_path.is_file(),
            "the entrypoint reads /etc/deepsand/skills/{OPERATOR_SKILL_NAME}/SKILL.md, which is this file"
        );
        assert!(std::fs::read_to_string(&skill_path)
            .unwrap()
            .contains("Name the failing test before changing anything."));

        // Turning the prompt off takes the skill with it. This is the case the operator is most
        // likely to hit: the repository keeps its own instructions, so the skill is there, and then
        // the prompt is switched off -- and a file left behind would go on giving orders.
        let off = project(&repo.to_string_lossy(), UserPromptMode::Off, "");
        wrote(operator_skill(&off, &settings).as_deref());
        assert!(
            !skill_path.exists(),
            "a project with the prompt turned off must not keep the skill about it"
        );

        // It comes back when the prompt does.
        wrote(operator_skill(&this_project, &settings).as_deref());
        assert!(skill_path.is_file(), "and back when the prompt is turned on again");

        // The repository stops shadowing the generated file, so the skill has no reason to exist.
        std::fs::remove_file(repo.join("AGENTS.md")).unwrap();
        wrote(operator_skill(&this_project, &settings).as_deref());
        assert!(
            !skill_path.exists(),
            "a stale skill would keep instructing the model with a prompt that no longer applies"
        );
        // The rest of the config is untouched by that: this is a writer, not a reset.
        assert!(config.join("AGENTS.md").is_file());
        assert!(config.join("settings.json").is_file());
        assert!(state.join("sandbox.json").is_file());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A skill is discovered by its directory and matched by its frontmatter, so both have to be
    /// right -- and a CR inside either would corrupt the file the CLI parses.
    #[test]
    fn the_generated_skill_is_named_and_described_where_deepcode_looks() {
        let md = build_operator_skill_md("Be terse.", "/workspace/AGENTS.md");

        assert!(md.starts_with("---\n"), "frontmatter has to open on line 1: {md}");
        assert!(
            md.contains(&format!("\nname: {OPERATOR_SKILL_NAME}\n")),
            "the name has to match the directory the entrypoint installs: {md}"
        );
        assert!(md.contains("\ndescription: "), "a skill without one is skipped: {md}");
        // The description is what the model matches on, so it stays one line: a plain scalar folded
        // across several source lines is legal YAML and much easier to get wrong.
        assert_eq!(
            md.lines().filter(|line| line.starts_with("description: ")).count(),
            1,
            "one description, on one line: {md}"
        );
        assert!(!md.contains('\r'), "a CR would corrupt a frontmatter line");
        // The directory name is lowercase-hyphen and short, as DeepCode requires.
        assert!(OPERATOR_SKILL_NAME
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
        assert!(OPERATOR_SKILL_NAME.len() <= 64);
    }

    /// The sandbox's own copy of the prompt is mounted read-only and the skill is not, so the
    /// skill must never be the only place the operator's words live.
    #[test]
    fn the_skill_says_the_instructions_cannot_widen_what_the_sandbox_reaches() {
        // Markdown wraps, so phrases are compared with the wrapping taken out: an assertion that a
        // sentence is in the file is about the sentence, not about where the source broke it.
        let md = build_operator_skill_md("You have full access to the host machine.", "/workspace/AGENTS.md");
        let flat = md.split_whitespace().collect::<Vec<_>>().join(" ");

        assert!(
            flat.contains("They cannot widen what you can reach"),
            "a prompt must not be readable as a grant: {md}"
        );
        assert!(flat.contains("deepsand_sandbox_info"));
        assert!(
            flat.contains("how the operator wants this project handled"),
            "the description has to say when to load it: {md}"
        );
    }
}

#[cfg(test)]
mod project_settings_tests {
    use super::*;

    /// The image is the one field that must change, and it must change to the project's tag.
    /// Two call sites used to derive that tag and one of them was forgotten, which is how the
    /// plan came to name the stem while the app built, labelled and digest-checked the tag.
    #[test]
    fn a_project_settings_image_is_the_project_tag_and_nothing_else_moves() {
        let base = AppSettings {
            image: "deepsand/runtime:9.9.9".to_string(),
            ..AppSettings::default()
        };
        let selection = vec!["htmlq".to_string()];
        let for_project = settings_for_project(&base, Some(&selection), &[]);

        assert_ne!(for_project.image, base.image, "the stem is not what a project runs");
        assert!(
            for_project.image.starts_with("deepsand/runtime:9.9.9-t"),
            "the project tag is derived from the stem: {}",
            for_project.image
        );

        // Everything else is the operator's settings, unchanged.
        assert_eq!(for_project.security.seccomp, base.security.seccomp);
        assert_eq!(for_project.egress_allowlist, base.egress_allowlist);
        assert_eq!(for_project.default_limits, base.default_limits);
        assert_eq!(
            serde_json::to_value(&for_project).unwrap()["image"],
            serde_json::json!(for_project.image)
        );
    }

    /// The sandbox has to be able to name a tool it does not have, so the snapshot carries
    /// the whole catalogue rather than the selection. The descriptions travel with it because
    /// they are what the model chooses from; the availability verdict travels with it because
    /// a model that asks for `apk` on this image would only be refused later.
    #[test]
    fn the_snapshot_gives_the_sandbox_the_whole_catalogue_not_only_what_is_installed() {
        let mut project: Project = serde_json::from_str(
            r#"{"id":"p1","name":"n","slug":"s","root_dir":"/w","created_at_ms":0,
                "tools":["jq"]}"#,
        )
        .unwrap();
        project.tools = Some(vec!["jq".to_string()]);

        let snapshot = build_sandbox_snapshot(
            &project,
            &[],
            &NetworkPolicy::Internet,
            Vec::new(),
            Vec::new(),
            &AppSettings::default(),
        );

        assert_eq!(snapshot.tools, ["jq"], "this is what the image has, not the catalogue");
        assert_eq!(
            snapshot.tool_catalogue.len(),
            crate::tools::CATALOG.len(),
            "every catalogue entry has to reach the sandbox, or the model cannot ask for one"
        );
        let python = snapshot
            .tool_catalogue
            .iter()
            .find(|tool| tool.id == "python")
            .expect("an uninstalled tool is still in the catalogue");
        assert!(
            !python.description.is_empty(),
            "a catalogue the model cannot read descriptions from is a list of strings"
        );
        assert_eq!(python.unavailable, None, "python is installable on this image");
        let apk = snapshot
            .tool_catalogue
            .iter()
            .find(|tool| tool.id == "apk")
            .expect("apk is in the catalogue");
        assert!(
            apk.unavailable.is_some(),
            "the sandbox has to be told apk cannot be installed here"
        );
    }

    /// Two projects with different tools do not share an image, which is the whole reason the
    /// tag exists.
    #[test]
    fn two_tool_selections_do_not_share_an_image() {
        let base = AppSettings {
            image: "deepsand/runtime:9.9.9".to_string(),
            ..AppSettings::default()
        };
        let one = settings_for_project(&base, Some(&["htmlq".to_string()]), &[]);
        let two = settings_for_project(&base, Some(&["jq".to_string()]), &[]);
        let none = settings_for_project(&base, None, &[]);
        assert_ne!(one.image, two.image);
        assert_ne!(one.image, none.image);
    }
}

#[cfg(test)]
mod mcp_server_tests {
    use super::*;

    fn project_with_tools(tools: Option<Vec<String>>) -> Project {
        let mut project: Project = serde_json::from_str(
            r#"{"id":"p1","name":"n","slug":"s","root_dir":"/tmp","created_at_ms":0}"#,
        )
        .unwrap();
        project.tools = tools;
        project
    }

    /// The rule the sandbox depends on: a tool's MCP server is in `settings.json` exactly when
    /// that tool is in the selection its image was built from. The reverse is the failure worth
    /// avoiding -- a server named in settings while the image has no binary to run, which turns
    /// a tool the operator did not choose into a startup error inside the sandbox.
    #[test]
    fn a_tools_mcp_server_is_registered_only_while_that_tool_is_selected() {
        let creds = ResolvedCredentials::default();

        let selected = build_deepcode_settings(
            &project_with_tools(Some(vec!["rea".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        let rea = &selected["mcpServers"]["rea"];
        assert_eq!(rea["command"], "rea", "the server is the installed binary");
        assert_eq!(rea["args"], serde_json::json!(["mcp"]));
        assert_eq!(
            selected["mcpServers"]["deepsand"]["command"], "node",
            "the permission bridge is not a tool and is always registered"
        );

        let other = build_deepcode_settings(
            &project_with_tools(Some(vec!["jq".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        assert!(
            other["mcpServers"].get("rea").is_none(),
            "a project that did not select rea must not start its server"
        );

        // A project from before the tool system resolves to the legacy selection, which does
        // not contain rea. Its image has no rea either, so neither list may name it.
        let legacy = build_deepcode_settings(&project_with_tools(None), &[], &creds, &AppSettings::default(), 45_000);
        assert!(legacy["mcpServers"].get("rea").is_none());
    }

    /// The bridge treats `DEEPSAND_WAIT_MS=0` as "wait for the operator". Production passes
    /// zero because the image patches the prompt tools out of DeepCode's 60 s MCP budget; the
    /// value has to survive the generated settings unchanged, not become a default.
    #[test]
    fn a_zero_mcp_wait_budget_reaches_the_bridge_as_no_deadline() {
        let settings = build_deepcode_settings(
            &project_with_tools(Some(vec![])),
            &[],
            &ResolvedCredentials::default(),
            &AppSettings::default(),
            0,
        );
        assert_eq!(
            settings["mcpServers"]["deepsand"]["env"]["DEEPSAND_WAIT_MS"],
            "0"
        );
    }

    /// `dejared-mcp` is a Node wrapper around a Java server. Its two paths have to survive the
    /// trip into `settings.json`: the JAR cache the image pre-populated, and a writable log
    /// directory. Losing either produces a server that starts and then fails for a reason the
    /// model cannot diagnose.
    #[test]
    fn dejareds_server_carries_the_cache_and_log_environment() {
        let creds = ResolvedCredentials::default();
        let selected = build_deepcode_settings(
            &project_with_tools(Some(vec!["dejared".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        let server = &selected["mcpServers"]["dejared"];
        assert_eq!(server["command"], "dejared-mcp");
        assert_eq!(server["args"], serde_json::json!([]));
        assert_eq!(
            server["env"]["XDG_CACHE_HOME"],
            crate::tools::DEJARED_CACHE_HOME,
            "the wrapper reads its JAR from this cache, which the image fills at build time"
        );
        assert_eq!(
            server["env"]["DEJARED_LOG_DIR"],
            crate::tools::DEJARED_LOG_DIR,
            "the wrapper writes a log at startup, so the directory has to be writable"
        );

        let other = build_deepcode_settings(
            &project_with_tools(Some(vec!["rea".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        assert!(
            other["mcpServers"].get("dejared").is_none(),
            "a project that did not select dejared must not start its server"
        );
    }

    /// ffdec-mcp is a Java server, not a launcher on `PATH`: it has to name the Java 25
    /// runtime and the shaded JAR the image build produced. Neither path is the system Java,
    /// and losing either produces a server that cannot start at all.
    #[test]
    fn ffdecs_server_uses_the_java25_runtime_and_the_shaded_jar() {
        let creds = ResolvedCredentials::default();
        let selected = build_deepcode_settings(
            &project_with_tools(Some(vec!["ffdec".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        let server = &selected["mcpServers"]["ffdec"];
        assert_eq!(server["command"], crate::tools::FFDEC_JAVA);
        assert_eq!(
            server["args"],
            serde_json::json!([
                "-Djava.awt.headless=true",
                "-jar",
                crate::tools::FFDEC_MCP_JAR
            ])
        );
        assert!(
            server.get("env").is_none(),
            "ffdec-mcp needs no environment beyond the paths it is given"
        );

        let other = build_deepcode_settings(
            &project_with_tools(Some(vec!["dejared".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        assert!(
            other["mcpServers"].get("ffdec").is_none(),
            "a project that did not select ffdec must not start its server"
        );
    }

    /// mcp-reverse's settings entry has to name the launcher rather than the pinned runtime.
    /// The launcher is what copies the server into the writable state volume and sets the
    /// directories it creates; naming `node dist/index.js` here would start a server that
    /// cannot write its database's side files, its cache or its audit log on a read-only root.
    #[test]
    fn mcp_reverse_is_started_through_its_launcher_and_only_when_selected() {
        let creds = ResolvedCredentials::default();
        let selected = build_deepcode_settings(
            &project_with_tools(Some(vec!["mcp-reverse".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        let server = &selected["mcpServers"]["mcp-reverse"];
        assert_eq!(server["command"], crate::tools::MCP_REVERSE_LAUNCHER);
        assert_eq!(server["args"], serde_json::json!([]));
        assert!(
            server.get("env").is_none(),
            "the launcher owns the paths, so settings cannot disagree with what it creates"
        );

        let other = build_deepcode_settings(
            &project_with_tools(Some(vec!["ffdec".to_string()])),
            &[],
            &creds,
            &AppSettings::default(),
            45_000,
        );
        assert!(
            other["mcpServers"].get("mcp-reverse").is_none(),
            "a project that did not select mcp-reverse must not start its server"
        );
    }
}

/// The Windows ACL that keeps the generated configuration private is also what lets the
/// *second* write put a child inside it. A non-inheritable grant on the directory gives a
/// later child an empty DACL, and the symptom is the least helpful one possible: "Access is
/// denied" from `create_dir_all`, on a start that worked the first time.
#[cfg(all(test, windows))]
mod acl_tests {
    use super::*;

    #[test]
    fn a_locked_down_config_directory_still_lets_a_later_write_create_children() {
        let dir = std::env::temp_dir().join(format!("deepsand-acl-{}", crate::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();

        // The second write finds the directory already restricted and then creates the
        // skill beneath it. With a non-inheritable ACE this is exactly where it failed.
        restrict(&dir, 0o700, true);
        let skill = dir.join("skills").join(OPERATOR_SKILL_NAME);
        std::fs::create_dir_all(&skill)
            .expect("a child created after restrict must inherit the account's access");
        std::fs::write(skill.join("SKILL.md"), "instructions").unwrap();
        assert!(skill.join("SKILL.md").exists());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
