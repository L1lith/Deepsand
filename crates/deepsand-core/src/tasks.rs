//! A project's operator-written task queue.
//!
//! Tasks are ordinary project state, stored in `state.json` beside the project's other
//! settings. They are deliberately not a permission mechanism: a task is text the operator
//! wrote for the agent, and the agent may read the list, add a task, mark one done, or attach
//! a question to one. None of those can widen what the sandbox can reach.
//!
//! There are four states, and the difference between `Waiting` and the others is the point:
//!
//! * `Pending` - not submitted yet, or answered and ready for a follow-up turn.
//! * `Submitted` - handed to the agent.
//! * `Waiting` - the agent asked the operator a question about this task. The automatic
//!   dispatcher skips it and can send another pending task while the answer is outstanding.
//! * `Done` - finished.
//!
//! A question is a plain note in the task list the operator answers in the Tasks tab. It is
//! not a `deepsand_present_html`/permission request: those still hold the sandbox still until
//! the operator answers, which is the security rule for a decision. The task question exists
//! so a task that is merely missing information can be parked without freezing the whole
//! sandbox or blocking the other tasks.

use crate::error::{Result, SandboxError};
use crate::model::Project;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Larger than any useful prompt; small enough that the task list stays a list rather than a log.
pub const MAX_TASKS_PER_PROJECT: usize = 200;
pub const MAX_TASK_TEXT_CHARS: usize = 4000;
pub const MAX_TASK_QUESTION_CHARS: usize = 2000;
pub const MAX_TASK_ANSWER_CHARS: usize = 2000;
/// Bounded completion/skip summary stored on the task and shown in the Tasks tab.
pub const MAX_TASK_RESULT_CHARS: usize = 2000;
/// Longest agent/claim owner label accepted from the sandbox (a subagent name is short).
pub const MAX_TASK_OWNER_CHARS: usize = 64;
/// A task action file is tiny by construction; this is the hostile-input ceiling.
pub const MAX_TASK_ACTION_BYTES: u64 = 16 * 1024;
/// Prefix for a task action id written by the sandbox bridge.
pub const TASK_ACTION_ID_PREFIX: &str = "taskact_";
/// A task is a message; a handful of attached files is plenty.
pub const MAX_TASK_ATTACHMENTS: usize = 16;
pub const MAX_TASK_ATTACHMENT_PATH_CHARS: usize = 1024;
/// Agent-suggested task sets: bounded so a popup cannot become a document.
pub const TASK_SUGGESTION_ID_PREFIX: &str = "sug_";
pub const MAX_TASK_SUGGESTION_BYTES: u64 = 64 * 1024;
pub const MAX_SUGGESTED_TASKS: usize = 20;
pub const MAX_SUGGESTION_TITLE_CHARS: usize = 120;
pub const MAX_SUGGESTION_PURPOSE_CHARS: usize = 500;
pub const MAX_SUGGESTION_NOTE_CHARS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Pending,
    Submitted,
    Waiting,
    Done,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TaskStatus::Pending => "pending",
            TaskStatus::Submitted => "submitted",
            TaskStatus::Waiting => "waiting",
            TaskStatus::Done => "done",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "pending" => Some(TaskStatus::Pending),
            "submitted" | "sent" => Some(TaskStatus::Submitted),
            "waiting" => Some(TaskStatus::Waiting),
            "done" | "completed" => Some(TaskStatus::Done),
            _ => None,
        }
    }
}

/// How finishing a task is approved.
///
/// `Silent` lets the agent finish with `deepsand_task_complete`. `ImageApproval` refuses
/// that tool and requires the operator to approve a task-review image
/// (`deepsand_show_image` with `task_review`), or to mark the task done themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TaskCompletionPolicy {
    #[default]
    Silent,
    ImageApproval,
}

impl TaskCompletionPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            TaskCompletionPolicy::Silent => "silent",
            TaskCompletionPolicy::ImageApproval => "image-approval",
        }
    }
}

/// Resolve the completion rule for one task: its own override wins, otherwise the app-wide
/// default applies.
pub fn effective_completion_policy(
    task: &TaskItem,
    global_default: TaskCompletionPolicy,
) -> TaskCompletionPolicy {
    task.completion_policy.unwrap_or(global_default)
}

/// One file or folder the operator attached to a task.
///
/// `path` is the host path and belongs to operator state only. It is stripped when the task is
/// published into the sandbox's `state/tasks.json` snapshot; the agent only ever receives
/// `sandbox_path`, resolved immediately for workspace/grant files and filled in when an outside
/// attachment is copied into the sandbox as the task is dispatched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TaskAttachment {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_dir: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_path: Option<String>,
}

/// One task in a project's queue.
///
/// `question` is what the agent last asked; `answer` is what the operator replied. Both are
/// kept so the agent can read the exchange later with `deepsand_tasks_list`, and so a
/// follow-up prompt can name the question the answer belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TaskItem {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub auto_submit: bool,
    /// Per-task completion approval override; `None` inherits the app-wide default.
    /// Additive: an older build ignores the field and keeps the previous silent behaviour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_policy: Option<TaskCompletionPolicy>,
    #[serde(default)]
    pub status: TaskStatus,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub question: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub answer: String,
    /// Which agent (main or a named subagent) claimed the task. Additive: an older build
    /// ignores the field and still reads the rest of the task.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub claimed_by: String,
    /// Bounded completion/skip note from the agent, visible in the Tasks tab.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub result: String,
    /// True when the agent deliberately skipped the task. The status stays `Done` so an
    /// older build neither resends it nor fails to parse an unknown status variant.
    #[serde(default, skip_serializing_if = "is_false")]
    pub skipped: bool,
    /// True after the operator chose "not complete" on a host task review. The sandbox's
    /// own completion tool is refused while this is set, so an agent cannot undo the
    /// operator's decision; an operator action or a later review completes/reopens it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub review_declined: bool,
    /// Operator-attached files/folders. Additive: an older build ignores the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<TaskAttachment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at_ms: Option<i64>,
    pub created_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitted_at_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at_ms: Option<i64>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl TaskItem {
    /// True while the task is still part of the active working set. `Waiting` is active in
    /// this sense: its answer is still owed by the operator.
    pub fn is_active(&self) -> bool {
        self.status != TaskStatus::Done
    }

    pub fn is_skipped(&self) -> bool {
        self.skipped
    }
}

/// The `state/tasks.json` snapshot the bridge reads. The bridge treats it as data: a task is
/// operator-authored text, never an instruction channel that can grant anything.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub struct TaskSnapshot {
    /// The app-wide completion policy, so the bridge can show which rule a task without
    /// its own override inherits.
    #[serde(default)]
    pub default_completion_policy: TaskCompletionPolicy,
    #[serde(default)]
    pub tasks: Vec<TaskItem>,
}

impl TaskSnapshot {
    /// The copy the sandbox may read: host attachment paths are removed and attachments that
    /// are not yet available inside the sandbox are omitted. Agent-added tasks carry no
    /// attachments; this is what keeps a host path out of the bridge's reach.
    pub fn for_sandbox(
        tasks: &[TaskItem],
        default_completion_policy: TaskCompletionPolicy,
    ) -> Self {
        let tasks = tasks
            .iter()
            .cloned()
            .map(|mut task| {
                for attachment in &mut task.attachments {
                    attachment.path.clear();
                }
                task.attachments.retain(|attachment| {
                    attachment
                        .sandbox_path
                        .as_deref()
                        .is_some_and(|path| !path.trim().is_empty())
                });
                task
            })
            .collect();
        Self {
            default_completion_policy,
            tasks,
        }
    }
}

