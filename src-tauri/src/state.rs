//! Shared application state for the Tauri command surface.
//!
//! The desktop app is a thin shell: every rule about what a sandbox may contain
//! lives in `deepsand-core`, and the commands in `commands.rs` only wire that
//! core to the webview. Nothing here decides policy.

use deepsand_core::broker::{Broker, RejectedRequest};
use deepsand_core::docker::Docker;
use deepsand_core::model::*;
use deepsand_core::proxy::EgressProxy;
use deepsand_core::session::Session;
use deepsand_core::store::Store;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How much operator input may wait behind one replay prompt. Keystrokes and a paste are small;
/// this is a hold for the moment a replay is submitted, not a transcript buffer.
const REPLAY_INPUT_LIMIT: usize = 64 * 1024;

/* ------------------------------------------------------------------------- */
/* Event names, shared verbatim with the frontend                             */
/* ------------------------------------------------------------------------- */

pub mod events {
    /// Raw terminal bytes: `{ projectId, data }`
    pub const TERMINAL_OUTPUT: &str = "terminal://output";
    /// The container stopped: `{ projectId, code }`
    pub const TERMINAL_EXIT: &str = "terminal://exit";
    /// Raw bytes from the operator's plain shell: `{ projectId, data }`
    pub const FREE_TERMINAL_OUTPUT: &str = "terminal://free-output";
    /// The operator's plain shell stopped: `{ projectId, code }`
    pub const FREE_TERMINAL_EXIT: &str = "terminal://free-exit";
    /// `{ projectId, status }`
    pub const SESSION_STATUS: &str = "session://status";
    /// A new permission request: `PermissionRequestView`
    pub const BROKER_REQUEST: &str = "broker://request";
    /// A request was answered: `{ requestId, decision }`
    pub const BROKER_RESOLVED: &str = "broker://resolved";
    /// A request file was discarded: `RejectedRequestView`
    pub const BROKER_REJECTED: &str = "broker://rejected";
    /// The agent wants to show something: `PresentationView`
    pub const PRESENTATION_REQUEST: &str = "presentation://request";
    /// A presentation was answered, closed or blocked: `{ requestId, status, projectId }`
    pub const PRESENTATION_RESOLVED: &str = "presentation://resolved";
    /// Image build output: `{ line }`
    pub const BUILD_LOG: &str = "build://log";
    /// Image build finished: `{ ok, detail }`
    pub const BUILD_DONE: &str = "build://done";
    /// How far along a runtime image build is.
    ///
    /// Separate from the log: the log is for reading, this is for a bar. Only emitted
    /// when the build reports a step, so a subscriber can tell "no news" from
    /// "finished".
    pub const BUILD_PROGRESS: &str = "build://progress";
    /// Emitted while a launch waits for an image build, with the image, and cleared with a
    /// null.
    ///
    /// Deliberately not `BUILD_LOG`: that one opens the progress bar and only `BUILD_DONE`
    /// closes it, so a notice sent that way left the bar open with nothing left to close it.
    /// This one is paired -- set when the wait begins, cleared when it ends, whatever the
    /// outcome -- so the window can treat it as a state rather than as a message.
    pub const BUILD_WAIT: &str = "build://wait";
    /// Tools finished building and were copied into a sandbox that had started without them.
    pub const TOOLS_ARRIVED: &str = "build://tools-arrived";
    /// Any persisted change: the frontend re-reads what it needs.
    pub const STATE_CHANGED: &str = "state://changed";
    /// The agent tree snapshot or a transcript feed changed: `{ projectId }`
    pub const AGENTS_CHANGED: &str = "agents://changed";
    /// The pending task suggestions changed: `{ projectId }`
    pub const TASK_SUGGESTIONS_CHANGED: &str = "suggestions://changed";
    /// The egress proxy refused a host: `BlockedEgressView`
    pub const EGRESS_BLOCKED: &str = "egress://blocked";
}

/* ------------------------------------------------------------------------- */
/* Payloads                                                                   */
/* ------------------------------------------------------------------------- */

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub root_dir: String,
    pub created_at_ms: i64,
    pub network: NetworkPolicy,
    pub limits: ResourceLimits,
    pub credentials: Credentials,
    pub deepcode_mode: DeepCodeMode,
    pub allowed_roots: Vec<String>,
    pub notes: String,
    /// Whether this project starts itself when Deepsand starts.
    pub resume_on_launch: bool,
    /// This project's override for automatic `/continue` when it starts from a conversation.
    pub auto_continue_on_start: AutoContinueMode,
    /// Where this project's standing instructions come from. The window shows it as a three-way
    /// control; what the model is actually told is decided once, in the core, by
    /// `settings::resolve_user_prompt`.
    pub user_prompt_mode: UserPromptMode,
    /// This project's own instructions, shown when the mode is `Custom`. Sent to nobody while the
    /// mode is something else, but kept so switching back finds it where it was left.
    pub user_prompt: String,
    /// Whether the sandbox may ask for permissions at all. Surfaced so the Permissions
    /// tab can show and change it, and so a request dialog can offer to turn it off.
    pub requests_enabled: bool,
    /// Whether the agent may show a static HTML preview. Off by default and settable in the
    /// Tools tab, where the agent's other capabilities live.
    pub present_html: bool,
    /// Whether the agent may show one image from the sandbox. Off by default, separately
    /// settable from HTML previews.
    pub show_image: bool,
    /// The project's own answer for HTML previews, before global defaults.
    pub present_html_mode: ToolMode,
    /// The project's own answer for image display, before global defaults.
    pub show_image_mode: ToolMode,
    /// Host paths the operator refused permanently, and everything beneath them. Shown in
    /// Permissions so a block is something they can see and undo, rather than a rule they
    /// have to remember making.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_paths: Vec<String>,
    /// Hosts the operator refused permanently, and all of their subdomains.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_hosts: Vec<String>,
    /// Derived, for the sidebar and header.
    pub container_name: String,
    pub running: bool,
    /// Whether a start is in flight, whether a button or the automatic restart asked for it.
    /// Read from `AppState::is_starting`, so the buttons cannot look idle while `begin_start`
    /// holds the project.
    pub starting: bool,
    /// Whether this process has this project's sandbox frozen, which it does while a permission
    /// dialog is open or while the agent has been idle. From memory rather than from Docker:
    /// this is on the path of every project list, and an inspect per project there would cost
    /// more than the whole rest of the list.
    pub paused: bool,
    /// Why it is paused, when the reason is idleness. A permission dialog also sets `paused`;
    /// this flag is what lets the window say "idle" and "type to resume" instead of "held".
    pub idle_paused: bool,
    pub workspace_exists: bool,
    pub grant_count: usize,
    pub pending_requests: usize,
}

impl ProjectView {
    pub fn new(
        project: &Project,
        running: bool,
        starting: bool,
        paused: bool,
        idle_paused: bool,
        grant_count: usize,
        pending_requests: usize,
    ) -> Self {
        Self {
            id: project.id.clone(),
            name: project.name.clone(),
            slug: project.slug.clone(),
            root_dir: project.root_dir.clone(),
            created_at_ms: project.created_at_ms,
            network: project.network.clone(),
            limits: project.limits.clone(),
            credentials: project.credentials.clone(),
            deepcode_mode: project.deepcode_mode,
            allowed_roots: project.allowed_roots.clone(),
            resume_on_launch: project.resume_on_launch,
            auto_continue_on_start: project.auto_continue_on_start,
            user_prompt_mode: project.user_prompt_mode,
            user_prompt: project.user_prompt.clone(),
            notes: project.notes.clone(),
            requests_enabled: project.requests_enabled,
            present_html: project.present_html,
            show_image: project.show_image,
            present_html_mode: project.tool_mode(PRESENT_HTML_TOOL),
            show_image_mode: project.tool_mode(SHOW_IMAGE_TOOL),
            // The operator's permanent refusals, so the Permissions tab can show what is
            // blocked and offer the only way back. Skipped when empty in the JSON.
            blocked_paths: project.blocked_paths.clone(),
            blocked_hosts: project.blocked_hosts.clone(),
            container_name: project.container_name(),
            running,
            starting,
            paused,
            idle_paused,
            workspace_exists: std::path::Path::new(&project.root_dir).is_dir(),
            grant_count,
            pending_requests,
        }
    }
}