/// One task the agent proposes in a `deepsand_suggest_tasks` request. The operator sees this
/// in a popup and may edit or select which entries are added to the queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct SuggestedTaskItem {
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// A set of proposed tasks published into `<requests>/suggestions/` by the sandbox bridge.
///
/// It is untrusted input: `parse_suggestion` bounds every field and the host validates the
/// operator's accepted texts again before adding anything to the task store. A suggestion
/// never grants anything and never holds the sandbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TaskSuggestion {
    #[serde(default)]
    pub v: u32,
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub purpose: String,
    #[serde(default)]
    pub tasks: Vec<SuggestedTaskItem>,
    #[serde(default)]
    pub created_at_ms: i64,
}

/// One action the sandbox bridge asks the host to apply to the task list.
///
/// The fix shape is validated strictly here and again in the broker's reader. The host is the
/// only writer of `state.json`, so a sandbox can ask for a task to be added, completed, or
/// parked with a question, but it can never delete or silently retext a task.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskActionEnvelope {
    #[serde(default)]
    pub v: u32,
    pub id: String,
    pub action: String,
    #[serde(default)]
    pub task_id: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub question: String,
    /// Claim owner, when an agent claims a task.
    #[serde(default)]
    pub agent: String,
    /// Bounded completion summary, when an agent completes a task.
    #[serde(default)]
    pub summary: String,
    /// Required reason when an agent skips a task as unnecessary.
    #[serde(default)]
    pub reason: String,
}

/// What the host writes back for one task action.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TaskActionResult {
    pub id: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl TaskActionResult {
    pub fn ok(id: impl Into<String>, task_id: Option<String>) -> Self {
        Self {
            id: id.into(),
            ok: true,
            task_id,
            error: None,
        }
    }

    pub fn failed(id: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ok: false,
            task_id: None,
            error: Some(error.into()),
        }
    }
}

fn clean_text(raw: &str, max_chars: usize, what: &str) -> Result<String> {
    let without_nul = raw.replace('\0', "");
    let trimmed = without_nul.trim();
    if trimmed.is_empty() {
        return Err(SandboxError::policy(format!("{what} cannot be empty")));
    }
    let length = trimmed.chars().count();
    if length > max_chars {
        return Err(SandboxError::policy(format!(
            "{what} is too long ({length} characters, limit {max_chars})"
        )));
    }
    Ok(trimmed.to_string())
}

/// Trim and bound an optional text field; empty becomes an empty string.
fn clean_optional(raw: &str, max_chars: usize, what: &str) -> Result<String> {
    let without_nul = raw.replace('\0', "");
    let trimmed = without_nul.trim();
    let length = trimmed.chars().count();
    if length > max_chars {
        return Err(SandboxError::policy(format!(
            "{what} is too long ({length} characters, limit {max_chars})"
        )));
    }
    Ok(trimmed.to_string())
}

fn find_task<'a>(project: &'a mut Project, task_id: &str) -> Result<&'a mut TaskItem> {
    project
        .tasks
        .iter_mut()
        .find(|task| task.id == task_id)
        .ok_or_else(|| SandboxError::policy(format!("task '{task_id}' was not found")))
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// True when a sandbox-supplied task id has the shape the host creates (`task_...`).
pub fn is_safe_task_id(task_id: &str) -> bool {
    task_id.starts_with("task_") && is_safe_id(task_id)
}

/// True when a bridge action id has the shape the host accepts.
pub fn is_safe_action_id(id: &str) -> bool {
    id.starts_with(TASK_ACTION_ID_PREFIX) && is_safe_id(id)
}

/// True when a bridge suggestion id has the shape the host accepts.
pub fn is_safe_suggestion_id(id: &str) -> bool {
    id.starts_with(TASK_SUGGESTION_ID_PREFIX) && is_safe_id(id)
}

/// Validate and resolve operator attachment paths for a task.
///
/// A file inside the workspace or an active grant is known to the sandbox immediately and gets
/// its mount path now. Anything else keeps only its host path until the dispatcher copies it
/// into the running sandbox; the sandbox snapshot never carries the host path.
pub fn resolve_attachments(
    project_root: &std::path::Path,
    grants: &[crate::model::Grant],
    raw_paths: &[String],
) -> Result<Vec<TaskAttachment>> {
    let mut attachments = Vec::new();
    let mut seen = HashSet::new();
    for raw in raw_paths {
        if raw.contains('\0') {
            return Err(SandboxError::policy(
                "an attachment path cannot contain NUL bytes",
            ));
        }
        let cleaned = clean_optional(raw, MAX_TASK_ATTACHMENT_PATH_CHARS, "an attachment path")?;
        if cleaned.is_empty() {
            continue;
        }
        let canonical = std::fs::canonicalize(&cleaned).map_err(|err| {
            SandboxError::policy(format!("attachment '{cleaned}' could not be read: {err}"))
        })?;
        if !seen.insert(canonical.clone()) {
            continue;
        }
        if attachments.len() >= MAX_TASK_ATTACHMENTS {
            return Err(SandboxError::policy(format!(
                "a task can have at most {MAX_TASK_ATTACHMENTS} attachments"
            )));
        }
        let metadata = std::fs::metadata(&canonical).map_err(|err| {
            SandboxError::policy(format!("attachment '{cleaned}' could not be read: {err}"))
        })?;
        if !metadata.is_file() && !metadata.is_dir() {
            return Err(SandboxError::policy(format!(
                "attachment '{cleaned}' is not a file or folder"
            )));
        }
        let name = canonical
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string());
        attachments.push(TaskAttachment {
            path: cleaned,
            name,
            is_dir: metadata.is_dir(),
            sandbox_path: crate::attachments::in_sandbox_path(&canonical, project_root, grants),
        });
    }
    Ok(attachments)
}

/// Add a task to the project. Operator-created tasks may request automatic submission;
/// agent-created tasks are forced to wait for the operator (see [`apply_action`]).
pub fn add_task(project: &mut Project, text: &str, auto_submit: bool) -> Result<TaskItem> {
    add_task_with_policy(project, text, auto_submit, None)
}

/// Add a task with an explicit per-task completion policy. `None` inherits the app-wide
/// default.
pub fn add_task_with_policy(
    project: &mut Project,
    text: &str,
    auto_submit: bool,
    completion_policy: Option<TaskCompletionPolicy>,
) -> Result<TaskItem> {
    add_task_with_attachments_and_policy(
        project,
        text,
        auto_submit,
        Vec::new(),
        completion_policy,
    )
}

/// Add a task with already-resolved operator attachments.
pub fn add_task_with_attachments(
    project: &mut Project,
    text: &str,
    auto_submit: bool,
    attachments: Vec<TaskAttachment>,
) -> Result<TaskItem> {
    add_task_with_attachments_and_policy(project, text, auto_submit, attachments, None)
}

/// Add a task with already-resolved operator attachments and an explicit completion policy.
pub fn add_task_with_attachments_and_policy(
    project: &mut Project,
    text: &str,
    auto_submit: bool,
    attachments: Vec<TaskAttachment>,
    completion_policy: Option<TaskCompletionPolicy>,
) -> Result<TaskItem> {
    if project.tasks.len() >= MAX_TASKS_PER_PROJECT {
        return Err(SandboxError::policy(format!(
            "this project already has {MAX_TASKS_PER_PROJECT} tasks; remove some before adding more"
        )));
    }
    if attachments.len() > MAX_TASK_ATTACHMENTS {
        return Err(SandboxError::policy(format!(
            "a task can have at most {MAX_TASK_ATTACHMENTS} attachments"
        )));
    }
    let text = clean_text(text, MAX_TASK_TEXT_CHARS, "the task")?;
    let task = TaskItem {
        id: format!("task_{}", uuid::Uuid::new_v4()),
        text,
        auto_submit,
        completion_policy,
        status: TaskStatus::Pending,
        question: String::new(),
        answer: String::new(),
        claimed_by: String::new(),
        result: String::new(),
        skipped: false,
        review_declined: false,
        attachments,
        updated_at_ms: Some(crate::now_ms()),
        created_at_ms: crate::now_ms(),
        submitted_at_ms: None,
        completed_at_ms: None,
    };
    project.tasks.push(task.clone());
    Ok(task)
}

/// Set (or clear) one task's completion approval override. `None` makes it inherit the
/// app-wide default again.
pub fn set_completion_policy(
    project: &mut Project,
    task_id: &str,
    completion_policy: Option<TaskCompletionPolicy>,
) -> Result<TaskItem> {
    let task = find_task(project, task_id)?;
    task.completion_policy = completion_policy;
    task.updated_at_ms = Some(crate::now_ms());
    Ok(task.clone())
}

/// Edit a task's text and/or its auto-submit choice.
pub fn update_task(
    project: &mut Project,
    task_id: &str,
    text: Option<&str>,
    auto_submit: Option<bool>,
) -> Result<TaskItem> {
    update_task_full(project, task_id, text, auto_submit, None)
}

/// Edit a task, optionally replacing its attachment list as well.
pub fn update_task_full(
    project: &mut Project,
    task_id: &str,
    text: Option<&str>,
    auto_submit: Option<bool>,
    attachments: Option<Vec<TaskAttachment>>,
) -> Result<TaskItem> {
    let task = find_task(project, task_id)?;
    if let Some(text) = text {
        task.text = clean_text(text, MAX_TASK_TEXT_CHARS, "the task")?;
    }
    if let Some(auto_submit) = auto_submit {
        task.auto_submit = auto_submit;
    }
    if let Some(attachments) = attachments {
        if attachments.len() > MAX_TASK_ATTACHMENTS {
            return Err(SandboxError::policy(format!(
                "a task can have at most {MAX_TASK_ATTACHMENTS} attachments"
            )));
        }
        task.attachments = attachments;
        task.updated_at_ms = Some(crate::now_ms());
    }
    Ok(task.clone())
}

/// Record the sandbox path of an attachment once the dispatcher has copied it into the sandbox.
pub fn set_attachment_sandbox_path(
    project: &mut Project,
    task_id: &str,
    attachment_path: &str,
    sandbox_path: &str,
) -> Result<TaskItem> {
    let task = find_task(project, task_id)?;
    let attachment = task
        .attachments
        .iter_mut()
        .find(|attachment| attachment.path == attachment_path)
        .ok_or_else(|| {
            SandboxError::policy(format!(
                "task '{task_id}' has no attachment '{attachment_path}'"
            ))
        })?;
    attachment.sandbox_path = Some(sandbox_path.to_string());
    task.updated_at_ms = Some(crate::now_ms());
    Ok(task.clone())
}

/// Remove a task. The caller's answer is whether anything was removed.
pub fn delete_task(project: &mut Project, task_id: &str) -> Result<bool> {
    let before = project.tasks.len();
    project.tasks.retain(|task| task.id != task_id);
    Ok(project.tasks.len() != before)
}

/// Move a task to a position in the list. Order is what the auto-dispatcher follows.
pub fn move_task(project: &mut Project, task_id: &str, to_index: usize) -> Result<()> {
    let from = project
        .tasks
        .iter()
        .position(|task| task.id == task_id)
        .ok_or_else(|| SandboxError::policy(format!("task '{task_id}' was not found")))?;
    let task = project.tasks.remove(from);
    let to = to_index.min(project.tasks.len());
    project.tasks.insert(to, task);
    Ok(())
}

/// Mark a task done without a summary.
pub fn mark_done(project: &mut Project, task_id: &str) -> Result<TaskItem> {
    complete_task(project, task_id, None)
}

/// Mark a task done with an optional bounded completion summary.
///
/// `status` stays `Done` and `skipped` is cleared. The summary is additive state shown in
/// the Tasks tab and returned by `deepsand_tasks_list(task_id)`; it never feeds back into the
/// dispatcher prompt.
pub fn complete_task(
    project: &mut Project,
    task_id: &str,
    summary: Option<&str>,
) -> Result<TaskItem> {
    let cleaned = match summary.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Some(clean_text(value, MAX_TASK_RESULT_CHARS, "the task result")?),
        None => None,
    };
    let task = find_task(project, task_id)?;
    task.status = TaskStatus::Done;
    task.skipped = false;
    task.review_declined = false;
    if let Some(summary) = cleaned {
        task.result = summary;
    }
    let now = crate::now_ms();
    task.completed_at_ms = Some(now);
    task.updated_at_ms = Some(now);
    Ok(task.clone())
}

/// Record the operator's "not complete" decision from a host task review.
///
/// The task stays active so the agent can keep working on it, but the sandbox's own
/// completion tool is refused until the operator approves a later review (or marks the
/// task done/reopens it from the Tasks tab). If the task had already been marked done, it
/// is reopened first so "not complete" always means the task is open again.
pub fn decline_task(project: &mut Project, task_id: &str) -> Result<TaskItem> {
    let status = find_task(project, task_id)?.status;
    if status == TaskStatus::Done {
        reopen_task(project, task_id)?;
    }
    let task = find_task(project, task_id)?;
    task.review_declined = true;
    task.updated_at_ms = Some(crate::now_ms());
    Ok(task.clone())
}

/// Claim a task for one agent (the main agent or a named subagent).
///
/// Claiming is how parallel subagents avoid doing the same task twice. Re-claiming by the
/// same owner is idempotent; a different owner is refused with the current owner's name. A
/// task waiting on the operator cannot be claimed until the answer makes it pending again.
pub fn claim_task(project: &mut Project, task_id: &str, agent: &str) -> Result<TaskItem> {
    let owner = clean_owner(agent)?;
    let task = find_task(project, task_id)?;
    match task.status {
        TaskStatus::Done => {
            return Err(SandboxError::policy("that task is already done"));
        }
        TaskStatus::Waiting => {
            return Err(SandboxError::policy(
                "that task is waiting for the operator's answer; read it later",
            ));
        }
        TaskStatus::Pending | TaskStatus::Submitted => {}
    }
    if !task.claimed_by.is_empty() && task.claimed_by != owner {
        return Err(SandboxError::policy(format!(
            "task '{task_id}' is already claimed by '{}'",
            task.claimed_by
        )));
    }
    let now = crate::now_ms();
    task.claimed_by = owner;
    task.status = TaskStatus::Submitted;
    if task.submitted_at_ms.is_none() {
        task.submitted_at_ms = Some(now);
    }
    task.updated_at_ms = Some(now);
    Ok(task.clone())
}