/// How much disk the selected project's folder occupies.
///
/// Separate from [`ProjectView`] on purpose: measuring a large folder walks it, and the project
/// list is read on every refresh. This is asked for once per selection, off the UI thread.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDiskUsage {
    pub project_id: String,
    /// Total bytes of the regular files under the project folder.
    pub bytes: u64,
    /// False when some entry could not be read; `bytes` is then a lower bound.
    pub complete: bool,
}

/// The project instruction file DeepCode will load, and its size estimate.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInstructionView {
    pub path: String,
    pub bytes: u64,
    pub estimated_tokens: u64,
    pub over_budget: bool,
    pub warning_threshold_bytes: u64,
}

/// The limits a project will actually run with, beside what it requested and what the VM has.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectLimitsView {
    pub requested_memory_mb: u64,
    pub requested_tmpfs_mb: u64,
    pub requested_cpus: f32,
    pub effective_memory_mb: u64,
    pub effective_tmpfs_mb: u64,
    pub effective_cpus: f32,
    pub engine_memory_mb: Option<u64>,
    pub engine_cpus: Option<u32>,
    pub reduced: bool,
    pub warning: Option<String>,
}

/// Project settings/Activity diagnostics: instruction size and fitted resource limits.
///
/// Asked for when the operator opens project settings or the Activity tab, never on the first
/// paint: measuring the instruction file and reading the cached Docker resources is cheap, but
/// it is still not something the project list should do on every refresh.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDiagnosticsView {
    pub project_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<ProjectInstructionView>,
    pub limits: ProjectLimitsView,
}

/// One file/folder attached to a task, in the host UI's camelCase shape.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskAttachmentView {
    pub name: String,
    /// Operator host path, for editing the attachment list. Never sent to the sandbox.
    pub path: String,
    pub is_dir: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_path: Option<String>,
}

impl TaskAttachmentView {
    pub fn from_attachment(attachment: &deepsand_core::tasks::TaskAttachment) -> Self {
        Self {
            name: attachment.name.clone(),
            path: attachment.path.clone(),
            is_dir: attachment.is_dir,
            sandbox_path: attachment.sandbox_path.clone().filter(|path| !path.trim().is_empty()),
        }
    }
}

/// A probe result shown before an attachment is accepted into a task draft.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskAttachmentProbeView {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    /// True when the path is outside the workspace and every active grant.
    pub outside: bool,
    /// True when a file is large enough to warn about before dispatch copies it.
    pub large: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// One agent-suggested task set for the non-blocking popup.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedTaskView {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSuggestionView {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    pub tasks: Vec<SuggestedTaskView>,
    pub created_at_ms: i64,
}

impl TaskSuggestionView {
    pub fn from_suggestion(suggestion: &deepsand_core::tasks::TaskSuggestion) -> Self {
        Self {
            id: suggestion.id.clone(),
            title: if suggestion.title.trim().is_empty() {
                "Suggested tasks".to_string()
            } else {
                suggestion.title.clone()
            },
            purpose: (!suggestion.purpose.trim().is_empty()).then(|| suggestion.purpose.clone()),
            tasks: suggestion
                .tasks
                .iter()
                .map(|task| SuggestedTaskView {
                    text: task.text.clone(),
                    note: (!task.note.trim().is_empty()).then(|| task.note.clone()),
                })
                .collect(),
            created_at_ms: suggestion.created_at_ms,
        }
    }
}

/// One task in a project's operator-written queue, as the Tasks tab renders it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub id: String,
    pub text: String,
    pub auto_submit: bool,
    /// `None` inherits the app-wide task completion policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_policy: Option<deepsand_core::tasks::TaskCompletionPolicy>,
    pub status: deepsand_core::tasks::TaskStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    pub skipped: bool,
    pub attachments: Vec<TaskAttachmentView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at_ms: Option<i64>,
    pub created_at_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_at_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at_ms: Option<i64>,
}

impl TaskView {
    pub fn from_task(task: &deepsand_core::tasks::TaskItem) -> Self {
        let optional = |value: &str| {
            let trimmed = value.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        };
        Self {
            id: task.id.clone(),
            text: task.text.clone(),
            auto_submit: task.auto_submit,
            completion_policy: task.completion_policy,
            status: task.status,
            question: optional(&task.question),
            answer: optional(&task.answer),
            claimed_by: optional(&task.claimed_by),
            result: optional(&task.result),
            skipped: task.skipped,
            attachments: task
                .attachments
                .iter()
                .map(TaskAttachmentView::from_attachment)
                .collect(),
            updated_at_ms: task.updated_at_ms,
            created_at_ms: task.created_at_ms,
            submitted_at_ms: task.submitted_at_ms,
            completed_at_ms: task.completed_at_ms,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanPreview {
    pub text: String,
    pub warnings: Vec<String>,
    pub mount_count: usize,
    pub network_mode: String,
    pub image: String,
    pub container_name: String,
    pub credential_provenance: String,
    pub api_key_present: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathCheck {
    pub allowed: bool,
    pub resolved: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStatus {
    pub project_id: String,
    pub running: bool,
    /// Whether a start is in flight. Separate from `running` because a start that is still
    /// gathering the image, volume or credentials is not a session yet.
    pub starting: bool,
    pub command_line: Option<String>,
    pub container_name: String,
    pub network_mode: String,
    pub warnings: Vec<String>,
}

/// The state of the operator's plain shell in a project's existing container.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeShellStatus {
    pub project_id: String,
    pub running: bool,
    pub container_name: String,
}

/// One catalogue entry a tool request names, as the operator's dialog shows it.
///
/// The id is the sandbox's claim; the label and description are the host's own catalogue,
/// looked up rather than accepted from the request. An id that is not in the catalogue is
/// still shown (so the operator can see what was asked for), with an empty description.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestedToolView {
    pub id: String,
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestView {
    pub id: String,
    /// This request was left unanswered when its session stopped and has been re-announced.
    /// Answering it queues a prompt for the resumed conversation.
    pub deferred: bool,
    pub project_id: String,
    pub project_name: String,
    pub kind: String,
    /// "DeepCode is trying to access C:\\Users\\me\\brand"
    pub title: String,
    pub description: String,
    pub purpose: Option<String>,
    pub requested_access: String,
    pub requested_kind: String,
    /// True when the sandbox named a path, so the dialog can prefill it.
    pub has_claimed_path: bool,
    pub claimed_path: Option<String>,
    /// Populated when a path was named and it is refused by policy, so the
    /// dialog can explain *why* before the operator even tries.
    pub claimed_path_rejection: Option<String>,
    /// For a tool request: what each requested id is, from the host's catalogue.
    ///
    /// A tool request used to show only the ids, which asks the operator to approve a
    /// name they may not recognise. The description is data from the catalogue, not
    /// text the sandbox wrote, so it is safe to show as the reason to decide.
    pub tool_details: Vec<RequestedToolView>,
    /// The secret a request named, so the dialog can prefill the fields the operator
    /// confirms or replaces. Both are claims by the sandbox.
    pub secret_name: Option<String>,
    pub secret_value: Option<String>,
    pub received_at: String,
    /// When Deepsand first surfaced this dialog, so the UI can age it.
    pub surfaced_at_ms: i64,
    /// A reminder that everything above was written by the sandbox.
    ///
    /// The request spool is mounted writable, so this text is a claim by something that
    /// may be compromised. The host validates its shape and re-checks every path before
    /// anything is granted, but none of that can make the content true, and a dialog that
    /// does not say so invites the operator to read it as a finding.
    pub provenance: String,
}

/// One image in a carousel. `data_url` is re-validated on the host, never a filesystem path.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationImageView {
    pub data_url: String,
    pub alt: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub caption: String,
}

/// The host-owned task decision attached to an image presentation.
///
/// Only the task id and a host-derived title cross to the window; the button labels,
/// colours and outcome are rendered and applied by Deepsand, never supplied by the agent.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationTaskReviewView {
    pub task_id: String,
    pub task_title: String,
}

/// One thing the agent wants the operator to see.
///
/// `document` is a complete HTML document built by `deepsand_core::presentation`, not a
/// fragment: it carries its own CSP, and the window puts it in an iframe with an empty
/// `sandbox` attribute. An image presentation carries one or more `PresentationImageView`s;
/// a single image is a one-slide carousel. The two kinds are mutually exclusive.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationView {
    pub id: String,
    /// Left unanswered when its session stopped and re-announced from the request spool.
    pub deferred: bool,
    pub project_id: String,
    pub project_name: String,
    /// `html` or `image`.
    pub kind: String,
    pub title: String,
    /// The agent's one-sentence explanation, shown above the preview.
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<PresentationImageView>,
    pub actions: Vec<deepsand_core::model::PresentationAction>,
    /// Present when the agent asked for host task-completion controls under the image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_review: Option<PresentationTaskReviewView>,
    pub received_at_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectedRequestView {
    pub project_id: String,
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockedEgressView {
    pub host: String,
    pub port: u16,
    pub at_ms: i64,
    pub reason: String,
}

/// Docker Desktop's host file-sharing list, as Settings shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerShareReportView {
    pub configured: usize,
    pub existing: usize,
    pub missing: usize,
}

/// What a prune removed, and where its backup is.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerSharePruneView {
    pub removed: usize,
    pub kept: usize,
    pub backup: String,
}

/// One of Deepsand's containers, as the Activity panel shows it.
///
/// Only containers Deepsand created appear here, and `abandoned_reason` is a code rather than a
/// sentence: the host has no idea which language the operator reads, and the window already
/// translates everything else it shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerView {
    pub name: String,
    pub image: String,
    /// Docker's lowercase state: running, paused, created, exited, dead.
    pub state: String,
    /// Docker's own line, e.g. "Up 12 minutes".
    pub status: String,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub created_at_ms: Option<i64>,
    /// Whether a live session owns the container: this process's, or another Deepsand
    /// process's that is still running (`deepsandctl`, or a second instance).
    ///
    /// A separate answer from `abandoned_reason`, because they are different questions. A
    /// container can be running and abandoned -- the app that owned it was killed -- and one
    /// can be stopped while still owned, in the moment between a Stop and the teardown. The
    /// window shows both so "not running" is never read as "will be deleted".
    pub in_use: bool,
    /// `project-missing`, `no-session` or `previous-run`; `None` when the container is in use
    /// or its owner cannot be judged.
    pub abandoned_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    /// Whether this binary was built for development rather than release.
    ///
    /// From the backend rather than the frontend, because the two can disagree and the backend is
    /// the one that knows: a release build runs against the same window, and a debug build
    /// (`app:build:debug`) is a local build even though it is served as built assets rather than by
    /// the dev server. The window shows it beside the version, so a bug reported from a screenshot
    /// says which kind of build produced it.
    pub dev: bool,
    pub data_dir: String,
    /// `None` until the window has asked (`docker_status`). Probing here would put three
    /// Docker CLI calls in front of the first paint, and nothing the first paint draws needs
    /// an answer to them.
    pub docker: Option<DockerStatus>,
    pub host_config: std::collections::BTreeMap<String, String>,
    pub settings: AppSettings,
}

/// One stored secret, as the table renders it.
///
/// The value is deliberately absent. The table is drawn from this, and a value that
/// never reaches the UI cannot be leaked by the UI -- there is no "reveal" that could
/// be left switched on or captured in a screenshot.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretView {
    /// False when the operator has switched this secret off: still stored, not in the
    /// sandbox environment.
    pub enabled: bool,
    pub name: String,
    /// A fixed placeholder, so the table shows that something is stored without
    /// showing how long it is or what it starts with.
    pub masked: String,
    /// The length, which is the one thing worth knowing for spotting a truncated paste.
    pub length: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretListView {
    pub project_id: String,
    pub secrets: Vec<SecretView>,
    /// False when the store could not be opened at all, with the reason.
    pub available: bool,
    pub unavailable_reason: Option<String>,
    /// True when a sandbox is running, so a change needs a restart to be seen.
    pub restart_needed: bool,
    /// Reserved names the operator cannot use, so the form can say so up front.
    pub reserved: Vec<String>,
}

/// One entry in the tool catalogue, as the Tools tab renders it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolView {
    pub id: String,
    pub label: String,
    pub description: String,
    /// "Utilities", "Languages", "Package managers", "Capabilities", "Reverse Engineering",
    /// "Cyber Security".
    pub category: String,
    /// The project's own home page, for the link beside the tool. `None` would hide the link;
    /// a test asserts every catalogue entry has one, so it should not happen.
    pub homepage: Option<String>,
    pub provider: String,
    /// Whether this project has the tool selected. Nothing is selected for a new project:
    /// the list is empty until the operator chooses.
    pub enabled: bool,
    /// The project's own answer before the global and app defaults are applied.
    pub mode: ToolMode,
    /// What the project would get if its mode were `Default`.
    pub default_enabled: bool,
    /// False when the tool cannot be installed into this image at all.
    pub available: bool,
    /// Why not, so a disabled row explains itself instead of being mysterious.
    pub unavailable_reason: Option<String>,
    /// Hosts the tool opens in the network filter while it is enabled.
    pub hosts: Vec<String>,
    /// What switching this on costs, when that is worth knowing before it is switched on: the
    /// browser adds most of a gigabyte to the image and a couple of minutes to the build, and a
    /// switch sitting next to a one-line description does not say so.
    pub cost_note: Option<String>,
    /// The base image the tool needs, so a disabled row can say what it needs rather
    /// than just being greyed out.
    pub requires: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffortOption {
    pub value: String,
    pub label: String,
    /// What the state means, for the tooltip. "Default" in particular needs a
    /// sentence: on its own it does not say what it defers to.
    pub description: String,
}

/// The Tools tab: the catalogue, the selection, and what it adds up to.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCatalogView {
    pub project_id: String,
    pub tools: Vec<ToolView>,
    /// Hosts the enabled tools contribute to the sandbox's allowlist.
    pub effective_hosts: Vec<String>,
    /// The image tag this selection builds to.
    pub image: String,
    /// The image tag the project is currently running, when it is running.
    pub running_image: Option<String>,
}

/// The thinking-intensity switch's state and its three options.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffortView {
    pub project_id: String,
    pub value: String,
    pub options: Vec<EffortOption>,
    /// False when the project is inheriting an explicit override from its own
    /// credentials, in which case this switch would not be what decides.
    pub controlling: bool,
    /// True when a sandbox is running and did **not** receive the change, so a
    /// restart is needed. Normally false: the setting is pushed into the running
    /// sandbox, because the CLI reads its settings file per run.
    pub restart_needed: bool,
    /// True when this project defers to the operator's own `settings.json`, so the
    /// switch is not what decides.
    pub deferring: bool,
    /// Whether a running sandbox received the change, as well as it being saved.
    pub applied_live: bool,
}

/// What came of attaching files or folders the operator pasted or dropped.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentView {
    /// Paths to type into the terminal, in the order they arrived. Inside the sandbox: what the
    /// agent and the CLI can actually read.
    pub paths: Vec<String>,
    /// What could not be attached, each with its reason, to be shown rather than thrown:
    /// attaching three files and losing all three because the fourth was a directory is worse
    /// than attaching three and saying why not the fourth.
    pub problems: Vec<String>,
    /// Host paths that are outside every permitted directory, when the operator has asked to
    /// be warned. Nothing has been copied for these: the window shows what is at stake and
    /// calls again with confirmation, so saying no costs nothing.
    pub outside: Vec<String>,
    /// Host directories outside every permitted directory. A folder is not copied or granted
    /// automatically: the window asks whether to add read/read-write access or copy it in.
    /// Nothing has been done to these paths when they are returned.
    pub folders: Vec<String>,
    /// Dropped files large enough that the operator should confirm before the host streams
    /// them in. Nothing has been copied for these when they are returned; the window shows
    /// how large they are and calls again with confirmation.
    pub large: Vec<AttachmentLargeFile>,
}

/// One dropped file waiting on the operator's confirmation because of its size.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentLargeFile {
    /// Host path, so the window can show which file this is and return it for confirmation.
    pub path: String,
    pub size_bytes: u64,
}

/// A project's model setting, as the header's dropdown needs it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelView {
    pub project_id: String,
    /// The project's own model, or `None` when it defers to configuration.
    pub value: Option<String>,
    /// True when nothing is overriding the configured model.
    pub deferring: bool,
    /// What configuration resolves to right now, shown beside "Defer to Config" so the
    /// operator can see what deferring to it means today.
    pub configured: String,
    /// What the configured API offers. Empty until it has been asked, or when it cannot be
    /// reached -- in which case `problem` says why, because a dropdown that is simply missing
    /// its list looks like a bug in the app rather than a problem with the API.
    pub options: Vec<deepsand_core::models::ModelChoice>,
    pub problem: Option<String>,
    pub applied_live: bool,
    pub restart_needed: bool,
}