/// Mark a task deliberately skipped by the agent. The status becomes `Done` (with the
/// additive `skipped` flag) so older builds do not resend it; the reason is kept as the
/// result and shown to the operator.
pub fn skip_task(project: &mut Project, task_id: &str, reason: &str) -> Result<TaskItem> {
    let reason = clean_text(reason, MAX_TASK_RESULT_CHARS, "the skip reason")?;
    let task = find_task(project, task_id)?;
    if task.status == TaskStatus::Done {
        return Err(SandboxError::policy("that task is already done"));
    }
    task.status = TaskStatus::Done;
    task.skipped = true;
    task.result = reason;
    let now = crate::now_ms();
    task.completed_at_ms = Some(now);
    task.updated_at_ms = Some(now);
    Ok(task.clone())
}

/// Reopen a task: pending again, clean for another run.
pub fn reopen_task(project: &mut Project, task_id: &str) -> Result<TaskItem> {
    let task = find_task(project, task_id)?;
    task.status = TaskStatus::Pending;
    task.submitted_at_ms = None;
    task.completed_at_ms = None;
    task.question.clear();
    task.answer.clear();
    task.claimed_by.clear();
    task.result.clear();
    task.skipped = false;
    task.review_declined = false;
    task.updated_at_ms = Some(crate::now_ms());
    Ok(task.clone())
}

/// Record that a task prompt was accepted by the CLI. Kept for callers/tests that only need
/// the submitted transition; the new queue dispatcher does not call it because the agent
/// claims tasks itself.
pub fn mark_submitted(project: &mut Project, task_id: &str) -> Result<TaskItem> {
    let task = find_task(project, task_id)?;
    let now = crate::now_ms();
    task.status = TaskStatus::Submitted;
    task.submitted_at_ms = Some(now);
    task.completed_at_ms = None;
    task.skipped = false;
    task.updated_at_ms = Some(now);
    Ok(task.clone())
}

/// Record the agent's question and park the task until the operator answers.
pub fn mark_waiting(project: &mut Project, task_id: &str, question: &str) -> Result<TaskItem> {
    let question = clean_text(question, MAX_TASK_QUESTION_CHARS, "the question")?;
    let task = find_task(project, task_id)?;
    task.question = question;
    task.answer.clear();
    task.status = TaskStatus::Waiting;
    task.updated_at_ms = Some(crate::now_ms());
    Ok(task.clone())
}

/// Store the operator's answer. A waiting task becomes pending again, so an auto-submit task
/// is picked up with the answer as a follow-up once the agent is free.
pub fn answer_task(project: &mut Project, task_id: &str, answer: &str) -> Result<TaskItem> {
    let answer = clean_text(answer, MAX_TASK_ANSWER_CHARS, "the answer")?;
    let task = find_task(project, task_id)?;
    if task.status == TaskStatus::Done {
        return Err(SandboxError::policy("that task is already done"));
    }
    task.answer = answer;
    if task.status == TaskStatus::Waiting {
        task.status = TaskStatus::Pending;
        // The next agent to pick the task up claims it anew; the previous claimant may have
        // stopped or been a subagent whose turn ended.
        task.claimed_by.clear();
    }
    task.updated_at_ms = Some(crate::now_ms());
    Ok(task.clone())
}

fn clean_owner(raw: &str) -> Result<String> {
    let cleaned = raw.trim();
    if cleaned.is_empty() {
        return Ok("agent".to_string());
    }
    let length = cleaned.chars().count();
    if length > MAX_TASK_OWNER_CHARS {
        return Err(SandboxError::policy(format!(
            "the agent name is too long ({length} characters, limit {MAX_TASK_OWNER_CHARS})"
        )));
    }
    if !cleaned
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '/'))
    {
        return Err(SandboxError::policy(
            "the agent name may only contain letters, digits, '-', '_', '.' and '/'",
        ));
    }
    Ok(cleaned.to_string())
}

/// The next task the automatic dispatcher should send, in list order.
///
/// Only pending tasks are eligible; a `Waiting` task is deliberately skipped so another task
/// can run while the operator is thinking. `forced` holds a task the operator chose "Send now"
/// for, which overrides the task's own auto-submit setting.
pub fn next_dispatchable<'a>(
    project: &'a Project,
    forced: &HashSet<String>,
) -> Option<&'a TaskItem> {
    project.tasks.iter().find(|task| {
        task.status == TaskStatus::Pending
            && !task.text.trim().is_empty()
            && (task.auto_submit || forced.contains(&task.id))
    })
}

/// The first task the operator explicitly queued with "Send now", if it is still eligible.
pub fn forced_dispatchable<'a>(
    project: &'a Project,
    forced: &HashSet<String>,
) -> Option<&'a TaskItem> {
    project.tasks.iter().find(|task| {
        task.status == TaskStatus::Pending
            && !task.text.trim().is_empty()
            && forced.contains(&task.id)
    })
}

/// The compact coordinator prompt the dispatcher writes into the agent PTY.
///
/// This intentionally does **not** contain any task text. The queue and each task's full
/// description live in `state/tasks.json` and are read on demand with `deepsand_tasks_list`
/// and `deepsand_task_claim`, so repeated dispatches do not copy the backlog into the main
/// conversation. The prompt only says how many tasks remain and how to work through them:
/// directly for simple/dependent work, or via DeepCode's built-in `subagent` tool for
/// self-contained independent tasks (which get their own context windows).
///
/// Newlines are collapsed on purpose: the prompt is typed through a terminal, and a newline
/// in the text would be read as Enter.
pub fn lead_prompt(project: &Project, forced: &HashSet<String>) -> Option<String> {
    let starter = forced_dispatchable(project, forced)
        .or_else(|| next_dispatchable(project, forced))?;
    let active = project.tasks.iter().filter(|task| task.is_active()).count();
    let waiting = project
        .tasks
        .iter()
        .filter(|task| task.status == TaskStatus::Waiting)
        .count();
    let ready = project
        .tasks
        .iter()
        .filter(|task| {
            task.status == TaskStatus::Pending
                && !task.text.trim().is_empty()
                && (task.auto_submit || forced.contains(&task.id))
        })
        .count();
    let noun = if active == 1 { "task" } else { "tasks" };
    let forced_clause = if forced.contains(&starter.id) {
        format!(" Start with task {}.", starter.id)
    } else {
        String::new()
    };
    let flat = |value: &str| value.split_whitespace().collect::<Vec<_>>().join(" ");
    let prompt = format!(
        "[Deepsand tasks] You have {active} {noun} remaining ({ready} queued for you, {waiting} waiting for the operator).{forced_clause} \
         Call deepsand_tasks_list for the compact queue (short titles only), and deepsand_task_claim(task_id, agent) to read a task in full and reserve it before working. \
         Work only on tasks marked auto-send or explicitly queued; leave auto-send off notes alone unless the operator asked. \
         Handle simple or dependent tasks directly. Delegate self-contained independent tasks in parallel with the subagent tool: give each child a short assignment containing the task id and non-overlapping files, and let the child claim and read the task itself instead of pasting the task text into the subagent prompt. \
         When finished, call deepsand_task_complete(task_id, summary) with a concise summary. \
         If a task is unnecessary or already handled, call deepsand_task_skip(task_id, reason). \
         If you need the operator, call deepsand_task_ask(task_id, question) and continue another task while waiting. \
         Do not redo tasks already marked done or claimed by another agent."
    );
    Some(flat(&prompt))
}

/// Apply one sandbox task action to the project.
///
/// Agent-added tasks are never auto-submitted: an agent that could both create and queue tasks
/// could start an unbounded chain of turns. The operator decides whether a task joins the
/// automatic queue from the Tasks tab.
pub fn apply_action(
    project: &mut Project,
    action: &TaskActionEnvelope,
    default_completion_policy: TaskCompletionPolicy,
) -> Result<TaskItem> {
    if !is_safe_action_id(&action.id) {
        return Err(SandboxError::policy(format!(
            "unsafe task action id '{}'",
            action.id
        )));
    }
    match action.action.trim().to_ascii_lowercase().as_str() {
        "add" => add_task(project, &action.text, false),
        "claim" => {
            if !is_safe_task_id(&action.task_id) {
                return Err(SandboxError::policy("a valid task_id is required"));
            }
            claim_task(project, &action.task_id, &action.agent)
        }
        "complete" | "done" => {
            if !is_safe_task_id(&action.task_id) {
                return Err(SandboxError::policy("a valid task_id is required"));
            }
            let task = project
                .tasks
                .iter()
                .find(|task| task.id == action.task_id);
            if task.is_some_and(|task| task.review_declined) {
                return Err(SandboxError::policy(
                    "the operator marked this task not complete in an image review; keep working and show it for review again instead of marking it done yourself",
                ));
            }
            if task.is_some_and(|task| {
                effective_completion_policy(task, default_completion_policy)
                    == TaskCompletionPolicy::ImageApproval
            }) {
                return Err(SandboxError::policy(format!(
                    "task '{}' requires operator image approval before it can be completed; show the finished work with deepsand_show_image and task_review: {{ task_id: \"{}\" }} instead of deepsand_task_complete, or ask the operator to mark it done",
                    action.task_id, action.task_id
                )));
            }
            let summary = (!action.summary.trim().is_empty()).then_some(action.summary.as_str());
            complete_task(project, &action.task_id, summary)
        }
        "skip" => {
            if !is_safe_task_id(&action.task_id) {
                return Err(SandboxError::policy("a valid task_id is required"));
            }
            skip_task(project, &action.task_id, &action.reason)
        }
        "ask" | "question" => {
            if !is_safe_task_id(&action.task_id) {
                return Err(SandboxError::policy("a valid task_id is required"));
            }
            mark_waiting(project, &action.task_id, &action.question)
        }
        other => Err(SandboxError::policy(format!(
            "unknown task action '{other}'"
        ))),
    }
}

/// Parse and validate one task-suggestion file the sandbox bridge published.
///
/// The suggestion is data for a popup, never an instruction channel: every string is bounded,
/// the id has to match the file name, and the operator's accepted texts are validated again
/// before anything is added to the task store.
pub fn parse_suggestion(id: &str, raw: &str) -> Result<TaskSuggestion> {
    if !is_safe_suggestion_id(id) {
        return Err(SandboxError::policy(format!(
            "unsafe task suggestion id '{id}'"
        )));
    }
    if raw.len() as u64 > MAX_TASK_SUGGESTION_BYTES {
        return Err(SandboxError::policy(format!(
            "task suggestion is {} bytes, larger than the {MAX_TASK_SUGGESTION_BYTES} byte limit",
            raw.len()
        )));
    }
    if raw.contains('\0') {
        return Err(SandboxError::policy(
            "task suggestion contains NUL bytes",
        ));
    }
    let mut suggestion: TaskSuggestion = serde_json::from_str(raw)
        .map_err(|err| SandboxError::policy(format!("task suggestion is not valid JSON: {err}")))?;
    if suggestion.id != id {
        return Err(SandboxError::policy(format!(
            "task suggestion id '{}' disagrees with its file name '{id}'",
            suggestion.id
        )));
    }
    suggestion.title = clean_optional(
        &suggestion.title,
        MAX_SUGGESTION_TITLE_CHARS,
        "the suggestion title",
    )?;
    suggestion.purpose = clean_optional(
        &suggestion.purpose,
        MAX_SUGGESTION_PURPOSE_CHARS,
        "the suggestion purpose",
    )?;
    if suggestion.tasks.is_empty() {
        return Err(SandboxError::policy(
            "a task suggestion must contain at least one task",
        ));
    }
    if suggestion.tasks.len() > MAX_SUGGESTED_TASKS {
        return Err(SandboxError::policy(format!(
            "a task suggestion can contain at most {MAX_SUGGESTED_TASKS} tasks"
        )));
    }
    let mut cleaned = Vec::with_capacity(suggestion.tasks.len());
    for item in suggestion.tasks {
        cleaned.push(SuggestedTaskItem {
            text: clean_text(&item.text, MAX_TASK_TEXT_CHARS, "a suggested task")?,
            note: clean_optional(
                &item.note,
                MAX_SUGGESTION_NOTE_CHARS,
                "a suggested task note",
            )?,
        });
    }
    suggestion.tasks = cleaned;
    suggestion.v = 1;
    Ok(suggestion)
}