/// DeepSeek's time-of-day pricing for one project, as the header badge needs it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekPricingView {
    pub project_id: String,
    /// True only when the resolved model API is DeepSeek's own API host.
    ///
    /// Spelled explicitly because serde's `camelCase` would lowercase the capital S in
    /// `isDeepseek`, while both the TypeScript type and the badge read `isDeepSeek`.
    #[serde(rename = "isDeepSeek")]
    pub is_deepseek: bool,
    /// Recurring peak windows in minutes after UTC midnight, Monday through Friday.
    /// Empty when the project is not using DeepSeek's API.
    pub peak_windows_utc: Vec<deepsand_core::deepseek_pricing::DeepSeekPeakWindow>,
}

/// One configured remote server, as the UI needs to see it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteServerView {
    pub id: String,
    pub label: String,
    /// "app" or "project".
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub bind: String,
    pub port: u16,
    pub tls: String,
    pub capabilities: deepsand_core::remote::RemoteCapabilities,
    /// Shown so the operator can copy it. This is the one place a full token is
    /// rendered, and it is a local-only command that a remote client cannot reach.
    pub token: String,
    pub redacted_token: String,
    pub display_url: String,
    pub loopback_only: bool,
    pub running: bool,
    /// The address actually bound, which differs from the configured port when the
    /// port was requested as 0.
    pub bound_addr: Option<String>,
}

/// The whole remote access section of the settings screen.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAccessView {
    /// The feature toggle. While false the UI hides this section entirely.
    pub enabled: bool,
    pub persist_across_restarts: bool,
    pub lockout_after_failures: u32,
    pub servers: Vec<RemoteServerView>,
    /// Where the built frontend was found, so a missing UI is diagnosable.
    pub ui_dir: Option<String>,
}

/// A project's network allowlist, with the inherited global entries shown
/// alongside it so the operator can see the full picture without being able to
/// edit the global list from a project screen.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowlistView {
    pub project_id: String,
    /// The project's network mode, so a UI can say whether any of this applies.
    pub mode: String,
    pub allowlisted: bool,
    /// Entries belonging to this project. These are the ones the operator edits.
    pub project: Vec<String>,
    /// Operator-wide entries, inherited by every project. Read-only in this view.
    pub global: Vec<String>,
    /// What is actually enforced: the union, deduplicated.
    pub effective: Vec<String>,
    /// Entries that will not parse, and so are doing nothing.
    pub problems: Vec<String>,
    /// Entries that parse but widen access a great deal.
    pub risky: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantView {
    pub id: String,
    pub project_id: String,
    pub host_path: String,
    pub container_path: String,
    pub slug: String,
    pub access: Access,
    pub label: String,
    pub purpose: String,
    pub source: String,
    pub created_at_ms: i64,
    pub exists: bool,
}

impl From<&Grant> for GrantView {
    fn from(grant: &Grant) -> Self {
        Self {
            id: grant.id.clone(),
            project_id: grant.project_id.clone(),
            host_path: grant.host_path.clone(),
            container_path: grant.container_path.clone(),
            slug: grant.slug.clone(),
            access: grant.access,
            label: grant.label.clone(),
            purpose: grant.purpose.clone(),
            source: match grant.source {
                GrantSource::User => "you added it".to_string(),
                GrantSource::Request => "DeepCode asked".to_string(),
                GrantSource::AllowedRoot => "pre-declared root".to_string(),
            },
            created_at_ms: grant.created_at_ms,
            exists: std::path::Path::new(&grant.host_path).is_dir(),
        }
    }
}

/// What the operator chose in the dialog.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionPayload {
    pub request_id: String,
    /// `allow`, `deny`, or `defer`.
    ///
    /// `deny` is final and the sandbox is told not to ask again; `defer` is "not now",
    /// which the sandbox may ask about once more later. Anything unrecognised is treated
    /// as `deny`.
    pub decision: String,
    #[serde(default)]
    pub message: String,
    /// The path the operator selected. Required for a locate request, and
    /// overrides whatever the sandbox claimed for a directory request.
    #[serde(default)]
    pub host_path: Option<String>,
    /// What the operator settled on for a secret request. Either may be empty: the
    /// sandbox's own suggestion is used when the operator changed nothing, and a name
    /// with no value is refused with an explanation rather than stored empty.
    #[serde(default)]
    pub secret_name: Option<String>,
    #[serde(default)]
    pub secret_value: Option<String>,
    /// Patterns the operator approved, which may be narrower than what was asked
    /// for. Absent means "as requested".
    #[serde(default)]
    pub patterns: Option<Vec<String>>,
    /// Tool ids the operator approved, which may be fewer than what was asked for.
    #[serde(default)]
    pub tools: Option<Vec<String>>,
    /// Debian packages the operator approved, which may be fewer than what was asked for.
    #[serde(default)]
    pub packages: Option<Vec<String>>,
    #[serde(default)]
    pub access: Option<String>,
    /// Restart the sandbox immediately so the new mount takes effect.
    #[serde(default)]
    pub restart: Option<bool>,
}

/// What the presentation panel sends back.
///
/// `values` is keyed by text-action id. A button click sends its id and the current values;
/// closing sends `closed`; blocking sends `blocked` and also turns that capability off for
/// the project. The host validates every id against the stored request, not against what the
/// window says the request contained.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationAnswerPayload {
    pub request_id: String,
    pub status: String,
    #[serde(default)]
    pub action_id: Option<String>,
    #[serde(default)]
    pub values: std::collections::BTreeMap<String, String>,
    /// Zero-based image index from a carousel, when the operator submitted from one.
    #[serde(default)]
    pub image_index: Option<usize>,
    /// The operator's host task-review choice (`complete` or `not_complete`). The window
    /// sends this only from Deepsand's own review buttons, never from an agent action.
    #[serde(default)]
    pub task_review: Option<String>,
}

/* ------------------------------------------------------------------------- */
/* Live session bookkeeping                                                   */
/* ------------------------------------------------------------------------- */

pub struct LiveSession {
    pub session: Session,
    pub container_name: String,
    pub network_mode: String,
    pub warnings: Vec<String>,
    pub command_line: String,
    /// The same handle the waiter thread holds. It is what lets an exit be matched to *this*
    /// session rather than to whichever session the project has by the time the waiter runs.
    pub life: Arc<SessionLife>,
    /// When this PTY was created. An exit soon after it is a crash, not a session that did
    /// some work and then finished, and the restart budget treats the two differently.
    pub started_at: std::time::Instant,
}

/// The part of a session that outlives its PTY.
///
/// Two facts, both written by one side and read by the other:
///
/// * `expected` is set by `stop_session_internal` *before* the PTY is killed, so a deliberate
///   stop is never mistaken for a crash and restarted.
/// * `exited` is set by the waiter thread, so a process that was already gone before its
///   session could be registered is not announced as running.
#[derive(Default)]
pub struct SessionLife {
    pub exited: AtomicBool,
    pub expected: AtomicBool,
}

/// A plain shell running in a project's existing sandbox, separate from the agent PTY.
///
/// It is not a `LiveSession`: the project's `sessions` entry still means "the DeepCode agent is
/// running". A free shell may come and go while that agent keeps working, and it must never make
/// the project look started or make the stop/restart logic treat it as the agent.
pub struct FreeShell {
    pub session: Session,
    pub container_name: String,
    pub life: Arc<SessionLife>,
}

/// Controls a project's broker thread.
pub struct BrokerControl {
    pub stop: Arc<AtomicBool>,
    pub seen: Arc<Mutex<HashSet<String>>>,
}

/// A marker in the data directory recording that this app stopped Docker Desktop for
/// idleness. It survives an app restart, so the next launch can start it on the first Run.
const IDLE_DOCKER_MARKER: &str = "idle-docker-stopped";

pub struct AppState {
    pub store: Mutex<Store>,
    pub docker: Mutex<Option<Docker>>,
    pub sessions: Mutex<HashMap<String, LiveSession>>,
    /// The operator's plain shells, by project. Kept apart from `sessions`, which is the
    /// agent's PTY and the thing that decides whether the project is running.
    pub free_shells: Mutex<HashMap<String, FreeShell>>,
    /// Bytes the terminal produced for a project whose session is still starting.
    ///
    /// `docker run -t` asks the terminal for its cursor position as soon as the PTY exists,
    /// and xterm's answer travels through `write_to_session`. The session is registered a
    /// moment later, so that answer used to be refused -- and Docker, never answered, left the
    /// container's TTY in a state of its own choosing. A TUI that draws for a box it does not
    /// have scrolls on every spinner tick instead of overwriting. Small and per project;
    /// flushed the moment the session registers, dropped when a start does not.
    pub early_input: Mutex<HashMap<String, Vec<u8>>>,
    /// The terminal size the window last asked for, per project.
    ///
    /// Kept when no session exists, because the pane asks for its size as soon as it lays
    /// out -- before a Run, and before every restart -- and a new PTY is created at whatever
    /// size the start has. Without this the PTY is born at the 40x120 guess while the pane is
    /// some other size, and a TUI that is even one row taller than its terminal scrolls on
    /// every repaint instead of overwriting: the status line stacks up the screen.
    pub terminal_sizes: Mutex<HashMap<String, (u16, u16)>>,
    /// The last terminal size *any* project asked for.
    ///
    /// A pane that has never been on screen has never reported a size, so a project selected
    /// for the first time while another tab is showing would start at the 40x120 guess even
    /// though the window's terminal area is some other size. Every project in a window shares
    /// that area, so the last size any of them reported is a far better guess than a constant.
    /// It is only a fallback: a per-project size still wins.
    pub last_terminal_size: Mutex<Option<(u16, u16)>>,
    /// Sandboxes that started before their tools existed, by the image being built for them.
    ///
    /// Keyed by image rather than by project because that is what the build knows when it
    /// finishes: one build can have several projects waiting on it, and the queue is drained
    /// when that build succeeds.
    pub tools_arriving: Mutex<HashMap<String, Vec<String>>>,
    /// Images currently being built. Two builds of one image share one build log and one
    /// tag, and a second writer behind a first writer's file offset is how a log acquires a
    /// gap of NULs: whatever the second one writes lands where the first one had got to.
    pub building: Mutex<std::collections::HashSet<String>>,
    /// request id -> the pending request, mirrored for the frontend.
    pub pending: Mutex<HashMap<String, PermissionRequest>>,
    pub pending_order: Mutex<Vec<String>>,
    pub brokers: Mutex<HashMap<String, BrokerControl>>,
    pub proxies: Mutex<HashMap<String, Arc<EgressProxy>>>,
    /// Projects whose sandbox this process has frozen.
    ///
    /// Only ever the answer Docker gave, never the intent: a pause that failed (a container that
    /// is not running cannot be frozen) must not make the window say the sandbox is held when it
    /// is not. `start_broker` freezes on a request that reaches the window -- a permission
    /// dialog or a presentation panel -- and thaws when there is nothing left to decide;
    /// `stop_session_internal` clears it, so a stopped project is never remembered as frozen.
    pub frozen: Mutex<std::collections::HashSet<String>>,
    /// Projects whose sandbox is paused because the agent has been idle.
    ///
    /// Separate from `frozen`, which is the answer Docker gave. This is the *reason*: while it
    /// is set, a keystroke is allowed to thaw the sandbox. A decision freeze is not -- the
    /// agent may not read the terminal while a permission dialog is open.
    pub idle_paused: Mutex<HashSet<String>>,
    /// The last time the operator touched a project's terminal, by project.
    pub last_user_input: Mutex<HashMap<String, Instant>>,
    /// The last time the operator did anything the idle stages care about.
    pub last_user_activity: Mutex<Instant>,
    /// One gate per project around waking a paused sandbox and writing the input that woke it.
    ///
    /// Two keystrokes can arrive as two concurrent commands. Without this they would both see
    /// the pause, both call `docker unpause`, and the loser could deliver its byte before the
    /// winner -- or report a failure after the sandbox was already awake.
    pub input_gates: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    /// Serialises queueing replay prompts with the flusher taking them. Without it, an answer
    /// arriving while the flusher reads the file could be lost, and two flushers could send the
    /// same prompt twice.
    pub replay_flush: Mutex<()>,
    /// Operator input typed while a restored popup's replay prompt is being submitted.
    ///
    /// The key's presence means the project is waiting for a replay; the value is the input
    /// chunks typed in the meantime. The chunks are kept separate, not concatenated, because
    /// `text` and `\r` arriving as one PTY write is exactly what the CLI's input parser treats
    /// as a return-with-text chunk and submits without inserting the text. They are written
    /// immediately after the replay's Enter, never into the middle of the replay message. One
    /// map gives the check-and-buffer operation a single lock, so no input can slip between
    /// "is a replay running" and "buffer it".
    pub replay_input: Mutex<HashMap<String, Vec<String>>>,
    /// Whether Docker Desktop was stopped by the idle stage. Cleared by a successful start
    /// or restart, and by any Run that had to wake it.
    pub idle_docker_stopped: AtomicBool,
    /// The last availability the Docker probe saw. The idle stage uses a false-to-true edge
    /// to treat an operator starting Docker Desktop by hand as activity, rather than stopping
    /// it again on the very next tick.
    pub docker_seen_available: AtomicBool,
    /// The last engine resources reported by `docker info`, kept for project diagnostics.
    ///
    /// A probe costs three Docker CLI calls; project settings should not have to run one every
    /// time the dialog opens. Both fields are only overwritten when the engine reports a value,
    /// so a stopped daemon does not erase what the VM was last known to have.
    pub engine_memory_mb: Mutex<Option<u64>>,
    pub engine_cpus: Mutex<Option<u32>>,
    /// Tasks the operator clicked "Send now" for, by project. Transient on purpose: an
    /// explicit send is a request for this session, while `auto_submit` is the setting that
    /// survives a restart.
    pub task_forced: Mutex<HashMap<String, HashSet<String>>>,
    /// Monotonic sequence for host-written focus requests. The CLI ignores a request whose
    /// sequence is not newer than the last one it applied.
    pub agent_focus_seq: AtomicU64,
    /// Projects with a task-dispatch thread running, so a 400 ms watcher tick cannot spawn
    /// two threads that both try to type the same task into the PTY.
    pub task_dispatching: Mutex<HashSet<String>>,
    /// Whether this exit was a deliberate quit that may also stop Docker Desktop.
    ///
    /// Set by **Quit to Desktop**, the tray's **Quit**, and a window close that does not hide to
    /// the tray, when the setting is on. `shutdown_cleanup` reads and clears it once. It is
    /// deliberately not derived from "the process is exiting": an update restart also exits, and
    /// taking the Docker VM down for a new binary would turn every update into a Docker restart.
    pub quit_docker_requested: AtomicBool,
    /// Running HTTP servers, keyed by server id, so the UI can report what is
    /// listening and stop it again.
    pub remote_servers: Mutex<HashMap<String, crate::remote_server::RunningServer>>,
    /// Projects with a start already in flight.
    ///
    /// Starting is not atomic -- the session is only registered once the container is
    /// up -- so without this two overlapping starts would both proceed and the second
    /// would fail on the container name.
    pub starting: Mutex<std::collections::HashSet<String>>,
    /// Serialises container deletion against the start path's sharing probe.
    ///
    /// On Docker Desktop's bind-mount layer, removing a bind-mounted container while the
    /// probe runs `docker create`/`docker cp` can wedge file sharing. The sweep takes this
    /// gate and re-checks `any_starting`; the probe takes it around `check_host_sharing`,
    /// so a sweep already in progress finishes before the probe begins instead of racing it.
    pub cleanup_gate: Mutex<()>,
    /// Whether the last container-start attempt found the daemon reachable but its container
    /// runtime not answering. `docker version` can succeed while `docker run` hangs, and this
    /// is how the status strip can say so without running a container on every poll.
    pub runtime_wedged: std::sync::atomic::AtomicBool,
    /// The last model list read from the configured API, with the base URL and key it was
    /// read with.
    ///
    /// Kept because the header asks on every project switch and the answer changes only when
    /// the credentials do; the key is digested rather than stored, because the point of the
    /// cache is to avoid repeating a request, not to keep a second copy of a secret around.
    pub models: Mutex<Option<(String, Vec<deepsand_core::models::ModelChoice>)>>,
    /// The image id whose seccomp profile has already been checked against the profile
    /// being applied, with the digest that was found.
    ///
    /// Reading the digest out of an image means starting a throwaway container, so it is
    /// done once per image build rather than once per sandbox start. It is keyed by image
    /// id, which changes on every rebuild, so a rebuilt or re-tagged image is re-checked.
    pub verified_seccomp: Mutex<Option<(String, String)>>,
    /// One producer (the session callbacks) and two consumers (the desktop event
    /// channel and any remote SSE subscriber), so the two views cannot drift.
    pub remote_events: tokio::sync::broadcast::Sender<crate::remote_server::RemoteEvent>,
    pub startup_error: Mutex<Option<String>>,
    /// A counter per project, bumped by every deliberate stop or replacement.
    ///
    /// A scheduled automatic restart remembers the value it was planned under and abandons
    /// itself if it changed. A Stop that arrives while the restart is waiting is an answer,
    /// and an automatic restart that overrode it would be the machine doing what the operator
    /// just said not to.
    pub stop_epochs: Mutex<HashMap<String, u64>>,
    /// A counter per project, bumped by every start attempt.
    ///
    /// A Run that is waiting for a tools build uses it to notice that a newer start -- the
    /// "Start now without tools" button, or another Run -- has taken over, and returns
    /// without starting a container. Without it the first Run would start a sandbox seconds
    /// after the operator had asked for a different one.
    pub start_epochs: Mutex<HashMap<String, u64>>,
    /// Consecutive unexpected exits from sessions that did not last long enough to count as
    /// healthy. Bounds a crash loop: a sandbox that cannot stay up must not be rebuilt for ever.
    pub early_exits: Mutex<HashMap<String, u32>>,
    /// Set once shutdown has begun. A scheduled restart checks this before starting a container.
    pub shutting_down: AtomicBool,
}