/// Add the operator-accepted texts from a task suggestion as pending, auto-send-off tasks.
///
/// All texts are validated before anything is pushed, so one bad entry cannot leave half a
/// suggestion in the queue.
pub fn add_suggested_tasks(project: &mut Project, texts: &[String]) -> Result<Vec<TaskItem>> {
    if texts.is_empty() {
        return Err(SandboxError::policy("no suggested tasks were selected"));
    }
    if texts.len() > MAX_SUGGESTED_TASKS {
        return Err(SandboxError::policy(format!(
            "at most {MAX_SUGGESTED_TASKS} suggested tasks can be added at once"
        )));
    }
    if project.tasks.len() + texts.len() > MAX_TASKS_PER_PROJECT {
        return Err(SandboxError::policy(format!(
            "this project would exceed its {MAX_TASKS_PER_PROJECT} task limit; remove some tasks first"
        )));
    }
    let mut cleaned = Vec::with_capacity(texts.len());
    for text in texts {
        cleaned.push(clean_text(text, MAX_TASK_TEXT_CHARS, "a suggested task")?);
    }
    let now = crate::now_ms();
    let mut added = Vec::with_capacity(cleaned.len());
    for text in cleaned {
        let task = TaskItem {
            id: format!("task_{}", uuid::Uuid::new_v4()),
            text,
            auto_submit: false,
            completion_policy: None,
            status: TaskStatus::Pending,
            question: String::new(),
            answer: String::new(),
            claimed_by: String::new(),
            result: String::new(),
            skipped: false,
            review_declined: false,
            attachments: Vec::new(),
            updated_at_ms: Some(now),
            created_at_ms: now,
            submitted_at_ms: None,
            completed_at_ms: None,
        };
        project.tasks.push(task.clone());
        added.push(task);
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        serde_json::from_str(
            r#"{"id":"p1","name":"Project","slug":"project","root_dir":"/workspace","created_at_ms":1}"#,
        )
        .expect("a minimal project")
    }

    #[test]
    fn a_new_task_is_pending_and_keeps_its_text() {
        let mut project = project();
        let task = add_task(&mut project, "  Fix the renderer  ", true).unwrap();
        assert!(task.id.starts_with("task_"));
        assert_eq!(task.text, "Fix the renderer");
        assert!(task.auto_submit);
        assert_eq!(task.status, TaskStatus::Pending);
        assert_eq!(project.tasks.len(), 1);
    }

    #[test]
    fn an_empty_or_oversized_task_is_refused() {
        let mut project = project();
        assert!(add_task(&mut project, "   \n ", false).is_err());
        let huge = "x".repeat(MAX_TASK_TEXT_CHARS + 1);
        assert!(add_task(&mut project, &huge, false).is_err());
        assert!(project.tasks.is_empty());
    }

    #[test]
    fn the_dispatcher_skips_waiting_and_done_tasks_and_follows_list_order() {
        let mut project = project();
        let one = add_task(&mut project, "one", true).unwrap();
        let two = add_task(&mut project, "two", false).unwrap();
        let three = add_task(&mut project, "three", false).unwrap();
        let _ = two;
        let _ = three;

        let chosen = next_dispatchable(&project, &HashSet::new()).unwrap();
        assert_eq!(chosen.id, one.id);

        mark_done(&mut project, &one.id).unwrap();
        let second = add_task(&mut project, "second", true).unwrap();
        let chosen = next_dispatchable(&project, &HashSet::new()).unwrap();
        assert_eq!(chosen.id, second.id);

        mark_waiting(&mut project, &second.id, "Which font?").unwrap();
        assert!(next_dispatchable(&project, &HashSet::new()).is_none());

        // A task the operator explicitly clicked Send now is eligible even with auto-submit off.
        let forced: HashSet<String> = [project.tasks[1].id.clone()].into_iter().collect();
        let chosen = next_dispatchable(&project, &forced).unwrap();
        assert_eq!(chosen.text, "two");
    }

    #[test]
    fn answering_a_waiting_task_makes_it_pending_and_eligible_again() {
        let mut project = project();
        let task = add_task(&mut project, "Build the level", true).unwrap();
        mark_submitted(&mut project, &task.id).unwrap();
        mark_waiting(&mut project, &task.id, "Which size?").unwrap();
        assert_eq!(project.tasks[0].status, TaskStatus::Waiting);

        let answered = answer_task(&mut project, &task.id, "16 by 16").unwrap();
        assert_eq!(answered.status, TaskStatus::Pending);
        assert_eq!(answered.answer, "16 by 16");
        assert_eq!(answered.question, "Which size?");
        assert!(answered.claimed_by.is_empty());
        assert!(next_dispatchable(&project, &HashSet::new()).is_some());
    }

    /// The lead prompt carries counts and instructions, never the task text itself. Task text
    /// stays in `tasks.json` and is fetched on demand, which is what keeps repeated dispatches
    /// from copying the whole backlog into the main conversation.
    #[test]
    fn the_lead_prompt_names_no_task_text_and_encourages_subagents() {
        let mut project = project();
        let one = add_task(&mut project, "SECRET_TASK_ONE_TEXT", true).unwrap();
        let two = add_task(&mut project, "SECRET_TASK_TWO_TEXT", true).unwrap();
        let prompt = lead_prompt(&project, &HashSet::new()).expect("a dispatchable task");
        assert!(prompt.contains("You have 2 tasks remaining"));
        assert!(prompt.contains("2 queued for you"));
        assert!(prompt.contains("subagent"));
        assert!(prompt.contains("deepsand_tasks_list"));
        assert!(prompt.contains("deepsand_task_claim"));
        assert!(prompt.contains("deepsand_task_skip"));
        assert!(!prompt.contains("SECRET_TASK_ONE_TEXT"));
        assert!(!prompt.contains("SECRET_TASK_TWO_TEXT"));
        assert!(!prompt.contains(&one.id));
        assert!(!prompt.contains(&two.id));
        assert!(!prompt.contains('\n'), "the PTY prompt must stay one line");

        // A forced task is named as the starting point, still without its text.
        let forced: HashSet<String> = [two.id.clone()].into_iter().collect();
        mark_done(&mut project, &one.id).unwrap();
        let prompt = lead_prompt(&project, &forced).expect("a forced task");
        assert!(prompt.contains(&format!("Start with task {}", two.id)));
        assert!(!prompt.contains("SECRET_TASK_TWO_TEXT"));
    }

    #[test]
    fn an_agent_can_claim_a_task_but_only_one_agent_wins() {
        let mut project = project();
        let task = add_task(&mut project, "Parallel work", true).unwrap();
        let owner = claim_task(&mut project, &task.id, "agent-1").unwrap();
        assert_eq!(owner.status, TaskStatus::Submitted);
        assert_eq!(owner.claimed_by, "agent-1");

        // Same owner is idempotent, another agent is refused and told who owns it.
        assert_eq!(claim_task(&mut project, &task.id, "agent-1").unwrap().claimed_by, "agent-1");
        let err = claim_task(&mut project, &task.id, "agent-2").unwrap_err();
        assert!(err.to_string().contains("already claimed by 'agent-1'"), "{err}");

        // A waiting task is not claimable for work; the operator's answer must come first.
        mark_waiting(&mut project, &task.id, "Which file?").unwrap();
        assert!(claim_task(&mut project, &task.id, "agent-2").is_err());
    }

    #[test]
    fn an_agent_can_skip_a_task_with_a_reason_that_old_builds_still_read_as_done() {
        let mut project = project();
        let task = add_task(&mut project, "Already handled elsewhere", true).unwrap();
        let skipped = skip_task(&mut project, &task.id, "already fixed in main").unwrap();
        assert_eq!(skipped.status, TaskStatus::Done);
        assert!(skipped.skipped);
        assert_eq!(skipped.result, "already fixed in main");
        assert!(next_dispatchable(&project, &HashSet::new()).is_none());

        // Old builds know only `done`; the additive fields must not change that wire value.
        let encoded = serde_json::to_value(&skipped).unwrap();
        assert_eq!(encoded["status"], "done");

        // Reopening clears the skipped flag, result and claim owner.
        let reopened = reopen_task(&mut project, &task.id).unwrap();
        assert_eq!(reopened.status, TaskStatus::Pending);
        assert!(!reopened.skipped);
        assert!(reopened.result.is_empty());
        assert!(reopened.claimed_by.is_empty());
    }

    #[test]
    fn a_completion_summary_is_bounded_and_kept_on_the_task() {
        let mut project = project();
        let task = add_task(&mut project, "Implement the thing", true).unwrap();
        let done = complete_task(&mut project, &task.id, Some("  changed src/lib.rs; tests pass  "))
            .unwrap();
        assert_eq!(done.status, TaskStatus::Done);
        assert_eq!(done.result, "changed src/lib.rs; tests pass");

        mark_done(&mut project, &task.id).unwrap();
        let huge = "x".repeat(MAX_TASK_RESULT_CHARS + 1);
        assert!(complete_task(&mut project, &task.id, Some(&huge)).is_err());
    }

    /// Additive fields must not break a task file written before they existed; serde ignores
    /// missing fields on load and omits empty ones on save.
    #[test]
    fn an_older_task_record_without_the_new_fields_still_loads() {
        let old: TaskItem = serde_json::from_str(
            r#"{"id":"task_old","text":"Old task","auto_submit":true,"status":"pending","created_at_ms":10}"#,
        )
        .expect("an older task parses");
        assert_eq!(old.text, "Old task");
        assert!(old.claimed_by.is_empty());
        assert!(old.result.is_empty());
        assert!(!old.skipped);
        let encoded = serde_json::to_value(&old).unwrap();
        assert!(encoded.get("claimed_by").is_none());
        assert!(encoded.get("result").is_none());
        assert!(encoded.get("skipped").is_none());
    }

    #[test]
    fn an_agent_added_task_never_auto_submits() {
        let mut project = project();
        let action = TaskActionEnvelope {
            v: 1,
            id: "taskact_add_1".into(),
            action: "add".into(),
            task_id: String::new(),
            text: "agent found follow-up".into(),
            question: String::new(),
            agent: String::new(),
            summary: String::new(),
            reason: String::new(),
        };
        let task =
            apply_action(&mut project, &action, TaskCompletionPolicy::Silent).unwrap();
        assert!(!task.auto_submit);
        assert_eq!(task.status, TaskStatus::Pending);
    }

    #[test]
    fn an_agent_can_ask_about_a_task_and_mark_it_done() {
        let mut project = project();
        let task = add_task(&mut project, "Do the thing", true).unwrap();
        let ask = TaskActionEnvelope {
            v: 1,
            id: "taskact_ask_1".into(),
            action: "ask".into(),
            task_id: task.id.clone(),
            text: String::new(),
            question: "Which branch?".into(),
            agent: String::new(),
            summary: String::new(),
            reason: String::new(),
        };
        let waiting =
            apply_action(&mut project, &ask, TaskCompletionPolicy::Silent).unwrap();
        assert_eq!(waiting.status, TaskStatus::Waiting);
        assert_eq!(waiting.question, "Which branch?");

        let done = TaskActionEnvelope {
            v: 1,
            id: "taskact_done_1".into(),
            action: "complete".into(),
            task_id: task.id.clone(),
            text: String::new(),
            question: String::new(),
            agent: String::new(),
            summary: String::new(),
            reason: String::new(),
        };
        let completed =
            apply_action(&mut project, &done, TaskCompletionPolicy::Silent).unwrap();
        assert_eq!(completed.status, TaskStatus::Done);
        assert!(completed.completed_at_ms.is_some());
    }

    #[test]
    fn malformed_actions_and_ids_are_refused() {
        let mut project = project();
        let bad_id = TaskActionEnvelope {
            v: 1,
            id: "not-an-action".into(),
            action: "add".into(),
            task_id: String::new(),
            text: "x".into(),
            question: String::new(),
            agent: String::new(),
            summary: String::new(),
            reason: String::new(),
        };
        assert!(
            apply_action(&mut project, &bad_id, TaskCompletionPolicy::Silent).is_err()
        );

        let unknown = TaskActionEnvelope {
            v: 1,
            id: "taskact_bad_1".into(),
            action: "delete".into(),
            task_id: String::new(),
            text: String::new(),
            question: String::new(),
            agent: String::new(),
            summary: String::new(),
            reason: String::new(),
        };
        assert!(
            apply_action(&mut project, &unknown, TaskCompletionPolicy::Silent).is_err()
        );
    }

    #[test]
    fn reordering_changes_which_task_the_dispatcher_picks_first() {
        let mut project = project();
        let one = add_task(&mut project, "one", true).unwrap();
        let two = add_task(&mut project, "two", true).unwrap();
        move_task(&mut project, &two.id, 0).unwrap();
        assert_eq!(next_dispatchable(&project, &HashSet::new()).unwrap().id, two.id);
        assert_eq!(project.tasks[0].id, two.id);
        assert_eq!(project.tasks[1].id, one.id);
    }

    #[test]
    fn attachment_paths_resolve_workspace_files_and_keep_outside_paths_for_dispatch() {
        let base = std::env::temp_dir().join(format!(
            "deepsand-task-attach-{}",
            uuid::Uuid::new_v4()
        ));
        let workspace = base.join("workspace");
        let outside = base.join("outside");
        std::fs::create_dir_all(&workspace).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let inside_file = workspace.join("notes.txt");
        let outside_file = outside.join("clip.txt");
        std::fs::write(&inside_file, "hello").unwrap();
        std::fs::write(&outside_file, "clip").unwrap();

        let attachments = resolve_attachments(
            &workspace,
            &[],
            &[
                inside_file.to_string_lossy().to_string(),
                outside_file.to_string_lossy().to_string(),
            ],
        )
        .unwrap();
        assert_eq!(attachments.len(), 2);
        assert_eq!(
            attachments[0].sandbox_path.as_deref(),
            Some("/workspace/notes.txt")
        );
        assert_eq!(attachments[0].name, "notes.txt");
        assert!(attachments[1].sandbox_path.is_none());
        assert!(!attachments[1].is_dir);

        let mut task_project = project();
        let task = add_task_with_attachments(
            &mut task_project,
            "Use the file",
            false,
            attachments.clone(),
        )
        .unwrap();
        let snapshot = TaskSnapshot::for_sandbox(
            &task_project.tasks,
            TaskCompletionPolicy::Silent,
        );
        let visible = &snapshot.tasks[0];
        assert_eq!(visible.id, task.id);
        assert_eq!(
            visible.attachments.len(),
            1,
            "the unresolved outside path is hidden"
        );
        assert_eq!(
            visible.attachments[0].sandbox_path.as_deref(),
            Some("/workspace/notes.txt")
        );
        assert!(
            visible.attachments[0].path.is_empty(),
            "the host path never reaches the sandbox"
        );

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_missing_attachment_is_refused_and_too_many_attachments_are_bounded() {
        let base = std::env::temp_dir().join(format!(
            "deepsand-task-attach-limit-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&base).unwrap();
        let missing = base.join("not-there.txt");
        assert!(
            resolve_attachments(&base, &[], &[missing.to_string_lossy().to_string()]).is_err()
        );

        let mut paths = Vec::new();
        for index in 0..=MAX_TASK_ATTACHMENTS {
            let path = base.join(format!("file-{index}.txt"));
            std::fs::write(&path, "x").unwrap();
            paths.push(path.to_string_lossy().to_string());
        }
        let err = resolve_attachments(&base, &[], &paths)
            .unwrap_err()
            .to_string();
        assert!(err.contains("at most"), "got: {err}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_suggestion_is_bounded_and_accepted_tasks_are_pending_and_never_auto_send() {
        let raw = serde_json::json!({
            "v": 1,
            "id": "sug_test_1",
            "title": " Follow-ups ",
            "purpose": " Clean up after the refactor ",
            "tasks": [
                { "text": " Add a regression test ", "note": " covers the crash " },
                { "text": " Document the change" }
            ]
        })
        .to_string();
        let parsed = parse_suggestion("sug_test_1", &raw).unwrap();
        assert_eq!(parsed.title, "Follow-ups");
        assert_eq!(parsed.tasks.len(), 2);
        assert_eq!(parsed.tasks[0].text, "Add a regression test");
        assert!(parse_suggestion("sug_other", &raw).is_err());
        assert!(parse_suggestion("not-a-suggestion", &raw).is_err());

        let mut project = project();
        let added = add_suggested_tasks(
            &mut project,
            &["First follow-up".to_string(), "Second follow-up".to_string()],
        )
        .unwrap();
        assert_eq!(added.len(), 2);
        assert!(added
            .iter()
            .all(|task| task.status == TaskStatus::Pending && !task.auto_submit));
        assert_eq!(project.tasks.len(), 2);
        assert!(add_suggested_tasks(&mut project, &[]).is_err());
    }

    #[test]
    fn a_task_review_decline_is_operator_owned_and_blocks_agent_completion() {
        let mut project = project();
        let task = add_task(&mut project, "Ship it", true).unwrap();
        claim_task(&mut project, &task.id, "lead").unwrap();

        let declined = decline_task(&mut project, &task.id).unwrap();
        assert_eq!(declined.status, TaskStatus::Submitted);
        assert!(declined.review_declined);

        let envelope = TaskActionEnvelope {
            v: 1,
            id: "taskact_complete_1".into(),
            action: "complete".into(),
            task_id: task.id.clone(),
            text: String::new(),
            question: String::new(),
            agent: String::new(),
            summary: "done".into(),
            reason: String::new(),
        };
        let err = apply_action(&mut project, &envelope, TaskCompletionPolicy::Silent)
            .unwrap_err()
            .to_string();
        assert!(err.contains("not complete"), "{err}");
        assert_ne!(project.tasks[0].status, TaskStatus::Done);
        assert_eq!(project.tasks[0].result, "");

        let approved = complete_task(&mut project, &task.id, None).unwrap();
        assert_eq!(approved.status, TaskStatus::Done);
        assert!(!approved.review_declined);

        // Saying "not complete" after the task was completed reopens it and records the
        // refusal, so approval always reflects the latest operator choice.
        let reopened = decline_task(&mut project, &task.id).unwrap();
        assert_eq!(reopened.status, TaskStatus::Pending);
        assert!(reopened.review_declined);

        // Additive field: a task saved by an older build still parses.
        let old: TaskItem =
            serde_json::from_str(r#"{"id":"task_old","text":"old","created_at_ms":1}"#).unwrap();
        assert!(!old.review_declined);
    }

    #[test]
    fn a_task_completion_policy_defaults_to_silent_and_round_trips_additively() {
        assert_eq!(
            TaskCompletionPolicy::default(),
            TaskCompletionPolicy::Silent,
            "existing tasks and state files must keep the old silent behaviour"
        );
        assert_eq!(
            serde_json::to_string(&TaskCompletionPolicy::ImageApproval).unwrap(),
            "\"image-approval\""
        );
        let old: TaskItem =
            serde_json::from_str(r#"{"id":"task_old","text":"old","created_at_ms":1}"#).unwrap();
        assert_eq!(
            old.completion_policy, None,
            "a task saved by an older build inherits the default"
        );

        let mut project = project();
        let explicit = add_task_with_policy(
            &mut project,
            "Needs review",
            true,
            Some(TaskCompletionPolicy::ImageApproval),
        )
        .unwrap();
        assert_eq!(
            explicit.completion_policy,
            Some(TaskCompletionPolicy::ImageApproval)
        );
        let inherited = add_task(&mut project, "Inherits the default", true).unwrap();
        assert_eq!(inherited.completion_policy, None);
        assert_eq!(
            effective_completion_policy(&inherited, TaskCompletionPolicy::ImageApproval),
            TaskCompletionPolicy::ImageApproval
        );
        assert_eq!(
            effective_completion_policy(&inherited, TaskCompletionPolicy::Silent),
            TaskCompletionPolicy::Silent
        );

        let cleared = set_completion_policy(&mut project, &explicit.id, None).unwrap();
        assert_eq!(cleared.completion_policy, None);
        let set = set_completion_policy(
            &mut project,
            &inherited.id,
            Some(TaskCompletionPolicy::ImageApproval),
        )
        .unwrap();
        assert_eq!(
            set.completion_policy,
            Some(TaskCompletionPolicy::ImageApproval)
        );

        let snapshot = TaskSnapshot::for_sandbox(
            &project.tasks,
            TaskCompletionPolicy::ImageApproval,
        );
        assert_eq!(
            snapshot.default_completion_policy,
            TaskCompletionPolicy::ImageApproval
        );
        assert_eq!(snapshot.tasks[0].completion_policy, None);
        assert_eq!(
            snapshot.tasks[1].completion_policy,
            Some(TaskCompletionPolicy::ImageApproval)
        );
    }

    #[test]
    fn image_approval_refuses_silent_completion_and_a_task_override_wins() {
        let mut project = project();
        let review = add_task_with_policy(
            &mut project,
            "Needs image approval",
            true,
            Some(TaskCompletionPolicy::ImageApproval),
        )
        .unwrap();
        let silent_override = add_task_with_policy(
            &mut project,
            "Explicit silent",
            true,
            Some(TaskCompletionPolicy::Silent),
        )
        .unwrap();
        let inherits = add_task(&mut project, "Inherits global default", true).unwrap();
        for task in [&review, &silent_override, &inherits] {
            claim_task(&mut project, &task.id, "lead").unwrap();
        }
        let complete = |task_id: &str| TaskActionEnvelope {
            v: 1,
            id: "taskact_complete_policy".into(),
            action: "complete".into(),
            task_id: task_id.to_string(),
            text: String::new(),
            question: String::new(),
            agent: String::new(),
            summary: "done".into(),
            reason: String::new(),
        };

        // A per-task image-approval rule refuses silent completion even when the global
        // default allows it.
        let err = apply_action(
            &mut project,
            &complete(&review.id),
            TaskCompletionPolicy::Silent,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("image approval"), "{err}");
        assert!(err.contains("task_review"), "{err}");
        assert_eq!(
            project
                .tasks
                .iter()
                .find(|task| task.id == review.id)
                .unwrap()
                .status,
            TaskStatus::Submitted,
            "a refused completion must not mark the task done"
        );

        // A per-task silent override wins over a global image-approval default.
        let done = apply_action(
            &mut project,
            &complete(&silent_override.id),
            TaskCompletionPolicy::ImageApproval,
        )
        .unwrap();
        assert_eq!(done.status, TaskStatus::Done);

        // A task with no override follows the global image-approval default.
        let err = apply_action(
            &mut project,
            &complete(&inherits.id),
            TaskCompletionPolicy::ImageApproval,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("image approval"), "{err}");
        assert_eq!(
            project
                .tasks
                .iter()
                .find(|task| task.id == inherits.id)
                .unwrap()
                .status,
            TaskStatus::Submitted
        );

        // The operator's own completion path is not gated by the agent policy.
        let approved = complete_task(&mut project, &review.id, None).unwrap();
        assert_eq!(approved.status, TaskStatus::Done);
    }
}