/// Released on drop, so a start that returns early or panics does not leave the
/// project locked out.
pub struct StartGuard<'a> {
    state: &'a AppState,
    project_id: String,
}

impl Drop for StartGuard<'_> {
    fn drop(&mut self) {
        self.state
            .starting
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&self.project_id);
    }
}

impl AppState {
    pub fn new(store: Store, startup_error: Option<String>) -> Self {
        // Docker Desktop can stay stopped across an app restart. The marker is what tells the
        // next launch to start it on the first Run instead of reporting an unreachable daemon.
        let idle_docker_stopped = store.data_dir().join(IDLE_DOCKER_MARKER).is_file();
        Self {
            store: Mutex::new(store),
            docker: Mutex::new(None),
            sessions: Mutex::new(HashMap::new()),
            free_shells: Mutex::new(HashMap::new()),
            early_input: Mutex::new(HashMap::new()),
            terminal_sizes: Mutex::new(HashMap::new()),
            last_terminal_size: Mutex::new(None),
            tools_arriving: Mutex::new(HashMap::new()),
            pending: Mutex::new(HashMap::new()),
            pending_order: Mutex::new(Vec::new()),
            brokers: Mutex::new(HashMap::new()),
            proxies: Mutex::new(HashMap::new()),
            remote_servers: Mutex::new(HashMap::new()),
            starting: Mutex::new(std::collections::HashSet::new()),
            cleanup_gate: Mutex::new(()),
            frozen: Mutex::new(std::collections::HashSet::new()),
            idle_paused: Mutex::new(HashSet::new()),
            last_user_input: Mutex::new(HashMap::new()),
            last_user_activity: Mutex::new(Instant::now()),
            input_gates: Mutex::new(HashMap::new()),
            replay_flush: Mutex::new(()),
            replay_input: Mutex::new(HashMap::new()),
            idle_docker_stopped: AtomicBool::new(idle_docker_stopped),
            docker_seen_available: AtomicBool::new(false),
            engine_memory_mb: Mutex::new(None),
            engine_cpus: Mutex::new(None),
            task_forced: Mutex::new(HashMap::new()),
            agent_focus_seq: AtomicU64::new(0),
            task_dispatching: Mutex::new(HashSet::new()),
            quit_docker_requested: AtomicBool::new(false),
        runtime_wedged: std::sync::atomic::AtomicBool::new(false),
            building: Mutex::new(std::collections::HashSet::new()),
            verified_seccomp: Mutex::new(None),
            models: Mutex::new(None),
            // Sized for a burst of terminal output; a slow subscriber lags and is
            // told so rather than blocking the sandbox's output path.
            remote_events: tokio::sync::broadcast::channel(2048).0,
            startup_error: Mutex::new(startup_error),
            stop_epochs: Mutex::new(HashMap::new()),
            start_epochs: Mutex::new(HashMap::new()),
            early_exits: Mutex::new(HashMap::new()),
            shutting_down: AtomicBool::new(false),
        }
    }

    /// Locate the Docker CLI once and reuse it.
    pub fn docker(&self) -> deepsand_core::Result<Docker> {
        if let Some(docker) = self.docker.lock().unwrap().clone() {
            return Ok(docker);
        }
        let docker = Docker::locate()?;
        *self.docker.lock().unwrap() = Some(docker.clone());
        Ok(docker)
    }

    /// Remember what the engine reported about its own VM, when it reported anything.
    ///
    /// `None` is not evidence that the engine has no memory or no CPUs; it is the absence of
    /// an answer, so the previous known value is kept rather than overwritten.
    pub fn note_engine_resources(&self, memory_mb: Option<u64>, cpus: Option<u32>) {
        if let Some(memory_mb) = memory_mb {
            *self.engine_memory_mb.lock().unwrap_or_else(|p| p.into_inner()) = Some(memory_mb);
        }
        if let Some(cpus) = cpus {
            *self.engine_cpus.lock().unwrap_or_else(|p| p.into_inner()) = Some(cpus);
        }
    }

    /// The last engine resources reported by `docker info`, if it has reported any.
    pub fn engine_resources(&self) -> (Option<u64>, Option<u32>) {
        let memory = *self.engine_memory_mb.lock().unwrap_or_else(|p| p.into_inner());
        let cpus = *self.engine_cpus.lock().unwrap_or_else(|p| p.into_inner());
        (memory, cpus)
    }

    /// Ask the dispatcher to send one task next, regardless of its auto-submit setting.
    pub fn force_task(&self, project_id: &str, task_id: &str) {
        self.task_forced
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entry(project_id.to_string())
            .or_default()
            .insert(task_id.to_string());
    }

    /// Task ids the operator explicitly asked to send now in this project.
    pub fn forced_tasks(&self, project_id: &str) -> HashSet<String> {
        self.task_forced
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(project_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn clear_forced_task(&self, project_id: &str, task_id: &str) {
        let mut map = self.task_forced.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(set) = map.get_mut(project_id) {
            set.remove(task_id);
            if set.is_empty() {
                map.remove(project_id);
            }
        }
    }

    /// Claim the single task-dispatch slot for a project. False means one is already running.
    pub fn begin_task_dispatch(&self, project_id: &str) -> bool {
        self.task_dispatching
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(project_id.to_string())
    }

    pub fn end_task_dispatch(&self, project_id: &str) {
        self.task_dispatching
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id);
    }

    /// Take the start lock for a project, or `None` if a start is already running.
    ///
    /// The returned guard releases it on drop, so an early return or a panic cannot
    /// leave a project permanently unstartable.
    pub fn begin_start(&self, project_id: &str) -> Option<StartGuard<'_>> {
        let mut set = self.starting.lock().unwrap_or_else(|p| p.into_inner());
        if !set.insert(project_id.to_string()) {
            return None;
        }
        // Anything held from a start that never registered belongs to a session that no
        // longer exists; delivering it to the new one would type the old terminal's answers
        // into it. Done while the start marker is still held: a write that sees `is_starting`
        // can only run after this, so its answer cannot be cleared out from under it.
        self.clear_early_input(project_id);
        drop(set);
        Some(StartGuard {
            state: self,
            project_id: project_id.to_string(),
        })
    }

    /// Whether a start is in flight, which is when terminal input has nowhere to go yet.
    pub fn is_starting(&self, project_id: &str) -> bool {
        self.starting
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains(project_id)
    }

    /// Whether any project is mid-start. A successful build fills the tools cache with another
    /// host-bind-mounted container; on Docker Desktop that can wedge the file-sharing layer
    /// underneath the start that is probing its mounts at the same moment, so the fill waits.
    pub fn any_starting(&self) -> bool {
        !self.starting
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
    }

    /// The gate that keeps container deletion and the sharing probe from overlapping.
    ///
    /// Callers hold the returned guard across their Docker work. The lock is not re-entrant,
    /// so a caller must not acquire it while already holding it.
    pub fn cleanup_gate(&self) -> std::sync::MutexGuard<'_, ()> {
        self.cleanup_gate.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Hold a terminal's output for a session that has not registered yet.
    ///
    /// The buffer is capped: this exists for `docker run -t`'s cursor-position handshake and
    /// the first keystrokes, not as a transcript. Beyond that, input is dropped exactly as it
    /// was before.
    pub fn hold_early_input(&self, project_id: &str, data: &[u8]) {
        const EARLY_INPUT_MAX: usize = 64 * 1024;
        if data.is_empty() {
            return;
        }
        let mut held = self.early_input.lock().unwrap_or_else(|p| p.into_inner());
        let buffer = held.entry(project_id.to_string()).or_default();
        let room = EARLY_INPUT_MAX.saturating_sub(buffer.len());
        buffer.extend_from_slice(&data[..data.len().min(room)]);
    }

    /// Take what was held, leaving nothing behind.
    pub fn take_early_input(&self, project_id: &str) -> Vec<u8> {
        self.early_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id)
            .unwrap_or_default()
    }

    /// Forget what was held: the start did not produce a session to deliver it to.
    pub fn clear_early_input(&self, project_id: &str) {
        self.early_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id);
    }

    /// Remember the size the window wants for a project's terminal.
    ///
    /// Zero is ignored: a pane that is hidden or not yet laid out has no size, and a PTY born
    /// at 0x0 is worse than one born at the default.
    pub fn remember_terminal_size(&self, project_id: &str, rows: u16, cols: u16) {
        if rows == 0 || cols == 0 {
            return;
        }
        self.terminal_sizes
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(project_id.to_string(), (rows, cols));
        *self
            .last_terminal_size
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Some((rows, cols));
    }

    /// The size the window last asked for, if it has asked at all.
    pub fn terminal_size(&self, project_id: &str) -> Option<(u16, u16)> {
        self.terminal_sizes
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(project_id)
            .copied()
    }

    /// The size the next start should use when this project has never reported one.
    ///
    /// A pane that has never been shown has no size of its own, but it lives in the same
    /// window as every project that has, so the last size reported by any project is the
    /// closest thing to the truth available without asking the window.
    pub fn fallback_terminal_size(&self) -> Option<(u16, u16)> {
        *self
            .last_terminal_size
            .lock()
            .unwrap_or_else(|p| p.into_inner())
    }

    /// Container names a live session owns, which is what "not an orphan" means.
    pub fn live_container_names(&self) -> Vec<String> {
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .values()
            .map(|live| live.container_name.clone())
            .collect()
    }

    /// Projects with a start in flight.
    ///
    /// A container exists before its session is registered, so a sweep that only consulted
    /// [`Self::live_container_names`] would delete a sandbox that is in the middle of starting.
    pub fn starting_projects(&self) -> Vec<String> {
        self.starting
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .cloned()
            .collect()
    }

    /// Whether the app has begun shutting down.
    pub fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::SeqCst)
    }

    /// Whether this process has the project's sandbox frozen.
    pub fn is_frozen(&self, project_id: &str) -> bool {
        self.frozen.lock().unwrap_or_else(|p| p.into_inner()).contains(project_id)
    }

    /// Start holding operator input behind a replay prompt.
    pub fn begin_replay_input(&self, project_id: &str) {
        self.replay_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entry(project_id.to_string())
            .or_default();
    }

    /// Buffer input if a replay is in flight. Returns false when normal delivery should proceed.
    ///
    /// One lock covers the check and the append, so a byte cannot arrive between "is a replay
    /// running?" and "hold it" and then be typed into the replay message.
    pub fn buffer_replay_input(&self, project_id: &str, data: &str) -> bool {
        let mut held = self.replay_input.lock().unwrap_or_else(|p| p.into_inner());
        let Some(buffer) = held.get_mut(project_id) else {
            return false;
        };
        let used: usize = buffer.iter().map(String::len).sum();
        if used < REPLAY_INPUT_LIMIT {
            let room = REPLAY_INPUT_LIMIT - used;
            let mut end = data.len().min(room);
            while end > 0 && !data.is_char_boundary(end) {
                end -= 1;
            }
            if end > 0 {
                // One chunk per write, in the order xterm produced them. Concatenating would
                // merge a typed line with its Enter into the CLI's return-with-text case.
                buffer.push(data[..end].to_string());
            }
        }
        true
    }

    /// Drain the input held so far without ending the replay hold.
    pub fn take_replay_input(&self, project_id: &str) -> Vec<String> {
        self.replay_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get_mut(project_id)
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Finish the replay hold, returning any input that arrived in the final instant.
    pub fn finish_replay_input(&self, project_id: &str) -> Vec<String> {
        self.replay_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id)
            .unwrap_or_default()
    }

    /// Record that the project's sandbox is frozen now.
    pub fn mark_frozen(&self, project_id: &str) {
        self.frozen.lock().unwrap_or_else(|p| p.into_inner()).insert(project_id.to_string());
    }

    /// Forget that the project's sandbox is frozen, returning whether it was.
    pub fn clear_frozen(&self, project_id: &str) -> bool {
        self.frozen.lock().unwrap_or_else(|p| p.into_inner()).remove(project_id)
    }

    /// Record that idleness is one of the reasons this sandbox should stay paused.
    ///
    /// This is deliberately not `mark_frozen`: that one means Docker agreed, and this one is
    /// the reason a keystroke is allowed to take the pause back.
    pub fn mark_idle_pause(&self, project_id: &str) {
        self.idle_paused
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(project_id.to_string());
    }

    /// Drop the idle reason, returning whether it was set.
    pub fn clear_idle_pause(&self, project_id: &str) -> bool {
        self.idle_paused
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id)
    }

    /// Whether idleness is currently a reason for this sandbox to be paused.
    pub fn idle_pause_requested(&self, project_id: &str) -> bool {
        self.idle_paused
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains(project_id)
    }

    /// The operator touched this project's terminal: reset its quiet clock and the global one.
    pub fn note_user_input(&self, project_id: &str) {
        let now = Instant::now();
        self.last_user_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(project_id.to_string(), now);
        *self
            .last_user_activity
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = now;
    }

    /// An operator action that is not a terminal keystroke, such as answering a dialog.
    pub fn note_user_activity(&self) {
        *self
            .last_user_activity
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Instant::now();
    }

    /// How long this project's terminal has been untouched, or `None` if it never was.
    pub fn project_user_quiet_for(&self, project_id: &str) -> Option<Duration> {
        self.last_user_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(project_id)
            .copied()
            .map(|at| at.elapsed())
    }

    /// How long it has been since the operator did anything the idle stages care about.
    pub fn user_quiet_for(&self) -> Duration {
        self.last_user_activity
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .elapsed()
    }

    /// The gate that makes "wake the sandbox" and "write the input that woke it" one step.
    pub fn input_gate(&self, project_id: &str) -> Arc<Mutex<()>> {
        self.input_gates
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entry(project_id.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }

    /// Forget everything about a project that only exists while it has a live session.
    pub fn forget_project_idle_state(&self, project_id: &str) {
        self.clear_idle_pause(project_id);
        self.last_user_input
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id);
        self.input_gates
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id);
    }

    pub fn has_sessions(&self) -> bool {
        !self
            .sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
    }

    /// The projects with a live PTY session, in no particular order.
    pub fn session_projects(&self) -> Vec<String> {
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .keys()
            .cloned()
            .collect()
    }

    /// Whether every live sandbox is frozen for idleness; true when there are none.
    ///
    /// Stage two uses this to tell "nothing is working" from "a sandbox exists". An idle
    /// sandbox is not a reason to keep the VM alive, but one running a turn -- or one the
    /// operator is interacting with, which keeps its quiet clock fresh -- is. `is_frozen` is
    /// part of the answer because a pause Docker refused must not be mistaken for one that
    /// happened, or stage two would end a turn that was still running.
    pub fn all_sessions_idle(&self) -> bool {
        self.session_projects()
            .into_iter()
            .all(|project_id| self.idle_pause_requested(&project_id) && self.is_frozen(&project_id))
    }

    pub fn any_start_in_flight(&self) -> bool {
        !self
            .starting
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
    }

    pub fn any_build_in_flight(&self) -> bool {
        !self
            .building
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
    }

    /// Whether a build's output is still being copied into a running sandbox.
    ///
    /// `docker cp`/`exec` into a paused container is refused, so this is a reason not to pause
    /// one even when the prompt looks idle. `tools_arriving` is keyed by image and emptied when
    /// the queue drains.
    pub fn any_tools_arriving(&self) -> bool {
        !self
            .tools_arriving
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
    }

    pub fn idle_docker_stopped(&self) -> bool {
        self.idle_docker_stopped.load(Ordering::SeqCst)
    }

    pub fn mark_idle_docker_stopped(&self) {
        self.idle_docker_stopped.store(true, Ordering::SeqCst);
        // Docker Desktop stays stopped after this process exits. The marker is how the next
        // launch knows the first Run has to start it rather than reporting an unreachable
        // daemon. A failed write costs one confusing launch, not a broken sandbox.
        let store = self.store.lock().unwrap_or_else(|p| p.into_inner());
        let _ = std::fs::write(store.data_dir().join(IDLE_DOCKER_MARKER), b"1");
    }

    pub fn clear_idle_docker_stopped(&self) {
        self.idle_docker_stopped.store(false, Ordering::SeqCst);
        let store = self.store.lock().unwrap_or_else(|p| p.into_inner());
        let _ = std::fs::remove_file(store.data_dir().join(IDLE_DOCKER_MARKER));
    }

    /// Record what the last Docker probe said, returning the previous answer.
    pub fn note_docker_available(&self, available: bool) -> bool {
        self.docker_seen_available.swap(available, Ordering::SeqCst)
    }

    pub fn docker_seen_available(&self) -> bool {
        self.docker_seen_available.load(Ordering::SeqCst)
    }

    /// Record that this exit is a deliberate quit, so `shutdown_cleanup` may stop Docker Desktop.
    ///
    /// Set only when the operator's setting is on: the flag is the decision, and leaving it off
    /// is how a disabled setting is honoured.
    pub fn request_quit_docker(&self) {
        self.quit_docker_requested.store(true, Ordering::SeqCst);
    }

    /// Whether a quit that may stop Docker Desktop is pending, without consuming it.
    ///
    /// The window-destroyed path reads this to give the cleanup a longer leash when there is a
    /// Docker stop to finish; `take_quit_docker_request` then hands the work out exactly once.
    pub fn quit_docker_requested(&self) -> bool {
        self.quit_docker_requested.load(Ordering::SeqCst)
    }

    /// Claim the quit-time Docker stop for this pass of `shutdown_cleanup`.
    ///
    /// Both the window handler and `RunEvent::Exit` call that function, and the stop must run
    /// on only one of them.
    pub fn take_quit_docker_request(&self) -> bool {
        self.quit_docker_requested.swap(false, Ordering::SeqCst)
    }

    pub fn is_running(&self, project_id: &str) -> bool {
        self.sessions.lock().unwrap().contains_key(project_id)
    }

    /// Remove a session only if it is the one whose PTY just closed.
    ///
    /// An exit callback runs on the waiter thread, which can wake up long after a Stop, a
    /// restart, or another start has replaced this session. Matching the per-session
    /// [`SessionLife`] is what keeps a stale waiter from tearing down its successor.
    pub fn take_session_if_current(
        &self,
        project_id: &str,
        life: &Arc<SessionLife>,
    ) -> Option<LiveSession> {
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        match sessions.get(project_id) {
            Some(live) if Arc::ptr_eq(&live.life, life) => sessions.remove(project_id),
            _ => None,
        }
    }

    /// The deliberate-stop clock for a project; see [`AppState::stop_epochs`].
    pub fn stop_epoch(&self, project_id: &str) -> u64 {
        self.stop_epochs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(project_id)
            .copied()
            .unwrap_or(0)
    }

    /// Record that the project was stopped or replaced on purpose.
    pub fn bump_stop_epoch(&self, project_id: &str) {
        let mut epochs = self.stop_epochs.lock().unwrap_or_else(|p| p.into_inner());
        let epoch = epochs.entry(project_id.to_string()).or_insert(0);
        *epoch = epoch.wrapping_add(1);
    }

    /// The start clock for a project; see [`AppState::start_epochs`].
    pub fn start_epoch(&self, project_id: &str) -> u64 {
        self.start_epochs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(project_id)
            .copied()
            .unwrap_or(0)
    }

    /// Record a new start attempt and return the value that attempt owns.
    pub fn bump_start_epoch(&self, project_id: &str) -> u64 {
        let mut epochs = self.start_epochs.lock().unwrap_or_else(|p| p.into_inner());
        let epoch = epochs.entry(project_id.to_string()).or_insert(0);
        *epoch = epoch.wrapping_add(1);
        *epoch
    }

    /// Count an unexpected exit, unless the session lasted long enough to be healthy.
    ///
    /// Returns the number of consecutive early exits, which is what bounds the restart loop.
    pub fn note_early_exit(&self, project_id: &str, healthy: bool) -> u32 {
        let mut counts = self.early_exits.lock().unwrap_or_else(|p| p.into_inner());
        if healthy {
            counts.remove(project_id);
            return 0;
        }
        let count = counts.entry(project_id.to_string()).or_insert(0);
        *count = count.saturating_add(1);
        *count
    }

    /// An explicit start wipes the crash-loop verdict: the operator asked for this one.
    pub fn clear_early_exits(&self, project_id: &str) {
        self.early_exits
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id);
    }

    pub fn broker(&self, project_id: &str) -> Broker {
        let store = self.store.lock().unwrap();
        Broker::new(store.data_dir(), project_id)
    }

    /// The next focus-request sequence. Strictly increasing for the life of this app process;
    /// a fresh CLI clears its focus file at start, so starting from one is enough.
    pub fn next_agent_focus_seq(&self) -> u64 {
        self.agent_focus_seq.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Register a request in the pending set. Returns false if it was already
    /// known, so the UI is never asked twice about the same thing.
    pub fn register_request(&self, request: PermissionRequest) -> bool {
        let mut pending = self.pending.lock().unwrap();
        if pending.contains_key(&request.id) {
            return false;
        }
        self.pending_order.lock().unwrap().push(request.id.clone());
        pending.insert(request.id.clone(), request);
        true
    }

    pub fn resolve_request(&self, request_id: &str) -> Option<PermissionRequest> {
        let removed = self.pending.lock().unwrap().remove(request_id);
        if removed.is_some() {
            self.pending_order.lock().unwrap().retain(|id| id != request_id);
        }
        removed
    }

    /// Pending requests in arrival order.
    pub fn pending_requests(&self) -> Vec<PermissionRequest> {
        let order = self.pending_order.lock().unwrap().clone();
        let pending = self.pending.lock().unwrap();
        order.iter().filter_map(|id| pending.get(id).cloned()).collect()
    }


    /// The longest a request for this project has been waiting, by its own timestamp.
    ///
    /// When a popup is open the sandbox is already frozen for the decision, so the agent's
    /// activity report is not the right clock for idleness: the agent is blocked on the
    /// operator. A request nobody has touched for the full quiet period is idleness even
    /// though a dialog is on screen. An unparseable timestamp yields `None`, which keeps the
    /// sandbox awake -- the same fail-closed direction as a missing activity report.
    pub fn pending_idle_for(&self, project_id: &str) -> Option<Duration> {
        let now = deepsand_core::now_ms();
        self.pending_requests()
            .into_iter()
            .filter(|request| request.project == project_id)
            .filter_map(|request| deepsand_core::ms_from_iso(&request.created_at))
            .map(|created| {
                Duration::from_millis(now.saturating_sub(created).max(0) as u64)
            })
            .max()
    }

    /// Forget requests whose files have disappeared, so a stale dialog cannot
    /// be answered after the sandbox has moved on.
    pub fn reconcile_pending(&self, project_id: &str, open_ids: &[String]) {
        let stale: Vec<String> = {
            let pending = self.pending.lock().unwrap();
            pending
                .iter()
                .filter(|(_, request)| request.project == project_id && !open_ids.contains(&request.id))
                .map(|(id, _)| id.clone())
                .collect()
        };
        for id in stale {
            self.resolve_request(&id);
        }
    }

    pub fn stop_broker(&self, project_id: &str) {
        if let Some(control) = self.brokers.lock().unwrap().remove(project_id) {
            control.stop.store(true, Ordering::Relaxed);
        }
        // Anything still pending for that project is gone with the container. The request
        // files are the cache: mark them deferred first, so the next Run re-announces them
        // as "restored" and can feed an answer back into the resumed conversation. This is
        // written before the in-memory set is forgotten, so an app restart keeps it too.
        let pending: Vec<PermissionRequest> = self
            .pending_requests()
            .into_iter()
            .filter(|r| r.project == project_id)
            .collect();
        if !pending.is_empty() {
            let broker = self.broker(project_id);
            for request in &pending {
                if let Err(err) = broker.mark_deferred(&request.id) {
                    tracing::warn!(
                        project = %project_id,
                        request = %request.id,
                        error = %err,
                        "could not record a pending request for replay"
                    );
                }
            }
        }
        for request in pending {
            self.resolve_request(&request.id);
        }
    }

    pub fn rejected_for(&self, project_id: &str) -> (Vec<PermissionRequest>, Vec<RejectedRequest>) {
        self.broker(project_id).scan_detailed()
    }
}
