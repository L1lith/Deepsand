//! The Tauri command surface.
//!
//! Every command is a thin adapter: it takes webview input, calls into
//! `deepsand-core` (which owns all the rules), and returns serialisable data or
//! emits an event. If a behaviour matters for containment it lives in the core,
//! not here — that is what makes `deepsandctl` and the GUI provably equivalent.

use crate::state::*;
use deepsand_core::allowlist;
use deepsand_core::broker::Broker;
use deepsand_core::credentials::{self, ResolvedCredentials};
use deepsand_core::docker::{Docker, OwnerState};
use deepsand_core::git::{Git, GitCredential};
use deepsand_core::model::*;
use deepsand_core::paths;
use deepsand_core::policy::{self, MountKind, PlanInput, RunPlan};
use deepsand_core::proxy::{EgressProxy, ProxyConfig};
use deepsand_core::session::{Session, SessionOptions};
use deepsand_core::settings as container_settings;
use deepsand_core::store::Store;
use deepsand_core::now_ms;
use base64::Engine as _;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

type CmdResult<T> = Result<T, String>;

fn fail(err: impl std::fmt::Display) -> String {
    err.to_string()
}

/// Accepts either a Tauri `State<AppState>` (what a command receives) or a plain
/// `&AppState` (what the remote HTTP layer can supply). Without this the shared
/// helpers would have to be duplicated for the two callers.
trait AsAppState {
    fn app_state(&self) -> &AppState;
}

impl AsAppState for AppState {
    fn app_state(&self) -> &AppState {
        self
    }
}

impl AsAppState for State<'_, AppState> {
    fn app_state(&self) -> &AppState {
        self.inner()
    }
}

// Inside a `*_impl` body the parameter is already `&AppState`, but the code there
// was written against a `State`, so it passes `&state`. Rather than rewrite every
// such call site, accept the extra reference too.
impl AsAppState for &AppState {
    fn app_state(&self) -> &AppState {
        self
    }
}

fn store<'a>(state: &'a impl AsAppState) -> std::sync::MutexGuard<'a, Store> {
    state.app_state().store.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/* ------------------------------------------------------------------------- */
/* Application info                                                          */
/* ------------------------------------------------------------------------- */

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> CmdResult<AppInfo> {
    app_info_impl(&state)
}

pub fn app_info_impl(state: &AppState) -> CmdResult<AppInfo> {

    let store = store(&state);
    let settings = store.settings().clone();
    let data_dir = store.data_dir().to_path_buf();
    drop(store);

    // Deliberately not a Docker probe. This is the first call the window makes, and a probe
    // is three Docker CLI invocations (~0.4 s here, and 1.5 s before they were overlapped) --
    // time the UI spent with nothing drawn, to learn something no part of the first paint
    // needs. `None` is "not checked yet": the window asks with `docker_status` once it is up,
    // and the status strip says so until then rather than claiming the daemon is down.
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        dev: cfg!(debug_assertions),
        data_dir: data_dir.display().to_string(),
        docker: None,
        host_config: credentials::describe_host_config(&credentials::read_host_config()),
        settings,
    })
}

#[tauri::command]
pub async fn docker_status(app: AppHandle) -> CmdResult<DockerStatus> {
    // Async, because the probe is several docker CLI calls and a sync command runs them on the
    // main thread: one wedged daemon call froze the entire window for its whole timeout. A
    // blocked worker is invisible; a blocked main thread is a window that does not repaint.
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        docker_status_impl(&state)
    })
    .await
    .map_err(|err| format!("the docker check could not be completed: {err}"))?
}

/// The host's own compatibility and stability record, for the launch warning.
///
/// Separate from `app_info` because it spawns two console utilities (`reg` and `wevtutil`),
/// and the first paint must not wait for them. The window paints and then asks for this, the
/// same way it asks for `docker_status`.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostHealthView {
    pub windows_build: Option<u32>,
    /// `None` when the build could not be read, which is not a verdict.
    pub docker_desktop_supported: Option<bool>,
    pub minimum_windows_build: u32,
    pub unexpected_shutdowns: usize,
    pub last_bugcheck: Option<String>,
}

#[tauri::command]
pub async fn host_health() -> CmdResult<HostHealthView> {
    let health =
        tauri::async_runtime::spawn_blocking(deepsand_core::host_health::HostHealth::read)
            .await
            .map_err(|err| format!("the host health check could not be completed: {err}"))?;
    Ok(HostHealthView {
        windows_build: health.windows_build,
        docker_desktop_supported: health.docker_desktop_supported(),
        minimum_windows_build: deepsand_core::host_health::DOCKER_DESKTOP_MIN_WINDOWS_BUILD,
        unexpected_shutdowns: health.unexpected_boots.len(),
        last_bugcheck: health.last_bugcheck,
    })
}

/// What the window is told while a wedge is remembered.
///
/// The words matter twice over: this is the sentence in the callout, and `available: false` is what
/// makes the callout appear at all. A start that found Docker unwell records the verdict here
/// (`runtime_wedged`) rather than restarting anything itself, and this is how the operator ends up
/// with a restart button instead of a dead end.
pub const WEDGED_DETAIL: &str =
    "Docker Desktop is running, but its container runtime is not answering. Restart Docker Desktop.";

/// Lay the remembered verdict over whatever the daemon says.
///
/// Pure, and separate from the probing that fills `status` in, so the mapping the restart button
/// depends on is testable without a daemon: `available: false` is the condition the window keys on,
/// and `desktop` has to survive -- the button is only offered when Docker Desktop is what is
/// running, which is exactly the case a remembered wedge is about.
fn status_with_verdict(status: DockerStatus, wedged: bool) -> DockerStatus {
    if wedged {
        DockerStatus {
            available: false,
            // A remembered wedge is an unexpected daemon failure and must show the restart
            // control, even if the probe now finds no server answer.
            stopped: false,
            desktop: true,
            detail: WEDGED_DETAIL.to_string(),
            ..status
        }
    } else {
        status
    }
}

pub fn docker_status_impl(state: &AppState) -> CmdResult<DockerStatus> {
    // A desktop this app stopped for idleness is not an unreachable daemon. Returning the
    // reason here keeps the status strip neutral, and avoids paying for three CLI calls on a
    // daemon the app knows it stopped. A successful start/restart clears the flag.
    if state.idle_docker_stopped() {
        state.note_docker_available(false);
        return Ok(DockerStatus {
            available: false,
            desktop: true,
            idle_sleep: true,
            detail: deepsand_core::docker::IDLE_SLEEP_DETAIL.to_string(),
            ..DockerStatus::default()
        });
    }

    let image = store(&state).settings().image.clone();
    let status = match state.docker() {
        Ok(docker) => docker.probe(&image),
        Err(err) => DockerStatus {
            available: false,
            detail: err.to_string(),
            ..DockerStatus::default()
        },
    };
    state.note_engine_resources(status.memory_mb, status.cpus);
    state.note_docker_available(status.available);
    Ok(status_with_verdict(
        status,
        state.runtime_wedged.load(std::sync::atomic::Ordering::SeqCst),
    ))
}

/// The status the watcher uses, which may be expensive where the window's may not.
///
/// While a wedge is remembered, the daemon answering `version` says nothing -- that is what
/// a wedge *is* -- so the verdict is only cleared by starting a container. The watcher is the
/// one caller on a timer that can afford that, and it is what lets the status strip notice on
/// its own that restarting Docker Desktop fixed the machine, rather than going on saying
/// "daemon unreachable" until a launch happens to clear it.
pub fn docker_status_watched(state: &AppState) -> CmdResult<DockerStatus> {
    if state.runtime_wedged.load(std::sync::atomic::Ordering::SeqCst) {
        if let Ok(docker) = state.docker() {
            let image = store(&state).settings().image.clone();
            if docker.runtime_answers(&image, deepsand_core::docker::WEDGE_RECHECK_LEASH) {
                state
                    .runtime_wedged
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                tracing::info!("the container runtime answered again; the wedge verdict is cleared");
            }
        }
    }
    docker_status_impl(state)
}

/* ------------------------------------------------------------------------- */
/* Projects                                                                  */
/* ------------------------------------------------------------------------- */

fn project_view(state: &impl AsAppState, project: &Project) -> ProjectView {
    let running = state.app_state().is_running(&project.id);
    let starting = state.app_state().is_starting(&project.id);
    let store = store(state);
    let grant_count = store.active_grants(&project.id).len();
    let app_settings = store.settings().clone();
    drop(store);
    // A presentation is a question too: it holds the sandbox and belongs in the project's
    // "asking" badge even though it is answered in the presentation panel rather than a
    // permission dialog.
    let pending = state
        .app_state()
        .pending_requests()
        .into_iter()
        .filter(|request| request.project == project.id && request.kind.holds_sandbox())
        .count();
    let paused = state.app_state().is_frozen(&project.id);
    // A pending dialog is the more specific reason for the freeze, so the row says "held".
    // The idle reason is still recorded internally, which is what stage two reads.
    let idle_paused = paused
        && state.app_state().idle_pause_requested(&project.id)
        && pending == 0;
    let mut view = ProjectView::new(
        project,
        running,
        starting,
        paused,
        idle_paused,
        grant_count,
        pending,
    );
    view.present_html = project.present_html_enabled(&app_settings);
    view.show_image = project.show_image_enabled(&app_settings);
    view
}

#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> CmdResult<Vec<ProjectView>> {
    list_projects_impl(&state)
}

pub fn list_projects_impl(state: &AppState) -> CmdResult<Vec<ProjectView>> {

    let projects: Vec<Project> = store(&state).projects().to_vec();
    Ok(projects.iter().map(|p| project_view(&state, p)).collect())
}

#[tauri::command]
pub fn get_project(state: State<'_, AppState>, project_id: String) -> CmdResult<ProjectView> {
    get_project_impl(&state, project_id)
}

pub fn get_project_impl(state: &AppState, project_id: String) -> CmdResult<ProjectView> {

    let project = store(&state).project(&project_id).cloned().map_err(fail)?;
    Ok(project_view(&state, &project))
}

/// Measure the selected project's folder, off the UI thread.
///
/// The path comes from the store, never from the caller: this command walks a directory, and a
/// path supplied by the webview would turn a display into a way to enumerate the host.
#[tauri::command]
pub async fn project_disk_usage(
    state: State<'_, AppState>,
    project_id: String,
) -> CmdResult<ProjectDiskUsage> {
    project_disk_usage_impl(&state, project_id).await
}

pub async fn project_disk_usage_impl(
    state: &AppState,
    project_id: String,
) -> CmdResult<ProjectDiskUsage> {
    let root = store(&state)
        .project(&project_id)
        .map_err(fail)?
        .root_dir
        .clone();
    // Walking a large folder is the slow part; it must not hold a runtime worker while it runs.
    let usage = tauri::async_runtime::spawn_blocking(move || {
        deepsand_core::disk::directory_size(Path::new(&root))
    })
    .await
    .map_err(|err| format!("the project folder could not be measured: {err}"))?;
    Ok(ProjectDiskUsage {
        project_id,
        bytes: usage.bytes,
        complete: usage.complete,
    })
}

/// Project instruction size and effective container limits, for settings and the Activity tab.
///
/// Reads the active `AGENTS.md` metadata/content and the last engine resources the Docker probe
/// reported. No Docker CLI runs here: the probe already caches `MemTotal` and `NCPU`, and opening
/// a dialog must not pay for three more calls.
#[tauri::command]
pub async fn project_diagnostics(
    app: AppHandle,
    project_id: String,
) -> CmdResult<ProjectDiagnosticsView> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        project_diagnostics_impl(state.inner(), project_id)
    })
    .await
    .map_err(|err| format!("project diagnostics could not be read: {err}"))?
}

pub fn project_diagnostics_impl(
    state: &AppState,
    project_id: String,
) -> CmdResult<ProjectDiagnosticsView> {
    let (root, limits) = {
        let store = store(state);
        let project = store.project(&project_id).cloned().map_err(fail)?;
        (project.root_dir, project.limits)
    };
    let (engine_memory_mb, engine_cpus) = state.app_state().engine_resources();
    let instructions = deepsand_core::diagnostics::instructions(Path::new(&root));
    let fitted = deepsand_core::diagnostics::limits(&limits, engine_memory_mb, engine_cpus);
    Ok(ProjectDiagnosticsView {
        project_id,
        instructions: instructions.map(|instruction| ProjectInstructionView {
            path: instruction.path,
            bytes: instruction.bytes,
            estimated_tokens: instruction.estimated_tokens,
            over_budget: instruction.over_budget,
            warning_threshold_bytes: deepsand_core::diagnostics::INSTRUCTION_WARN_BYTES,
        }),
        limits: ProjectLimitsView {
            requested_memory_mb: fitted.requested_memory_mb,
            requested_tmpfs_mb: fitted.requested_tmpfs_mb,
            requested_cpus: fitted.requested_cpus,
            effective_memory_mb: fitted.effective_memory_mb,
            effective_tmpfs_mb: fitted.effective_tmpfs_mb,
            effective_cpus: fitted.effective_cpus,
            engine_memory_mb: fitted.engine_memory_mb,
            engine_cpus: fitted.engine_cpus,
            reduced: fitted.reduced,
            warning: fitted.warning,
        },
    })
}

/* ------------------------------------------------------------------------- */
/* Task queue                                                                 */
/* ------------------------------------------------------------------------- */

fn task_views(state: &AppState, project_id: &str) -> CmdResult<Vec<TaskView>> {
    let tasks = store(state).tasks(project_id).map_err(fail)?;
    Ok(tasks.iter().map(TaskView::from_task).collect())
}

/// Keep `state/tasks.json` in step with the store so the bridge's task tools see live changes.
fn sync_tasks_snapshot(state: &AppState, project_id: &str) {
    let (tasks, default_policy) = {
        let guard = store(state);
        let Ok(tasks) = guard.tasks(project_id) else {
            return;
        };
        (tasks, guard.settings().task_completion_policy)
    };
    let broker = state.broker(project_id);
    if let Err(err) = broker.write_tasks_snapshot(&tasks, default_policy) {
        tracing::warn!(
            project = %project_id,
            error = %err,
            "could not write the task snapshot"
        );
    }
}

fn after_task_change(
    app: &AppHandle,
    state: &AppState,
    project_id: &str,
) -> CmdResult<Vec<TaskView>> {
    let views = task_views(state, project_id)?;
    sync_tasks_snapshot(state, project_id);
    let _ = app.emit(
        events::STATE_CHANGED,
        serde_json::json!({ "reason": "tasks" }),
    );
    Ok(views)
}

#[tauri::command]
pub fn list_tasks(state: State<'_, AppState>, project_id: String) -> CmdResult<Vec<TaskView>> {
    list_tasks_impl(&state, project_id)
}

pub fn list_tasks_impl(state: &AppState, project_id: String) -> CmdResult<Vec<TaskView>> {
    task_views(state, &project_id)
}

/// The bounded agent tree published by the patched CLI. It is a view hint only: the host
/// sanitizes it in `Broker::read_agents_snapshot`, and nothing here authorises anything.
#[tauri::command]
pub fn list_agents(
    state: State<'_, AppState>,
    project_id: String,
) -> CmdResult<deepsand_core::agents::AgentsSnapshot> {
    list_agents_impl(&state, project_id)
}

pub fn list_agents_impl(
    state: &AppState,
    project_id: String,
) -> CmdResult<deepsand_core::agents::AgentsSnapshot> {
    Ok(state
        .broker(&project_id)
        .read_agents_snapshot()
        .map(|(_, snapshot)| snapshot)
        .unwrap_or_default())
}

/// One session's recent transcript feed, or `None` before the CLI has published one.
#[tauri::command]
pub fn agent_feed(
    state: State<'_, AppState>,
    project_id: String,
    session_id: String,
) -> CmdResult<Option<deepsand_core::agents::AgentFeedSnapshot>> {
    agent_feed_impl(&state, project_id, session_id)
}

pub fn agent_feed_impl(
    state: &AppState,
    project_id: String,
    session_id: String,
) -> CmdResult<Option<deepsand_core::agents::AgentFeedSnapshot>> {
    Ok(state.broker(&project_id).read_agent_feed(&session_id))
}

/// Ask the CLI to show one agent in its terminal. The host writes the request into the
/// sandbox-read-only state mount; the CLI validates the target against the live tree.
#[tauri::command]
pub fn focus_agent(
    state: State<'_, AppState>,
    project_id: String,
    session_id: String,
) -> CmdResult<()> {
    focus_agent_impl(&state, project_id, session_id)
}

pub fn focus_agent_impl(
    state: &AppState,
    project_id: String,
    session_id: String,
) -> CmdResult<()> {
    if !state.is_running(&project_id) {
        return Err("start the sandbox before switching agents.".to_string());
    }
    let broker = state.broker(&project_id);
    let known = broker
        .read_agents_snapshot()
        .map(|(_, snapshot)| {
            snapshot
                .agents
                .iter()
                .any(|agent| agent.session_id == session_id)
        })
        .unwrap_or(false);
    if !known {
        return Err("that agent is no longer in the active tree.".to_string());
    }
    let seq = state.next_agent_focus_seq();
    broker.write_agent_focus(seq, &session_id).map_err(fail)
}

#[tauri::command]
pub fn add_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    text: String,
    auto_submit: bool,
    attachments: Option<Vec<String>>,
    completion_policy: Option<deepsand_core::tasks::TaskCompletionPolicy>,
) -> CmdResult<Vec<TaskView>> {
    add_task_impl(
        &app,
        state.inner(),
        project_id,
        text,
        auto_submit,
        attachments,
        completion_policy,
    )
}

pub fn add_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    text: String,
    auto_submit: bool,
    attachments: Option<Vec<String>>,
    completion_policy: Option<deepsand_core::tasks::TaskCompletionPolicy>,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store
            .add_task_with_policy(
                &project_id,
                &text,
                auto_submit,
                attachments.unwrap_or_default(),
                completion_policy,
            )
            .map_err(fail)?;
    }
    after_task_change(app, state, &project_id)
}

/// Set or clear one task's completion approval override. `None` makes the task inherit the
/// app-wide default again.
#[tauri::command]
pub fn set_task_completion_policy(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
    policy: Option<deepsand_core::tasks::TaskCompletionPolicy>,
) -> CmdResult<Vec<TaskView>> {
    set_task_completion_policy_impl(&app, state.inner(), project_id, task_id, policy)
}

pub fn set_task_completion_policy_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
    policy: Option<deepsand_core::tasks::TaskCompletionPolicy>,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store
            .set_task_completion_policy(&project_id, &task_id, policy)
            .map_err(fail)?;
    }
    after_task_change(app, state, &project_id)
}

#[tauri::command]
pub fn update_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
    text: Option<String>,
    auto_submit: Option<bool>,
    attachments: Option<Vec<String>>,
) -> CmdResult<Vec<TaskView>> {
    update_task_impl(
        &app,
        state.inner(),
        project_id,
        task_id,
        text,
        auto_submit,
        attachments,
    )
}

pub fn update_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
    text: Option<String>,
    auto_submit: Option<bool>,
    attachments: Option<Vec<String>>,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store
            .update_task_with_attachments(
                &project_id,
                &task_id,
                text.as_deref(),
                auto_submit,
                attachments,
            )
            .map_err(fail)?;
    }
    after_task_change(app, state, &project_id)
}

/// Classify dropped/picked paths before adding them to a task draft: name, folder flag,
/// whether they are outside the workspace/grants (and will be copied at dispatch), and whether
/// a file is large enough to warn about.
#[tauri::command]
pub fn probe_task_attachments(
    state: State<'_, AppState>,
    project_id: String,
    paths: Vec<String>,
) -> CmdResult<Vec<TaskAttachmentProbeView>> {
    probe_task_attachments_impl(state.inner(), project_id, paths)
}

pub fn probe_task_attachments_impl(
    state: &AppState,
    project_id: String,
    paths: Vec<String>,
) -> CmdResult<Vec<TaskAttachmentProbeView>> {
    let (root, grants) = {
        let guard = store(state);
        let project = guard.project(&project_id).map_err(fail)?;
        (
            PathBuf::from(&project.root_dir),
            guard.active_grants(&project_id),
        )
    };
    let mut out = Vec::new();
    for raw in paths {
        let cleaned = raw.replace('\0', "");
        let trimmed = cleaned.trim().to_string();
        let fallback_name = Path::new(&trimmed)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| trimmed.clone());
        let failed = |problem: String| TaskAttachmentProbeView {
            path: trimmed.clone(),
            name: fallback_name.clone(),
            is_dir: false,
            outside: false,
            large: false,
            problem: Some(problem),
        };
        if trimmed.is_empty() {
            out.push(failed("the path is empty".to_string()));
            continue;
        }
        let canonical = match std::fs::canonicalize(&trimmed) {
            Ok(path) => path,
            Err(err) => {
                out.push(failed(format!("could not be read: {err}")));
                continue;
            }
        };
        let metadata = match std::fs::metadata(&canonical) {
            Ok(metadata) => metadata,
            Err(err) => {
                out.push(failed(format!("could not be read: {err}")));
                continue;
            }
        };
        if !metadata.is_file() && !metadata.is_dir() {
            out.push(failed("not a file or folder".to_string()));
            continue;
        }
        let name = canonical
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| fallback_name.clone());
        let sandbox_path = deepsand_core::attachments::in_sandbox_path(&canonical, &root, &grants);
        out.push(TaskAttachmentProbeView {
            path: trimmed,
            name,
            is_dir: metadata.is_dir(),
            outside: sandbox_path.is_none(),
            large: metadata.is_file()
                && deepsand_core::attachments::warns_about_size(metadata.len()),
            problem: None,
        });
    }
    Ok(out)
}

/// Pending agent task suggestions for the non-blocking popup.
#[tauri::command]
pub fn list_task_suggestions(
    state: State<'_, AppState>,
    project_id: String,
) -> CmdResult<Vec<TaskSuggestionView>> {
    list_task_suggestions_impl(&state, project_id)
}

pub fn list_task_suggestions_impl(
    state: &AppState,
    project_id: String,
) -> CmdResult<Vec<TaskSuggestionView>> {
    Ok(state
        .broker(&project_id)
        .list_task_suggestions()
        .iter()
        .map(TaskSuggestionView::from_suggestion)
        .collect())
}

/// Accept the operator's chosen (and possibly edited) tasks from a suggestion. Accepted tasks
/// are pending with auto-send off; the suggestion file is removed afterwards.
#[tauri::command]
pub fn accept_task_suggestions(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    suggestion_id: String,
    tasks: Vec<String>,
) -> CmdResult<Vec<TaskView>> {
    accept_task_suggestions_impl(&app, state.inner(), project_id, suggestion_id, tasks)
}

pub fn accept_task_suggestions_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    suggestion_id: String,
    tasks: Vec<String>,
) -> CmdResult<Vec<TaskView>> {
    let broker = state.broker(&project_id);
    if broker.read_task_suggestion(&suggestion_id).is_none() {
        return Err("that task suggestion is no longer waiting.".to_string());
    }
    {
        let mut store = store(state);
        store
            .add_suggested_tasks(&project_id, &tasks)
            .map_err(fail)?;
    }
    broker.clear_task_suggestion(&suggestion_id);
    let views = after_task_change(app, state, &project_id)?;
    let _ = app.emit(
        events::TASK_SUGGESTIONS_CHANGED,
        serde_json::json!({ "projectId": project_id }),
    );
    Ok(views)
}

/// Dismiss an agent task suggestion without adding anything.
#[tauri::command]
pub fn dismiss_task_suggestion(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    suggestion_id: String,
) -> CmdResult<()> {
    dismiss_task_suggestion_impl(&app, state.inner(), project_id, suggestion_id)
}

pub fn dismiss_task_suggestion_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    suggestion_id: String,
) -> CmdResult<()> {
    let broker = state.broker(&project_id);
    if !broker.clear_task_suggestion(&suggestion_id) {
        return Err("that task suggestion is no longer waiting.".to_string());
    }
    let _ = app.emit(
        events::TASK_SUGGESTIONS_CHANGED,
        serde_json::json!({ "projectId": project_id }),
    );
    Ok(())
}

#[tauri::command]
pub fn delete_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    delete_task_impl(&app, state.inner(), project_id, task_id)
}

pub fn delete_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store.delete_task(&project_id, &task_id).map_err(fail)?;
    }
    state.clear_forced_task(&project_id, &task_id);
    after_task_change(app, state, &project_id)
}

#[tauri::command]
pub fn move_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
    to_index: usize,
) -> CmdResult<Vec<TaskView>> {
    move_task_impl(&app, state.inner(), project_id, task_id, to_index)
}

pub fn move_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
    to_index: usize,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store
            .move_task(&project_id, &task_id, to_index)
            .map_err(fail)?;
    }
    after_task_change(app, state, &project_id)
}

#[tauri::command]
pub fn mark_task_done(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    mark_task_done_impl(&app, state.inner(), project_id, task_id)
}

pub fn mark_task_done_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store.mark_task_done(&project_id, &task_id).map_err(fail)?;
    }
    state.clear_forced_task(&project_id, &task_id);
    after_task_change(app, state, &project_id)
}

#[tauri::command]
pub fn reopen_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    reopen_task_impl(&app, state.inner(), project_id, task_id)
}

pub fn reopen_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store.reopen_task(&project_id, &task_id).map_err(fail)?;
    }
    state.clear_forced_task(&project_id, &task_id);
    after_task_change(app, state, &project_id)
}

#[tauri::command]
pub fn answer_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
    answer: String,
) -> CmdResult<Vec<TaskView>> {
    answer_task_impl(&app, state.inner(), project_id, task_id, answer)
}

pub fn answer_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
    answer: String,
) -> CmdResult<Vec<TaskView>> {
    {
        let mut store = store(state);
        store
            .answer_task(&project_id, &task_id, &answer)
            .map_err(fail)?;
    }
    after_task_change(app, state, &project_id)
}

/// Send one task as soon as the agent is at its prompt.
///
/// The request is queued in memory and the broker watcher dispatches it; if the agent is busy
/// with the current task, that is exactly the wait the operator expects.
#[tauri::command]
pub fn submit_task(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    submit_task_impl(&app, state.inner(), project_id, task_id)
}

pub fn submit_task_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    task_id: String,
) -> CmdResult<Vec<TaskView>> {
    let task = {
        let store = store(state);
        let project = store.project(&project_id).map_err(fail)?;
        project
            .tasks
            .iter()
            .find(|entry| entry.id == task_id)
            .cloned()
            .ok_or_else(|| format!("task '{task_id}' was not found"))?
    };
    match task.status {
        deepsand_core::tasks::TaskStatus::Done => {
            return Err("reopen the task before sending it.".to_string());
        }
        deepsand_core::tasks::TaskStatus::Submitted => {
            return Err("that task has already been sent.".to_string());
        }
        deepsand_core::tasks::TaskStatus::Waiting if task.answer.trim().is_empty() => {
            return Err("answer the task's question before sending it.".to_string());
        }
        _ => {}
    }
    if !state.is_running(&project_id) {
        return Err("start the sandbox before sending a task.".to_string());
    }
    state.force_task(&project_id, &task_id);
    let _ = app;
    task_views(state, &project_id)
}

#[tauri::command]
pub fn create_project(state: State<'_, AppState>, name: String, root_dir: String) -> CmdResult<ProjectView> {
    create_project_impl(&state, name, root_dir)
}

pub fn create_project_impl(state: &AppState, name: String, root_dir: String) -> CmdResult<ProjectView> {

    let mut store = store(&state);
    let project = store.create_project(&name, &root_dir).map_err(fail)?;
    drop(store);
    Ok(project_view(&state, &project))
}

#[tauri::command]
pub fn move_project(state: State<'_, AppState>, project_id: String, to_index: usize) -> CmdResult<Vec<ProjectView>> {
    move_project_impl(&state, &project_id, to_index)
}

/// Reorder the sidebar by moving one project to an index.
///
/// The whole list comes back rather than an acknowledgement, so the window draws the order the
/// store actually holds and cannot keep a stale one after a refusal.
pub fn move_project_impl(state: &AppState, project_id: &str, to_index: usize) -> CmdResult<Vec<ProjectView>> {
    {
        let mut store = store(&state);
        store.move_project(project_id, to_index).map_err(fail)?;
    }
    list_projects_impl(state)
}

/// What a git import did.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitImportResult {
    /// The project that was created, when the clone succeeded.
    pub project: Option<ProjectView>,
    /// The repository refused the machine's own credentials, so the window should ask for a
    /// username and token and try again.
    pub needs_credentials: bool,
    /// A line for the operator, set whenever nothing was created.
    pub detail: String,
}

/// Clone a repository and make the *cloned folder* a project.
///
/// The clone runs on the host with the machine's own git credentials first -- its credential
/// helper, its SSH agent, its keys -- and a typed username and token are only used when that is
/// refused. `parent_dir` is where the clone goes; the folder git creates inside it, never the
/// containing directory, becomes the project's working directory.
///
/// Desktop-only and absent from the remote command table: a remote client cloning into the host's
/// filesystem, and handing it a token, is not a thing this app offers.
#[tauri::command]
pub async fn import_git_project(
    app: AppHandle,
    url: String,
    parent_dir: String,
    name: Option<String>,
    username: Option<String>,
    secret: Option<String>,
) -> CmdResult<GitImportResult> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        import_git_project_impl(&state, url, parent_dir, name, username, secret)
    })
    .await
    .map_err(|err| format!("the import could not be completed: {err}"))?
}

pub fn import_git_project_impl(
    state: &AppState,
    url: String,
    parent_dir: String,
    name: Option<String>,
    username: Option<String>,
    secret: Option<String>,
) -> CmdResult<GitImportResult> {
    let git = Git::locate().map_err(fail)?;
    deepsand_core::git::validate_clone_url(&url).map_err(fail)?;

    let parent = paths::canonical_existing_dir(&parent_dir).map_err(fail)?;
    if !parent.is_dir() {
        return Err(format!("{} is not a directory", parent.display()));
    }
    let repo_name = deepsand_core::git::repo_name_from_url(&url)
        .ok_or_else(|| "that repository URL does not name a folder to clone into".to_string())?;
    let dest = parent.join(&repo_name);
    if dest.exists() {
        return Err(format!(
            "{} already exists. Remove it, or choose a different directory to contain the clone.",
            dest.display()
        ));
    }

    // Both or neither: a username with no token is a half-answer, not a credential.
    let credential = match (username, secret) {
        (None, None) => None,
        (Some(username), Some(secret)) if !username.trim().is_empty() && !secret.is_empty() => {
            Some(GitCredential { username, secret })
        }
        _ => return Err("a sign-in needs both a username and a token (or password)".to_string()),
    };

    tracing::info!(%url, dest = %dest.display(), "cloning a repository to import");
    let outcome = git.clone(&url, &dest, credential.as_ref()).map_err(fail)?;
    if !outcome.ok {
        if outcome.needs_credentials {
            tracing::info!(%url, "git asked for a login this machine did not have");
            return Ok(GitImportResult {
                project: None,
                needs_credentials: true,
                detail: outcome.detail,
            });
        }
        return Err(format!("could not clone {url}: {}", outcome.detail));
    }

    let project_name = name
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| repo_name.clone());
    let project = create_project_impl(state, project_name, dest.display().to_string())?;
    Ok(GitImportResult {
        project: Some(project),
        needs_credentials: false,
        detail: String::new(),
    })
}

/// Change what the sidebar calls a project, without touching its identity.
///
/// Desktop-only and absent from the remote command table: renaming a project is a local
/// labelling decision, and the container, volume and session names deliberately do not move.
#[tauri::command]
pub fn rename_project(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
) -> CmdResult<ProjectView> {
    rename_project_impl(&state, project_id, name)
}

pub fn rename_project_impl(
    state: &AppState,
    project_id: String,
    name: String,
) -> CmdResult<ProjectView> {
    let mut store = store(&state);
    store.rename_project(&project_id, &name).map_err(fail)?;
    let project = store.project(&project_id).cloned().map_err(fail)?;
    drop(store);
    Ok(project_view(&state, &project))
}

#[tauri::command]
pub fn update_project_settings(state: State<'_, AppState>, project_id: String, network: Option<NetworkPolicy>, limits: Option<ResourceLimits>, deepcode_mode: Option<DeepCodeMode>, notes: Option<String>, credentials: Option<Credentials>, resume_on_launch: Option<bool>, auto_continue_on_start: Option<AutoContinueMode>, user_prompt_mode: Option<UserPromptMode>, user_prompt: Option<String>) -> CmdResult<ProjectView> {
    update_project_settings_impl(
        &state,
        project_id,
        network,
        limits,
        deepcode_mode,
        notes,
        credentials,
        resume_on_launch,
        auto_continue_on_start,
        user_prompt_mode,
        user_prompt,
    )
}

pub fn update_project_settings_impl(state: &AppState, project_id: String, network: Option<NetworkPolicy>, limits: Option<ResourceLimits>, deepcode_mode: Option<DeepCodeMode>, notes: Option<String>, credentials: Option<Credentials>, resume_on_launch: Option<bool>, auto_continue_on_start: Option<AutoContinueMode>, user_prompt_mode: Option<UserPromptMode>, user_prompt: Option<String>) -> CmdResult<ProjectView> {

    let mut store = store(&state);
    {
        let project = store.project_mut(&project_id).map_err(fail)?;
        if let Some(network) = network {
            project.network = network;
        }
        if let Some(limits) = limits {
            project.limits = limits;
        }
        if let Some(resume) = resume_on_launch {
            project.resume_on_launch = resume;
        }
        if let Some(mode) = auto_continue_on_start {
            project.auto_continue_on_start = mode;
        }
        if let Some(mode) = deepcode_mode {
            project.deepcode_mode = mode;
        }
        if let Some(notes) = notes {
            project.notes = notes;
        }
        if let Some(credentials) = credentials {
            project.credentials = credentials;
        }
        // Both or neither: the mode decides whether the text is sent, so the window sends them
        // together when it moves the control. Stored even when the mode is not `Custom`, so a
        // project's own text survives a trip through `Global`.
        if let Some(mode) = user_prompt_mode {
            project.user_prompt_mode = mode;
        }
        if let Some(prompt) = user_prompt {
            project.user_prompt = prompt;
        }
    }
    store.save().map_err(fail)?;
    let project = store.project(&project_id).cloned().map_err(fail)?;
    drop(store);
    Ok(project_view(&state, &project))
}

#[tauri::command]
pub fn set_requests_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    enabled: bool,
) -> CmdResult<ProjectView> {
    set_requests_enabled_impl(&app, &state, project_id, enabled)
}

/// Remove one of the operator's permanent refusals.
///
/// A block is a decision the host enforces, so it needs an explicit way back — otherwise
/// "Don't ask again" is a trap rather than a choice. This is deliberately local-only: it
/// widens what the sandbox can reach, and a remote client must not be able to do that.
#[tauri::command]
pub fn unblock_resource(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    kind: String,
    value: String,
) -> CmdResult<bool> {
    unblock_resource_impl(&app, &state, project_id, kind, value)
}

pub fn unblock_resource_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    kind: String,
    value: String,
) -> CmdResult<bool> {
    let changed = {
        let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
        guard.unblock(&project_id, &kind, &value).map_err(fail)?
    };
    if changed {
        tracing::info!(project = %project_id, kind = %kind, "a permanent refusal was lifted");
        // A lifted host block has to reach a running proxy too, or the destination stays
        // refused until the next start and the button looks broken.
        if kind == "host" {
            let handle = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = tauri::Manager::state::<AppState>(&handle);
                refresh_proxies(&state).await;
            });
        }
    }
    Ok(changed)
}

/// Turn the agent's two display capabilities on or off for one project.
///
/// This is the setting behind the Tools tab's switches and the presentation panel's "Block"
/// button. It takes effect on a running sandbox immediately: the read-only snapshot the bridge
/// reads is patched, so an honest bridge stops offering the tool rather than letting the model
/// compose a request that will be refused on arrival. Turning one off answers any presentation
/// of that kind that is already waiting, because a capability that has just been disabled should
/// not leave a panel on screen asking for an answer.
///
/// Desktop-only: this widens what the agent can do, and a remote client must not be able to do
/// that any more than it can grant a directory.
#[tauri::command]
pub fn set_agent_interface(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    present_html: Option<bool>,
    show_image: Option<bool>,
) -> CmdResult<ProjectView> {
    set_agent_interface_impl(&app, &state, &project_id, present_html, show_image)
}

pub fn set_agent_interface_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: &str,
    present_html: Option<bool>,
    show_image: Option<bool>,
) -> CmdResult<ProjectView> {
    let project = {
        let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
        let project = guard.project_mut(project_id).map_err(fail)?;
        if let Some(enabled) = present_html {
            project.present_html = enabled;
        }
        if let Some(enabled) = show_image {
            project.show_image = enabled;
        }
        guard.save().map_err(fail)?;
        guard.project(project_id).cloned().map_err(fail)?
    };

    // Push the change into a running sandbox. `None` leaves the other flag untouched, which
    // matters: switching image display off must not silently tell the bridge HTML is off too.
    let broker = state.broker(project_id);
    let _ = broker.set_presentation_enabled(present_html, show_image);

    // A presentation of a capability that has just been turned off has nothing left to decide.
    // Answer it now so the model is not left waiting and the panel does not linger.
    for (kind, turned_off) in [
        (RequestKind::PresentHtml, present_html == Some(false)),
        (RequestKind::ShowImage, show_image == Some(false)),
    ] {
        if !turned_off {
            continue;
        }
        let waiting: Vec<PermissionRequest> = state
            .pending_requests()
            .into_iter()
            .filter(|request| request.project == project_id && request.kind == kind)
            .collect();
        for request in waiting {
            let answer = PresentationAnswer {
                status: "blocked".to_string(),
                action_id: None,
                values: Default::default(),
                image_index: None,
                image_count: None,
                task_review: None,
            };
            let message = "The operator turned this display capability off for the project.";
            let _ = broker.answer(&PermissionResponse::presentation(&request.id, message, answer));
            broker.clear_request(&request.id);
            state.resolve_request(&request.id);
            let _ = app.emit(
                events::PRESENTATION_RESOLVED,
                serde_json::json!({
                    "requestId": request.id,
                    "projectId": project_id,
                    "status": "blocked",
                }),
            );
        }
    }

    let _ = app.emit(
        events::STATE_CHANGED,
        serde_json::json!({ "reason": "agent-interface" }),
    );
    Ok(project_view(state, &project))
}

/// The operator's answer to a presentation, sent by the panel in the window.
///
/// The window does not get to say what the request contained: action ids and value keys are
/// validated against the stored request. Closing is `closed`; the panel's Block button sends
/// `blocked`, which also turns the capability off for this project and answers any other
/// presentation of the same kind.
#[tauri::command]
pub fn answer_presentation(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: PresentationAnswerPayload,
) -> CmdResult<bool> {
    answer_presentation_impl(&app, &state, payload)
}

pub fn answer_presentation_impl(
    app: &AppHandle,
    state: &AppState,
    payload: PresentationAnswerPayload,
) -> CmdResult<bool> {
    // Find it without removing it: a malformed answer must leave the panel open so the
    // operator can correct it, rather than dropping a presentation nobody has decided.
    let request = state
        .pending_requests()
        .into_iter()
        .find(|request| request.id == payload.request_id)
        .ok_or_else(|| format!("presentation {} is no longer waiting", payload.request_id))?;
    if !request.kind.is_presentation() {
        return Err("that request is not a presentation.".to_string());
    }
    let deferred = request.deferred;
    // Choosing in the panel is an operator interaction with this project: it resets the idle
    // clock, so the sandbox does not stay paused after the answer and then immediately become
    // eligible again on the next tick.
    state.note_user_input(&request.project);

    let answer = deepsand_core::presentation::validate_answer_with_task_review(
        &request,
        &payload.status,
        payload.action_id.as_deref(),
        payload.image_index,
        &payload.values,
        payload.task_review.as_deref(),
    )?;

    // Blocking is stored before the answer is written: if the setting cannot be saved, the
    // operator sees the error and can try again, rather than the panel disappearing with a
    // promise that this will not be shown again.
    if answer.status == "blocked" {
        let (present_html, show_image) = match request.kind {
            RequestKind::PresentHtml => (Some(false), None),
            RequestKind::ShowImage => (None, Some(false)),
            _ => (None, None),
        };
        {
            let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
            let project = guard.project_mut(&request.project).map_err(fail)?;
            if let Some(enabled) = present_html {
                project.present_html = enabled;
            }
            if let Some(enabled) = show_image {
                project.show_image = enabled;
            }
            guard.save().map_err(fail)?;
        }
        let _ = state
            .broker(&request.project)
            .set_presentation_enabled(present_html, show_image);
    }

    // The operator's host task-review decision is applied here, by Deepsand. The agent
    // supplied only the task id; it never supplies the outcome or the task transition.
    // Applying it before the answer is written means a storage failure leaves the panel
    // open for the operator to retry instead of reporting a decision that was not saved.
    if let Some(review) = &answer.task_review {
        {
            let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
            let project = guard.project_mut(&request.project).map_err(fail)?;
            match review.outcome.as_str() {
                "complete" => {
                    deepsand_core::tasks::complete_task(project, &review.task_id, None)
                        .map_err(fail)?;
                }
                "not_complete" => {
                    deepsand_core::tasks::decline_task(project, &review.task_id).map_err(fail)?;
                }
                other => return Err(format!("unknown task review outcome '{other}'")),
            }
            guard.save().map_err(fail)?;
        }
        if review.outcome == "complete" {
            state.clear_forced_task(&request.project, &review.task_id);
        }
        sync_tasks_snapshot(state, &request.project);
        if let Ok(guard) = state.store.lock() {
            guard.append_audit(
                &request.project,
                &format!(
                    "TASK REVIEW  {}  {}",
                    review.outcome.to_uppercase(),
                    review.task_id
                ),
            );
        }
    }

    let broker = state.broker(&request.project);
    // Answering a presentation is the operator taking control back; a manual stop from
    // before it no longer describes how the conversation was left.
    broker.clear_manual_stop();
    let message = match answer.status.as_str() {
        "submitted" => "The operator submitted the presentation.",
        "blocked" => "The operator closed this and turned the capability off for the project.",
        _ => "The operator dismissed the presentation.",
    };
    broker
        .answer(&PermissionResponse::presentation(&request.id, message, answer.clone()))
        .map_err(fail)?;
    broker.clear_request(&request.id);
    state.resolve_request(&request.id);
    if deferred {
        queue_deferred_replay(app, state, &broker, &request.project, &request.id);
    }

    if let Ok(guard) = state.store.lock() {
        guard.append_audit(
            &request.project,
            &format!("{}  presentation {}", answer.status.to_uppercase(), request.id),
        );
    }

    let _ = app.emit(
        events::PRESENTATION_RESOLVED,
        serde_json::json!({
            "requestId": request.id,
            "projectId": request.project,
            "status": answer.status,
        }),
    );
    let _ = app.emit(
        events::STATE_CHANGED,
        serde_json::json!({ "reason": "presentation-answered" }),
    );
    Ok(true)
}

/// Close a presentation and interrupt the agent turn that produced it.
///
/// The operator is looking at a popup while the agent's tool call is blocked on it. Closing the
/// request lets the model receive a normal `closed` result; the ESC then interrupts the turn
/// itself, which is the same action as pressing Esc in the terminal. The sandbox must be thawed
/// first: a decision freeze would otherwise swallow the ESC and leave the popup gone but the
/// agent still running. No replay prompt is queued here -- this is an explicit stop, not an
/// answer to carry forward.
#[tauri::command]
pub async fn terminate_agent_flow(
    app: AppHandle,
    project_id: String,
    request_id: String,
) -> CmdResult<()> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        terminate_agent_flow_impl(&handle, &state, &project_id, &request_id)
    })
    .await
    .map_err(|err| format!("the agent run could not be stopped: {err}"))?
}

pub fn terminate_agent_flow_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: &str,
    request_id: &str,
) -> CmdResult<()> {
    let request = state
        .pending_requests()
        .into_iter()
        .find(|request| request.id == request_id && request.project == project_id)
        .ok_or_else(|| format!("presentation {request_id} is no longer waiting"))?;
    if !request.kind.is_presentation() {
        return Err("that request is not a presentation.".to_string());
    }

    state.note_user_input(project_id);
    let broker = state.broker(project_id);
    let answer = PresentationAnswer {
        status: "closed".to_string(),
        action_id: None,
        values: Default::default(),
        image_index: None,
        image_count: None,
        task_review: None,
    };
    broker
        .answer(&PermissionResponse::presentation(
            request_id,
            "The operator terminated the current agent run.",
            answer,
        ))
        .map_err(fail)?;
    broker.clear_request(request_id);
    // A restored popup must not queue its answer replay after an explicit termination.
    let _ = broker.clear_deferred(request_id);
    // Terminating the run from a prompt is a manual stop too. DeepCode may still show
    // `processing` when the CLI was idle at a restored popup (Esc has no turn to interrupt),
    // so the host marker is what keeps the next launch from sending `/continue`.
    if let Err(err) = broker.mark_manual_stop() {
        tracing::warn!(project = %project_id, error = %err, "could not record the manual stop");
    }
    state.resolve_request(request_id);

    if let Ok(guard) = state.store.lock() {
        guard.append_audit(
            project_id,
            &format!("TERMINATE agent run for presentation {request_id}"),
        );
    }

    let _ = app.emit(
        events::PRESENTATION_RESOLVED,
        serde_json::json!({
            "requestId": request_id,
            "projectId": project_id,
            "status": "terminated",
        }),
    );
    let _ = app.emit(
        events::STATE_CHANGED,
        serde_json::json!({ "reason": "agent-flow-terminated" }),
    );

    let container = {
        let guard = store(state);
        guard.project(project_id).map_err(fail)?.container_name()
    };
    if state.is_frozen(project_id) {
        if let Ok(docker) = state.docker() {
            if !docker.unpause_container_within(&container, WAKE_LEASH) {
                tracing::warn!(project = %project_id, "could not thaw the sandbox to deliver the interrupt");
            }
        }
        state.clear_frozen(project_id);
    }

    // Esc is DeepCode's interrupt for the current model turn. It goes through the internal
    // write so a replay-input hold cannot absorb it.
    write_to_session_internal(state, project_id.to_string(), "\x1b".to_string()).map_err(|err| {
        format!("the agent run was closed but its interrupt could not be delivered: {err}")
    })?;
    Ok(())
}

/// Development-only: put a presentation on screen without starting a sandbox.
///
/// The UI is otherwise only reachable through a running session's broker watcher, which makes
/// screenshots and layout checks need Docker and a real model call. This injects the same
/// validated `PresentationView` through the same registration and event, so the window path is
/// the production path. Release builds return an error and the command is inert; the local
/// webview cannot use it to display anything.
#[tauri::command]
pub fn dev_show_presentation(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    kind: String,
    html: Option<String>,
    image_path: Option<String>,
    image_paths: Option<Vec<String>>,
    title: Option<String>,
    actions: Option<Vec<PresentationAction>>,
    questions: Option<Vec<serde_json::Value>>,
    task_review_task_id: Option<String>,
) -> CmdResult<PresentationView> {
    #[cfg(not(debug_assertions))]
    {
        let _ = (
            &app,
            &state,
            &project_id,
            &kind,
            &html,
            &image_path,
            &image_paths,
            &title,
            &actions,
            &questions,
            &task_review_task_id,
        );
        return Err("dev_show_presentation is only available in a development build".to_string());
    }

    #[cfg(debug_assertions)]
    {
        let (kind, args) = match kind.as_str() {
            "html" => (
                RequestKind::PresentHtml,
                serde_json::json!({
                    "title": title.unwrap_or_default(),
                    "html": html.ok_or_else(|| "html is required for a development preview".to_string())?,
                    "actions": actions.unwrap_or_default(),
                    "questions": questions.unwrap_or_default(),
                    "purpose": "Development preview",
                }),
            ),
            "image" => {
                let title = title.unwrap_or_else(|| "Development image".to_string());
                let mut args = serde_json::Map::new();
                if let Some(paths) = image_paths.filter(|paths| !paths.is_empty()) {
                    args.insert(
                        "images".to_string(),
                        serde_json::json!(paths
                            .into_iter()
                            .map(|path| serde_json::json!({ "path": path }))
                            .collect::<Vec<_>>()),
                    );
                } else {
                    args.insert(
                        "path".to_string(),
                        serde_json::json!(image_path.ok_or_else(|| {
                            "image_path or image_paths is required for a development image"
                                .to_string()
                        })?),
                    );
                    args.insert("alt".to_string(), serde_json::json!(title.clone()));
                }
                args.insert("title".to_string(), serde_json::json!(title));
                args.insert("actions".to_string(), serde_json::json!(actions.unwrap_or_default()));
                args.insert(
                    "questions".to_string(),
                    serde_json::json!(questions.unwrap_or_default()),
                );
                if let Some(task_id) = task_review_task_id
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                {
                    args.insert(
                        "task_review".to_string(),
                        serde_json::json!({ "task_id": task_id }),
                    );
                }
                args.insert(
                    "purpose".to_string(),
                    serde_json::json!("Development preview"),
                );
                (RequestKind::ShowImage, serde_json::Value::Object(args))
            }
            other => return Err(format!("unknown development presentation kind '{other}'")),
        };

        let request = PermissionRequest {
            id: format!("req_dev_{}", uuid::Uuid::new_v4().simple()),
            kind,
            project: project_id,
            workspace: Project::workspace_mount().to_string(),
            args,
            created_at: deepsand_core::now_ms().to_string(),
            pid: None,
            deferred: false,
        };
        let view = presentation_view(&state, &request)?;
        state.register_request(request);
        let _ = app.emit(events::PRESENTATION_REQUEST, &view);
        Ok(view)
    }
}

/// Turn permission requests on or off for one project.
///
/// Turning it off also answers every request that is already waiting, with the
/// explanation the model needs, because "stop asking me" that leaves a dialog on screen
/// has not done the thing the operator asked for. Turning it back on does not resurrect
/// them: the sandbox has already been told no, and asking again is the model's business.
///
/// The bridge checks the same flag before submitting, but that check is a courtesy — the
/// bridge is a child of the agent's own process. This is the control, and it refuses a
/// request the sandbox hand-wrote into the spool exactly like any other.
pub fn set_requests_enabled_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    enabled: bool,
) -> CmdResult<ProjectView> {
    let message = deepsand_core::model::REQUESTS_DISABLED_MESSAGE;

    let (project, pending) = {
        let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
        guard
            .project_mut(&project_id)
            .map_err(fail)?
            .requests_enabled = enabled;
        guard.save().map_err(fail)?;
        let project = guard.project(&project_id).cloned().map_err(fail)?;
        let pending: Vec<PermissionRequest> = state
            .pending_requests()
            .into_iter()
            .filter(|request| request.project == project_id)
            .collect();
        (project, pending)
    };

    // A running sandbox is told immediately, so an honest bridge stops submitting rather
    // than writing requests that would be refused the moment they arrived.
    let broker = state.broker(&project_id);
    let _ = broker.set_requests_enabled(enabled, message);

    if !enabled {
        for request in &pending {
            let _ = broker.answer(&PermissionResponse::deny(&request.id, message));
            broker.clear_request(&request.id);
            state.resolve_request(&request.id);
            if let Ok(store) = state.store.lock() {
                store.append_audit(
                    &project_id,
                    &format!("DENY  {} (requests turned off)", request.description()),
                );
            }
            if request.kind.is_presentation() {
                let _ = app.emit(
                    events::PRESENTATION_RESOLVED,
                    serde_json::json!({
                        "requestId": request.id,
                        "projectId": project_id,
                        "status": "refused",
                    }),
                );
            } else {
                let _ = app.emit(
                    events::BROKER_RESOLVED,
                    serde_json::json!({
                        "requestId": request.id,
                        "decision": "deny",
                        "auto": true,
                        "reason": message,
                    }),
                );
            }
        }
    }

    let _ = app.emit(
        events::STATE_CHANGED,
        serde_json::json!({ "reason": "requests-enabled-changed" }),
    );
    Ok(project_view(state, &project))
}

#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, project_id: String) -> CmdResult<()> {
    delete_project_impl(&state, project_id)
}

pub fn delete_project_impl(state: &AppState, project_id: String) -> CmdResult<()> {

    state.stop_session_internal(&project_id);
    let mut store = store(&state);
    store.delete_project(&project_id).map_err(fail)
}

/// Delete only the sandbox's DeepCode data, never the project folder.
///
/// The state volume is mounted at `/home/deepcode/.deepcode` and holds DeepCode's sessions,
/// conversation history, attachments, skills and its generated settings. The host project is a
/// bind mount (`root_dir`) and is not touched: this command never passes it to Docker.
#[tauri::command]
pub async fn wipe_project_deepcode_data(
    app: AppHandle,
    project_id: String,
) -> CmdResult<()> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        wipe_project_deepcode_data_impl(&handle, &state, &project_id)
    })
    .await
    .map_err(|err| format!("the DeepCode data could not be wiped: {err}"))?
}

pub fn wipe_project_deepcode_data_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: &str,
) -> CmdResult<()> {
    // Resolve the volume from the store, never from the caller. The caller names a project;
    // the store decides where its data lives.
    let project = store(state).project(project_id).cloned().map_err(fail)?;
    let volume = project.state_volume();
    if !is_deepsand_state_volume(&volume) {
        return Err(format!(
            "refusing to remove '{volume}': it is not a Deepsand state volume"
        ));
    }

    // The same lock a start takes. A start waiting for a tools build has dropped it, so the
    // wipe can take over; stopping bumps the stop clock, which tells that waiting start to
    // abandon instead of starting on the volume that is about to be removed.
    let Some(_guard) = state.begin_start(project_id) else {
        return Err(
            "this project is already starting or being wiped. Give it a moment and try again."
                .to_string(),
        );
    };
    state.stop_session_internal(project_id);
    // Tell the window now, not after the volume removal: the sandbox is already stopped even
    // if Docker then refuses to remove the volume, and a button that still says "running"
    // would have nothing left to press.
    let _ = app.emit(
        events::SESSION_STATUS,
        serde_json::json!({ "projectId": project_id, "status": "stopped" }),
    );

    let docker = state.docker().map_err(fail)?;
    if docker.volume_exists(&volume) {
        docker.volume_remove(&volume).map_err(|err| {
            format!(
                "the sandbox is stopped, but its DeepCode data volume '{volume}' could not be \
                 removed: {err}"
            )
        })?;
    }
    // `docker volume rm` can answer success and still leave the volume when something else
    // holds it. Ask again, because the whole point of this command is that the data is gone.
    if docker.volume_exists(&volume) {
        return Err(format!(
            "the sandbox is stopped, but its DeepCode data volume '{volume}' is still present. \
             Another container may still be using it; restart Docker Desktop and try again."
        ));
    }
    Ok(())
}

/// Only a name this app produces for a session volume may be removed by the wipe command.
fn is_deepsand_state_volume(name: &str) -> bool {
    name.strip_prefix("deepsand-state-")
        .is_some_and(|rest| !rest.is_empty())
}

#[tauri::command]
pub fn path_check(state: State<'_, AppState>, path: String) -> CmdResult<PathCheck> {
    path_check_impl(&state, path)
}

pub fn path_check_impl(state: &AppState, path: String) -> CmdResult<PathCheck> {

    let store = store(&state);
    let guards = store.guards().clone();
    drop(store);

    match paths::canonical_existing_dir(&path) {
        Ok(resolved) => match paths::reject_reason(&resolved, &guards) {
            Some(reason) => Ok(PathCheck {
                allowed: false,
                resolved: Some(resolved.display().to_string()),
                reason: Some(reason),
            }),
            None => Ok(PathCheck {
                allowed: true,
                resolved: Some(resolved.display().to_string()),
                reason: None,
            }),
        },
        Err(err) => Ok(PathCheck { allowed: false, resolved: None, reason: Some(err.to_string()) }),
    }
}

/* ------------------------------------------------------------------------- */
/* Grants                                                                    */
/* ------------------------------------------------------------------------- */

#[tauri::command]
pub fn list_grants(state: State<'_, AppState>, project_id: String) -> CmdResult<Vec<GrantView>> {
    list_grants_impl(&state, project_id)
}

pub fn list_grants_impl(state: &AppState, project_id: String) -> CmdResult<Vec<GrantView>> {

    let store = store(&state);
    Ok(store.active_grants(&project_id).iter().map(GrantView::from).collect())
}

#[tauri::command]
pub fn add_grant(state: State<'_, AppState>, project_id: String, host_path: String, access: Access, label: Option<String>, purpose: Option<String>) -> CmdResult<GrantView> {
    add_grant_impl(&state, project_id, host_path, access, label, purpose)
}

pub fn add_grant_impl(state: &AppState, project_id: String, host_path: String, access: Access, label: Option<String>, purpose: Option<String>) -> CmdResult<GrantView> {

    let mut store = store(&state);
    let grant = store
        .add_grant(
            &project_id,
            &host_path,
            access,
            label.as_deref().unwrap_or_default(),
            purpose.as_deref().unwrap_or_default(),
            GrantSource::User,
        )
        .map_err(fail)?;
    store.append_audit(
        &project_id,
        &format!("ALLOW {} {} -> {} (added by the operator)", grant.access.label(), grant.host_path, grant.container_path),
    );
    Ok(GrantView::from(&grant))
}

#[tauri::command]
pub fn set_grant_access(state: State<'_, AppState>, project_id: String, grant_id: String, access: Access) -> CmdResult<GrantView> {
    set_grant_access_impl(&state, project_id, grant_id, access)
}

pub fn set_grant_access_impl(state: &AppState, project_id: String, grant_id: String, access: Access) -> CmdResult<GrantView> {

    let mut store = store(&state);
    let grant = store.update_grant_access(&project_id, &grant_id, access).map_err(fail)?;
    store.append_audit(
        &project_id,
        &format!("CHANGE {} -> {} ({})", grant.host_path, grant.access.label(), grant.container_path),
    );
    Ok(GrantView::from(&grant))
}

#[tauri::command]
pub fn revoke_grant(state: State<'_, AppState>, project_id: String, grant_id: String) -> CmdResult<()> {
    revoke_grant_impl(&state, project_id, grant_id)
}

pub fn revoke_grant_impl(state: &AppState, project_id: String, grant_id: String) -> CmdResult<()> {

    let mut store = store(&state);
    let grant = store.revoke_grant(&project_id, &grant_id).map_err(fail)?;
    store.append_audit(
        &project_id,
        &format!("REVOKE {} (was {})", grant.host_path, grant.container_path),
    );
    Ok(())
}

#[tauri::command]
pub fn audit_log(state: State<'_, AppState>, project_id: String, limit: Option<usize>) -> CmdResult<Vec<String>> {
    audit_log_impl(&state, project_id, limit)
}

pub fn audit_log_impl(state: &AppState, project_id: String, limit: Option<usize>) -> CmdResult<Vec<String>> {

    let store = store(&state);
    Ok(store.read_audit(&project_id, limit.unwrap_or(200)))
}

/* ------------------------------------------------------------------------- */
/* Plan preview                                                              */
/* ------------------------------------------------------------------------- */

/// Build (and write) the sandbox configuration without starting anything.
/// Build the plan that will run.
///
/// `proxy` and `network_gateway` are passed in rather than derived here, because in
/// restricted mode the proxy has to be *started* before a plan can exist: `plan_run`
/// refuses to produce a restricted plan with no proxy, since a restricted sandbox
/// whose proxy is missing has no egress path at all. Passing them in also means the
/// plan is built once, with the proxy it will actually use.
/// The hosts a sandbox must always be able to reach, whatever its network mode:
/// the model endpoint from the resolved credentials.
///
/// Without this, `none` would mean "nothing at all including your model" and
/// default-deny restricted projects could not reach the API they exist to call.
fn model_hosts(project: &Project, app: &AppSettings) -> Vec<String> {
    let host = credentials::read_host_config();
    let resolved = credentials::resolve(project, app, &host);
    let mut hosts: Vec<String> = allowlist::host_from_url(&resolved.base_url).into_iter().collect();

    // Tool hosts are derived from the selection rather than stored, so switching a
    // tool off removes its domains in the same operation that removes the tool. The
    // search tool is the case that matters: turning it off has to close the API it
    // was reaching, not leave it open from an earlier session.
    let tools = project.effective_tools(app);
    hosts.extend(deepsand_core::tools::hosts_for(Some(&tools)));
    hosts.sort();
    hosts.dedup();
    hosts
}

/// One project's secrets, or `None` when the store cannot be opened.
///
/// A missing keystore is not fatal here: the project simply gets no secrets, which is
/// the same outcome as having none. The UI is where the operator is told why.
fn open_secrets(state: &impl AsAppState, project_id: &str) -> Option<deepsand_core::secrets::Secrets> {
    let data_dir = store(state).data_dir().to_path_buf();
    match deepsand_core::secrets::Secrets::open(&data_dir, project_id) {
        Ok(secrets) => Some(secrets),
        Err(err) => {
            tracing::warn!("secrets unavailable for project {project_id}: {err}");
            None
        }
    }
}

/// The app-wide API key, read from the OS keystore.
///
/// A keystore that is unavailable is not fatal to planning or starting: the
/// host configuration may still supply a key, and the settings panel is where
/// the operator sees why storing one failed.
fn app_api_key(state: &impl AsAppState) -> Option<String> {
    let data_dir = store(state).data_dir().to_path_buf();
    match deepsand_core::secrets::load_app_api_key(&data_dir) {
        Ok(key) => key,
        Err(err) => {
            tracing::warn!("the app-wide API key is unavailable: {err}");
            None
        }
    }
}

/// Every value worth redacting from a file or a message for this project.
///
/// The project's secret store is the source of truth, plus the two places a model key can
/// live: the app-wide key and the project's own override. Values are only ever used in
/// memory; they are not written into a redaction file or handed to the window.
fn redaction_values(state: &impl AsAppState, project_id: &str) -> Vec<String> {
    let mut values = open_secrets(state, project_id)
        .map(|secrets| secrets.values())
        .unwrap_or_default();
    if let Some(key) = app_api_key(state) {
        values.push(key);
    }
    let override_key = store(state)
        .project(project_id)
        .ok()
        .and_then(|project| project.credentials.api_key.clone());
    if let Some(key) = override_key {
        values.push(key);
    }
    if let Some(key) = deepsand_core::credentials::read_host_config().api_key {
        values.push(key);
    }
    values.sort();
    values.dedup();
    values
}

/// The names whose values the in-container redactor should read from its environment.
///
/// Names are not secrets, and the values are already present in the sandbox because the
/// project's secret file was handed to `docker run`. This only tells the CLI which
/// environment entries are credentials rather than unrelated settings.
fn redaction_names(state: &impl AsAppState, project_id: &str) -> Vec<String> {
    open_secrets(state, project_id)
        .and_then(|secrets| secrets.names().ok())
        .unwrap_or_default()
}

/// The model API's addresses, resolved on the host.
///
/// A thin wrapper over the core helper, kept because the call site reads better with the
/// reason attached: a sandbox in `none` or `restricted` mode cannot resolve the name
/// itself, and the client does not use the proxy, so its addresses have to be allowed
/// explicitly.
fn model_endpoints(base_url: &str) -> Vec<String> {
    deepsand_core::allowlist::endpoints_for_url(base_url)
}

/// Wait until the image the sandbox is about to run exists.
///
/// The sandbox cannot run an image that is not there, and `docker run` reports that in the
/// least helpful way there is: it looks the tag up, tries to pull it, and fails with "pull
/// access denied for deepsand/runtime", as though the image were private. Two things leave
/// it unbuilt at this point -- this launch queuing the build behind a "start without
/// tools", and another project with the same tool selection having started the same build
/// -- so the launch waits for the image instead of assuming it.
async fn await_image(
    docker: deepsand_core::docker::Docker,
    image: String,
) -> std::result::Result<(), String> {
    use deepsand_core::docker::{image_wait_step, ImageWait};

    if docker.image_present_within(&image, Docker::START_LEASH) {
        return Ok(());
    }
    tauri::async_runtime::spawn_blocking(move || {
        // Fifteen seconds of grace, then a two-second beat while a build is running, and
        // half an hour before calling it stuck: a tool build on a cold machine is slow.
        let mut grace = 5;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30 * 60);
        let mut said_so = false;
        loop {
            let building = deepsand_core::docker::builds_in_flight()
                .iter()
                .any(|tag| tag == &image);
            match image_wait_step(
                docker.image_present_within(&image, Docker::START_LEASH),
                building,
                grace,
                &image,
            ) {
                ImageWait::Ready => return Ok(()),
                ImageWait::GiveUp(message) => return Err(message),
                ImageWait::Wait => {}
            }
            if building && !said_so {
                said_so = true;
                // Deliberately a log line and not a UI event. `BUILD_LOG` is what tells the
                // window a build is in progress, and a build is what `BUILD_DONE` ends -- so a
                // waiting notice sent that way opened the progress panel with nothing left to
                // close it, and it stayed open after the build it was describing had finished.
                // The build's own events are already driving that panel; this is for the file.
                tracing::info!(%image, "waiting for the image build before starting the sandbox");
            }
            if std::time::Instant::now() >= deadline {
                return Err(format!("{image} was still being built after thirty minutes"));
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
            grace = grace.saturating_sub(1);
        }
    })
    .await
    .map_err(|err| format!("waiting for the image failed: {err}"))?
}

/// What a start that is waiting for an image should do next.
enum ImageWaitOutcome {
    Ready,
    Superseded,
    Failed(String),
}

/// Wait for `image` while its build runs, but abandon the wait if a newer start or a stop
/// supersedes this attempt.
///
/// `await_image` waits on the build alone. A Run that is waiting for a tools build is
/// different: the operator may press "Start now without tools" or Stop, and both mean this
/// attempt must not start a container when the build finally lands. The clocks are checked
/// on the same beat as the image, so the answer arrives within a second rather than after
/// the build.
async fn await_image_or_superseded(
    docker: deepsand_core::docker::Docker,
    image: String,
    app: AppHandle,
    project_id: String,
    attempt: u64,
    stop_before: u64,
) -> ImageWaitOutcome {
    use deepsand_core::docker::{image_wait_step, ImageWait};

    if docker.image_present_within(&image, Docker::START_LEASH) {
        return ImageWaitOutcome::Ready;
    }
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&app);
        let mut grace = 5;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30 * 60);
        loop {
            if state.start_epoch(&project_id) != attempt
                || state.stop_epoch(&project_id) != stop_before
            {
                return ImageWaitOutcome::Superseded;
            }
            let building = deepsand_core::docker::builds_in_flight()
                .iter()
                .any(|tag| tag == &image);
            match image_wait_step(
                docker.image_present_within(&image, Docker::START_LEASH),
                building,
                grace,
                &image,
            ) {
                ImageWait::Ready => return ImageWaitOutcome::Ready,
                ImageWait::GiveUp(message) => return ImageWaitOutcome::Failed(message),
                ImageWait::Wait => {}
            }
            if std::time::Instant::now() >= deadline {
                return ImageWaitOutcome::Failed(format!(
                    "{image} was still being built after thirty minutes"
                ));
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
            grace = grace.saturating_sub(1);
        }
    })
    .await
    .unwrap_or_else(|err| ImageWaitOutcome::Failed(format!("waiting for the image failed: {err}")))
}


fn prepare_plan(
    state: &impl AsAppState,
    project_id: &str,
    resume: bool,
    assume_daemon: bool,
    proxy: Option<&deepsand_core::policy::ProxyEndpoint>,
    network_gateway: Option<String>,
    required_hosts: &[String],
    // The image to plan for, when the caller has already decided which one it means.
    //
    // "Start without tools" runs the image with no tools while the one with them is built
    // behind it, so the plan has to name the image the launch checked for rather than the
    // one the project's tool selection implies. Without this the sandbox asked docker to run
    // a tag that did not exist yet, and the operator was told "pull access denied" for an
    // image that was, at that moment, still being built.
    image_override: Option<&str>,
) -> CmdResult<(RunPlan, ResolvedCredentials, Vec<String>)> {
    let (project, grants, app_settings, data_dir, guards) = {
        let store = store(state);
        store.ensure_project_dirs(project_id).map_err(fail)?;
        (
            {
                // Merge here so the plan, the snapshot and the proxy all agree.
                let project = store.project(project_id).cloned().map_err(fail)?;
                let app = store.settings().clone();
                with_effective_allowlist(&project, &app)
            },
            store.active_grants(project_id),
            store.settings().clone(),
            store.data_dir().to_path_buf(),
            store.guards().clone(),
        )
    };

    // Before anything reads the image: the probe below, the profile check, the snapshot the
    // sandbox reads and the plan itself all have to agree on which image this is. The tag in
    // settings is only the stem the project's tag is derived from, and `image_present` has to
    // mean "this project's image is there", not "some image with that stem is".
    let mut app_settings = container_settings::settings_for_project_modes(&app_settings, &project);
    if let Some(image) = image_override {
        app_settings.image = image.to_string();
    }

    let daemon = match state.app_state().docker() {
        Ok(docker) => docker.probe(&app_settings.image),
        Err(err) => DockerStatus {
            available: false,
            detail: err.to_string(),
            ..DockerStatus::default()
        },
    };
    // A plan is also a probe: keep the cached engine resources fresh for project diagnostics.
    state
        .app_state()
        .note_engine_resources(daemon.memory_mb, daemon.cpus);

    let broker = Broker::new(&data_dir, project_id);
    broker.ensure().map_err(fail)?;

    let host = credentials::read_host_config();

    let stored_key = app_api_key(state);
    let resolved =
        credentials::resolve_with_app_key(&project, &app_settings, &host, stored_key.as_deref());

    let mut sandbox = container_settings::build_sandbox_snapshot(
        &project,
        &grants,
        &project.network,
        broker.open_request_ids(),
        resolved.warnings.clone(),
        &app_settings,
    );

    // The snapshot describes the *image*, not the settings that asked for it. Those can
    // have changed since the image was built -- and an older image may predate the label
    // entirely -- so the label is authoritative and its absence is reported rather than
    // papered over with the configured list.
    let image = app_settings.image.clone();
    sandbox.image = image.clone();
    let labelled = state.app_state().docker().ok();
    let label = labelled
        .as_ref()
        .and_then(|docker| docker.image_label_within(&image, "deepsand.tools", Docker::START_LEASH));
    match label {
        Some(label) => {
            sandbox.tools = label
                .split(',')
                .map(|tool| tool.trim().to_string())
                .filter(|tool| !tool.is_empty())
                .collect();
        }
        None => {
            sandbox.notes.push(
                "The tool and package lists above are what this project is configured to want. \
                 The image itself could not be inspected, so it is not known whether they match \
                 -- run the sandbox and check with `command -v`, rather than trusting the list."
                    .to_string(),
            );
        }
    }
    // No note when this label is absent, unlike the tool list: an image built before packages
    // existed carries none, and "no extra packages" is then the truth rather than a gap. The
    // tool label is the one whose absence means the image could not be read at all, and that
    // note has already been added above.
    if let Some(label) = labelled
        .as_ref()
        .and_then(|docker| docker.image_label_within(&image, "deepsand.packages", Docker::START_LEASH))
    {
        sandbox.packages = label
            .split(',')
            .map(|package| package.trim().to_string())
            .filter(|package| !package.is_empty())
            .collect();
    }
    sandbox.notes.push(
        "The model API key is readable from inside this sandbox, in the DeepCode settings \
         it authenticates with. That is not a boundary this sandbox can hold: the process \
         you control is the process that talks to the model. Treat the key as visible to \
         anything running here."
            .to_string(),
    );
    let grants_snapshot = container_settings::build_grants_snapshot(&project, &grants);
    // Zero means the bridge waits for the operator; the image patch removes the prompt
    // tools' 60 s MCP cap, so a PENDING fallback at 45 s is no longer wanted.
    let mut settings_json =
        container_settings::build_deepcode_settings(&project, &grants, &resolved, &app_settings, 0);
    // Names only. The values stay in the environment file, where the CLI already reads
    // them, and in `env.API_KEY`; this tells the model-request patch which environment
    // entries are credentials rather than ordinary settings.
    let secret_names = redaction_names(state, project_id);
    if !secret_names.is_empty() {
        settings_json["deepsandRedactionNames"] = serde_json::json!(secret_names);
    }

    let project_dir = broker.dirs().state.parent().map(PathBuf::from);
    let config_dir = project_dir
        .as_ref()
        .map(|p| p.join("config"))
        .unwrap_or_else(|| data_dir.join("projects").join(project_id).join("config"));
    let state_dir = broker.dirs().state.clone();

    // Written fresh on every plan, so a deleted secret cannot linger in a file the
    // next container would still be handed.
    let endpoints = model_endpoints(&resolved.base_url);

    let secrets_env_file = open_secrets(state, project_id)
        .and_then(|secrets| {
            secrets
                .write_env_file(&config_dir, &disabled_secrets(state, project_id))
                .ok()
                .flatten()
        });

    container_settings::write_project_config(
        &config_dir,
        &state_dir,
        &settings_json,
        &container_settings::build_agents_md(&project, &grants, &project.network, &resolved, &app_settings),
        &sandbox,
        &grants_snapshot,
        container_settings::operator_skill(&project, &app_settings).as_deref(),
    )
    .map_err(fail)?;
    // The task list the agent reads lives in the read-only state mount, beside sandbox.json
    // and grants.json. Written here as well as on every change so a start always begins with
    // the current queue rather than whatever an earlier session left behind.
    broker
        .write_tasks_snapshot(&project.tasks, app_settings.task_completion_policy)
        .map_err(fail)?;

    let mut warnings: Vec<String> = Vec::new();
    if let Some(instruction) = deepsand_core::diagnostics::instructions(Path::new(&project.root_dir)) {
        if let Some(warning) = instruction.warning() {
            warnings.push(warning);
        }
    }
    let daemon_reachable = daemon.available;
    let docker_status = if assume_daemon && !daemon.available {
        warnings.push(
            "the Docker daemon is not reachable, so this is a preview only. Start Docker Desktop to run it."
                .to_string(),
        );
        DockerStatus { available: true, ..daemon.clone() }
    } else {
        daemon
    };

    let seccomp = seccomp_profile_path(&app_settings);
    if matches!(app_settings.security.seccomp, SeccompProfile::Hardened) && seccomp.is_none() {
        warnings.push(
            "the hardened seccomp profile was requested but runtime/seccomp-hardened.json could not be found."
                .to_string(),
        );
    }

    // The daemon applies the host's copy of the profile, so the copy inside the image is
    // only ever read by an auditor. Refuse to start when the two disagree: a sandbox whose
    // hardening cannot be attributed to the image it is running is a sandbox nobody can
    // audit, and this is exactly the drift R3-A of the escape assessment found.
    if let Some(profile) = seccomp.as_deref() {
        if daemon_reachable {
            verify_seccomp_profile(state.app_state(), &app_settings.image, profile)
                .map_err(|err| fail(err))?;
        }
    }

    let plan = policy::plan_run(&PlanInput {
        project: &project,
        grants: &grants,
        app: &app_settings,
        docker_status: &docker_status,
        data_dir: &data_dir,
        guards: &guards,
        seccomp_host_path: seccomp.as_deref(),
        proxy,
        network_gateway,
        required_hosts,
        secrets_env_file: secrets_env_file.as_deref(),
        model_endpoints: &endpoints,
        // 0 waits for the operator. The image's DeepCode patch exempts the prompt tools
        // from the 60 s MCP call budget, and the bridge withdraws the request if the turn
        // is cancelled. A positive value would return PENDING before the popup is answered.
        mcp_wait_ms: 0,
        resume,
        owner_pid: std::process::id(),
    })
    .map_err(fail)?;

    Ok((plan, resolved, warnings))
}

fn seccomp_profile_path(settings: &AppSettings) -> Option<PathBuf> {
    // One resolver for the runtime tree, shared with the image builder and the headless CLI.
    // This used to be a second search order that looked beside the executable rather than in
    // its `runtime/` subdirectory, which is one of the ways the applied profile and the
    // shipped profile could come from different trees -- R3-A of the escape assessment.
    deepsand_core::seccomp::profile_path(matches!(
        settings.security.seccomp,
        SeccompProfile::Hardened
    ))
}

/// Compare the seccomp profile about to be applied with the digest the image carries.
///
/// The daemon resolves `--security-opt=seccomp=` on the host, so the file inside the image
/// is only ever read by someone auditing it. Nothing compared the two until R3-A of the
/// escape assessment measured a container where the applied profile had the socket-family
/// rules and the shipped profile had none.
///
/// The digest file is cached per image id: reading it means starting a throwaway container,
/// so it happens once per image build rather than once per start. The host profile is
/// re-hashed on every call, because that is cheap and it is the half that can change.
fn verify_seccomp_profile(
    state: &AppState,
    image: &str,
    profile: &Path,
) -> deepsand_core::Result<String> {
    let docker = state.docker()?;
    let Some(image_id) = docker.image_id_within(image, Docker::START_LEASH) else {
        // No image yet, so there is nothing to compare against. `start_session` builds the
        // image before it plans, so this is only reachable from an explicit preview.
        return Ok(String::new());
    };

    let cached = state
        .verified_seccomp
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();

    let digest_file = match cached {
        Some((verified_id, raw)) if verified_id == image_id => raw,
        _ => {
            let raw =
                docker.read_file_from_image(image, deepsand_core::seccomp::IMAGE_DIGEST_PATH)?;
            *state
                .verified_seccomp
                .lock()
                .unwrap_or_else(|poison| poison.into_inner()) = Some((image_id, raw.clone()));
            raw
        }
    };

    deepsand_core::seccomp::verify(profile, &digest_file)
}

#[tauri::command]
pub async fn preview_plan(app: AppHandle, project_id: String) -> CmdResult<PlanPreview> {
    // Async for the same reason docker_status is: the plan touches docker (the live proxy and the
    // seccomp check), and a sync command would run that on the main thread.
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        preview_plan_impl(&state, project_id)
    })
    .await
    .map_err(|err| format!("the plan could not be previewed: {err}"))?
}

pub fn preview_plan_impl(state: &AppState, project_id: String) -> CmdResult<PlanPreview> {

    let required_hosts = {
        let store = store(&state);
        let project = store.project(&project_id).cloned().map_err(fail)?;
        let app = store.settings().clone();
        model_hosts(&project, &app)
    };

    // A running project already has its proxy, and the run path *reuses* that instance
    // rather than starting another, so a preview built with it is the command that will
    // actually run -- same address, same port.
    //
    // Before it is running the address does not exist yet: the port is whatever the kernel
    // hands back when the proxy binds, which is why a plan for a proxied mode is refused
    // rather than shown with an invented port. The refusal used to be a dead end, because
    // this lookup did not happen even after the project was started.
    let live_endpoint = state
        .proxies
        .lock()
        .unwrap()
        .get(&project_id)
        .map(|proxy| proxy.endpoint(PROXY_HOSTNAME));
    let live_gateway = live_endpoint.as_ref().map(|_| PROXY_HOSTNAME.to_string());

    let (plan, resolved, warnings) = prepare_plan(
        &state,
        &project_id,
        false,
        true,
        live_endpoint.as_ref(),
        live_gateway,
        &required_hosts,
        // A preview shows the command for what the project is configured to run.
        None,
    )
    .map_err(|err| {
        // The generic message names an internal component and tells the operator to
        // start the project, which is only useful once they can. Say what is true and
        // what to do about it.
        if err.contains("egress proxy") {
            "This project is in allowlisted network mode and its egress proxy is not running, \
             so the command does not exist yet: the proxy's port is assigned when it starts, \
             and the command has to name it. Start the project once, then ask again -- the \
             proxy it is using will be the one the plan names."
                .to_string()
        } else {
            err
        }
    })?;
    // The command carries `--last` only when the operator starts a *resumable* session, and
    // that is their choice at the button rather than a property of the project, so a preview
    // can only be exact for one of the two. Say which one this is when the other is
    // possible, rather than letting a warning-free preview imply there is only one command.
    let can_resume = state
        .docker()
        .ok()
        .and_then(|docker| gather_launch(&state, &project_id).ok().map(|launch| (docker, launch)))
        .is_some_and(|(docker, launch)| docker.volume_has_session_index(&launch.volume, &launch.image));

    let mut warnings: Vec<String> = warnings.into_iter().chain(plan.warnings.clone()).collect();
    if can_resume {
        warnings.insert(
            0,
            "This project has a session that can be resumed, and Resuming adds `--last` to the \
             command below. This is the command for a fresh start."
                .to_string(),
        );
    }

    Ok(PlanPreview {
        text: plan.describe(),
        warnings,
        mount_count: plan.mounts.len(),
        network_mode: plan.network_mode.clone(),
        image: plan.image.clone(),
        container_name: plan.container_name.clone(),
        credential_provenance: resolved.provenance.clone(),
        api_key_present: resolved.api_key.is_some(),
    })
}

/* ------------------------------------------------------------------------- */
/* Sessions                                                                  */
/* ------------------------------------------------------------------------- */

#[tauri::command]
pub fn session_status(state: State<'_, AppState>, project_id: String) -> CmdResult<SessionStatus> {
    session_status_impl(&state, project_id)
}

pub fn session_status_impl(state: &AppState, project_id: String) -> CmdResult<SessionStatus> {

    let project = store(&state).project(&project_id).cloned().map_err(fail)?;
    let sessions = state.sessions.lock().unwrap();
    Ok(match sessions.get(&project_id) {
        Some(live) => SessionStatus {
            project_id: project_id.clone(),
            running: true,
            starting: state.is_starting(&project_id),
            command_line: Some(live.command_line.clone()),
            container_name: live.container_name.clone(),
            network_mode: live.network_mode.clone(),
            warnings: live.warnings.clone(),
        },
        None => SessionStatus {
            project_id: project_id.clone(),
            running: false,
            starting: state.is_starting(&project_id),
            command_line: None,
            container_name: project.container_name(),
            network_mode: project.network.mode_str().to_string(),
            warnings: Vec::new(),
        },
    })
}

/// How long to wait before bringing back a sandbox whose process exited on its own.
///
/// Long enough for the container name and the PTY to be released, and long enough that a
/// crash loop is a few seconds apart rather than a container start per millisecond.
const AUTO_RESTART_DELAY: Duration = Duration::from_millis(750);

/// A session that stayed up at least this long counts as healthy.
///
/// Its exit is not evidence of a crash loop, so the next restart starts with a fresh budget.
const AUTO_RESTART_HEALTHY_AFTER: Duration = Duration::from_secs(30);

/// Consecutive short-lived sessions before automatic restart gives up.
///
/// Three starts rides out a transient Docker hiccup and is few enough that a sandbox which
/// cannot stay up does not rebuild a container (or an image) for ever.
const AUTO_RESTART_MAX_EARLY_EXITS: u32 = 3;

/// Whether an unexpected exit is worth another start.
///
/// Its own function so the bound can be tested without a daemon; the answer depends only on
/// how many short-lived sessions have already been tried.
fn should_auto_restart(consecutive_early_exits: u32) -> bool {
    consecutive_early_exits <= AUTO_RESTART_MAX_EARLY_EXITS
}

/// Bring back a sandbox whose process exited on its own.
///
/// The wait is not politeness: the container name and the PTY are released by the exit, and a
/// start that races that release fails on the name. `epoch` is the stop clock read *before* the
/// dead session was claimed; if it has moved by the time the wait is over, an explicit stop
/// arrived and it wins. `shutting_down` stops a container being started while the app exits.
fn schedule_auto_restart(app: AppHandle, project_id: String, epoch: u64) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(AUTO_RESTART_DELAY).await;
        let state = app.state::<AppState>();
        if state.shutting_down.load(Ordering::SeqCst)
            || state.stop_epoch(&project_id) != epoch
            || state.is_running(&project_id)
        {
            tracing::info!(
                project = %project_id,
                "automatic restart abandoned: the project was stopped or started by hand"
            );
            return;
        }
        tracing::info!(project = %project_id, "restarting the sandbox after an unexpected exit");
        match start_session_impl(&app, &state, project_id.clone(), Some(true), false).await {
            Ok(_) => tracing::info!(project = %project_id, "the sandbox is running again"),
            Err(err) => {
                // Not retried here: a start that fails before a session exists produces no
                // exit event to retry on. The window shows the error, and an explicit start
                // clears the crash-loop budget.
                tracing::warn!(project = %project_id, %err, "the automatic restart failed");
            }
        }
    });
}

/// Everything needed to start a session, gathered without holding a lock.
struct Launch {
    project: Project,
    container_name: String,
    volume: String,
    image: String,
    root_dir: PathBuf,
}

fn gather_launch(state: &impl AsAppState, project_id: &str) -> CmdResult<Launch> {
    let store = store(state);
    let project = store.project(project_id).cloned().map_err(fail)?;
    // Per-project image, because the tools are baked in and two projects may want different
    // ones. Shared with the plan so the image this builds is the image the plan names.
    let app_settings = container_settings::settings_for_project_modes(store.settings(), &project);
    let image = app_settings.image.clone();
    // The launch record feeds the proxy, so its allowlist has to be the merged one.
    let project = with_effective_allowlist(&project, &app_settings);
    Ok(Launch {
        container_name: project.container_name(),
        volume: project.state_volume(),
        root_dir: PathBuf::from(&project.root_dir),
        project,
        image,
    })
}

#[tauri::command]
pub async fn start_session(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    resume: Option<bool>,
    // Start now, with the tools built behind the session instead of in front of it.
    without_tools: Option<bool>,
) -> CmdResult<SessionStatus> {
    start_session_requested(
        &app,
        &state,
        project_id,
        resume,
        without_tools.unwrap_or(false),
    )
    .await
}

/// Start a session because a person or a remote client asked for it.
///
/// The only difference from `start_session_impl` is the crash-loop budget: an explicit start
/// resets it, while the automatic restart must not -- otherwise a sandbox that cannot stay up
/// would be retried for ever.
pub async fn start_session_requested(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    resume: Option<bool>,
    without_tools: bool,
) -> CmdResult<SessionStatus> {
    state.clear_early_exits(&project_id);
    start_session_impl_with(app, state, project_id, resume, without_tools, false).await
}

/// Whether a failed start is just the tail of an image build failure whose detail the build
/// thread already announced through `BUILD_DONE`. A second error box would say the same
/// thing with less information.
fn start_failure_is_build_failure(err: &str) -> bool {
    err.starts_with("the runtime image for this project")
        && (err.contains("could not be built") || err.contains("was not built"))
        && !err.contains("still being built")
}

/// Start a session, telling the window first and last.
///
/// `start_session_requested` is not the only caller: the automatic restart after an unexpected
/// exit and the resume-on-launch both come here directly. They used to be invisible, so
/// `begin_start` held the project while every Run button looked idle, and a second click got
/// "already starting" with no explanation. The window re-reads `ProjectView::starting` on this
/// event, and a background failure carries its detail so it is not only a log line.
///
/// `report_failure` is false for a foreground caller: it receives the rejection as a command
/// result and is the one that shows the error box. Including the same text in the event too
/// was how every failed Run produced two identical error boxes at once.
pub async fn start_session_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    resume: Option<bool>,
    without_tools: bool,
) -> CmdResult<SessionStatus> {
    start_session_impl_with(app, state, project_id, resume, without_tools, true).await
}

async fn start_session_impl_with(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    resume: Option<bool>,
    without_tools: bool,
    report_failure: bool,
) -> CmdResult<SessionStatus> {
    let _ = app.emit(
        events::SESSION_STATUS,
        serde_json::json!({ "projectId": project_id, "status": "starting" }),
    );
    let result =
        start_session_impl_inner(app, state, project_id.clone(), resume, without_tools).await;
    // Emitted after the inner function has returned, which is after `StartGuard` dropped: the
    // project list read in response can no longer see `starting: true`. Emitting it before the
    // guard dropped is the bug that left the buttons greyed out after a successful start.
    let payload = match &result {
        // A superseded start returns the newer attempt's status rather than an error, so the
        // event is derived from what the session actually became, not from `Ok`.
        Ok(status) if status.starting => {
            serde_json::json!({ "projectId": project_id, "status": "starting" })
        }
        Ok(status) if status.running => {
            serde_json::json!({ "projectId": project_id, "status": "running" })
        }
        Ok(_) => serde_json::json!({ "projectId": project_id, "status": "stopped" }),
        // Losing the start lock to a start that is already running is not a failure the
        // operator needs a box for: that start owns the event stream and will announce its own
        // outcome. A toast here would say "could not start" about a sandbox that is coming up.
        Err(err) if err.contains("already starting") => {
            serde_json::json!({ "projectId": project_id, "status": "starting" })
        }
        // The build already produced `BUILD_DONE` with its full detail; this is only the
        // start path noticing the image never arrived.
        Err(err) if start_failure_is_build_failure(err) => {
            serde_json::json!({ "projectId": project_id, "status": "stopped" })
        }
        // The caller owns this failure and will show one error box for it.
        Err(_) if !report_failure => {
            serde_json::json!({ "projectId": project_id, "status": "stopped" })
        }
        Err(err) => serde_json::json!({
            "projectId": project_id,
            "status": "stopped",
            "error": err,
        }),
    };
    let _ = app.emit(events::SESSION_STATUS, payload);
    result
}

async fn start_session_impl_inner(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
    resume: Option<bool>,
    without_tools: bool,
) -> CmdResult<SessionStatus> {
    // Serialise starts. Two overlapping ones would each stop the other's half-built
    // container and then both run, and the second would fail on the container name.
    let mut _start_guard = if without_tools {
        // The skip button can arrive a hair before the Run it replaces lets go of the lock:
        // that Run emits its "building" line after dropping it, but the window may already
        // show the button from an earlier event. Give it a moment rather than refusing the
        // button the operator just pressed.
        let started = std::time::Instant::now();
        loop {
            if let Some(guard) = state.begin_start(&project_id) {
                break guard;
            }
            if started.elapsed() >= std::time::Duration::from_secs(5) {
                return Err(
                    "this project is already starting. Give the sandbox a moment to come up \
                     before starting it again."
                        .to_string(),
                );
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    } else {
        let Some(guard) = state.begin_start(&project_id) else {
            return Err(
                "this project is already starting. Give the sandbox a moment to come up before \
                 starting it again."
                    .to_string(),
            );
        };
        guard
    };
    // Every start gets a clock of its own. A start that is waiting for a build re-acquires
    // the lock below and checks this value: a newer start (the skip button, or another Run)
    // means this one must return instead of starting a container the operator replaced.
    let attempt = state.bump_start_epoch(&project_id);

    // The second idle stage stops Docker Desktop when no sandbox exists. A Run is the
    // operator asking for it back, so wake it before anything else tries to talk to the
    // engine. The start lock is already held, so the window shows one "Starting..." state for
    // the whole wake-and-launch rather than a button with nothing behind it.
    // A stopped or unavailable Docker Desktop is not a failure: a Run is the operator asking
    // for it back, so try to start it before anything else talks to the engine. A remembered
    // wedge is the exception -- that is a daemon that was already found unwell, and the restart
    // control is the right answer there rather than another silent start attempt. The start lock
    // is already held, so the window shows one "Starting..." state for the whole launch.
    let idle_stopped = state.idle_docker_stopped();
    let (needs_start, start_reason) = if idle_stopped {
        (true, "docker-idle-wake")
    } else {
        let status = docker_status_impl(state)?;
        let wedged = state
            .runtime_wedged
            .load(std::sync::atomic::Ordering::SeqCst);
        let unavailable = !status.available && !wedged;
        (
            status.stopped || unavailable,
            if status.stopped {
                "docker-stopped-for-run"
            } else {
                "docker-unavailable-for-run"
            },
        )
    };
    if needs_start {
        tracing::info!(
            idle_marker = idle_stopped,
            reason = start_reason,
            "Docker Desktop is unavailable; starting it for this run"
        );
        start_docker_runtime_impl(state).map_err(|err| {
            format!("Docker Desktop could not be started for this run: {err}")
        })?;
        let _ = app.emit(
            events::STATE_CHANGED,
            serde_json::json!({ "reason": start_reason }),
        );
    }

    // A session may already be live; stop it first so start is idempotent.
    state.stop_session_internal(&project_id);
    let stop_before = state.stop_epoch(&project_id);

    let mut launch = gather_launch(&state, &project_id)?;
    tracing::info!(image = %launch.image, "start: launch gathered");
    log_runtime_tree();

    let docker = state.docker().map_err(fail)?;
    tracing::info!("start: docker located");
    docker
        .volume_create_within(&launch.volume, Docker::START_LEASH)
        .map_err(|err| {
            let detail = err.to_string();
            // A volume call that gave no answer is Docker, not this project. Remembering that is
            // what makes `docker_status` offer the restart instead of leaving the operator with
            // an error box and nothing to press.
            if detail.contains("gave no answer within") {
                state
                    .app_state()
                    .runtime_wedged
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
            format!("could not create the session volume: {detail}")
        })?;

    // Started without waiting for the tools: the sandbox runs on the image with no tools in it,
    // and the image this project actually wants is built behind it. What arrives later is copied
    // into the running container -- the compiled binaries and the npm globals, which are the ones
    // that take minutes. An apt package is a set of files in several places and cannot arrive
    // this way, so a selection containing one still needs a restart.
        tracing::info!("start: image ready");
if without_tools {
        let settings =
            container_settings::settings_for_project(store(&state).settings(), Some(&[] as &[String]), &[]);
        launch.image = settings.image;
    }

    // The cache the resolved version lives in, and the place a failed refresh is recorded.
    // Owned, because both are needed again after the awaits below.
    let data_dir = data_dir_of(state);

    // The version this release pins, given to whatever build this start causes: the first build
    // of a missing image, or a refresh of an existing one. No registry round-trip is on this
    // path; a release that followed npm could break on the day upstream changed a bundle the
    // patches target.
    //
    // It is checked even for the minimal "start now without tools" image: that image is a runway
    // for the real build, and a checkout with no pin would fail there anyway. Failing here says
    // so before a container exists.
    let pinned = crate::cli_refresh::pinned_version().ok_or_else(|| {
        "no DeepCode CLI version is pinned: runtime/deepcode-version.txt is missing, empty or \
         names a channel. Run `npm run pin:deepcode` and rebuild."
            .to_string()
    })?;
    let cli_version = if without_tools { None } else { Some(pinned) };

    // The first Run for a tool selection has no image yet. Build it here rather than
    // refusing: "run this project" plainly means "make it runnable", and the operator
    // should not have to discover a separate build button first.
        tracing::info!("start: checking the image");
if !docker.image_present_within(&launch.image, Docker::START_LEASH) {
        // `build_runtime_image_impl` starts the build on its own thread and returns at once.
        // Treating that return as the build's outcome is what made a first Run look finished
        // while the image it was about to start did not exist yet: the runtime check below ran
        // against a missing image and refused. The build thread owns `BUILD_DONE`; this path
        // must not emit one.
        //
        // Letting go of the start lock while waiting is deliberate. Waiting for a build is not
        // starting a container, and the "Start now without tools" button has to be able to take
        // over. The re-acquire below is what protects the container start.
        drop(_start_guard);
        let image = launch.image.clone();
        let _ = app.emit(
            events::BUILD_LOG,
            serde_json::json!({ "line": format!("Building {image} for the first time. This happens once per tool selection.") }),
        );
        if let Err(err) =
            build_runtime_image_impl(app, state, Some(project_id.clone()), None, without_tools, cli_version.clone())
        {
            // A synchronous failure means no build thread was started. If another build is
            // already running, its own `BUILD_DONE` is the one that reports the outcome.
            let still_building = state
                .building
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .contains(&image);
            if !still_building {
                let _ = app.emit(
                    events::BUILD_DONE,
                    serde_json::json!({ "ok": false, "detail": err.clone() }),
                );
            }
            return Err(format!(
                "the runtime image for this project could not be built, so the sandbox cannot start: {err}"
            ));
        }

        // Wait for the image itself, not for the function that asked for the build. The
        // clocks make this wait abandonable: "Start now without tools" or Stop supersedes it.
        match await_image_or_superseded(
            docker.clone(),
            image,
            app.clone(),
            project_id.clone(),
            attempt,
            stop_before,
        )
        .await
        {
            ImageWaitOutcome::Ready => {}
            ImageWaitOutcome::Superseded => {
                return session_status_impl(state, project_id.clone());
            }
            ImageWaitOutcome::Failed(err) => {
                return Err(format!(
                    "the runtime image for this project was not built, so the sandbox cannot start: {err}"
                ));
            }
        }

        // Re-acquire the start lock now that a container is actually about to run, and check
        // the clocks again after acquiring: a skip start may have come and gone while this
        // attempt was waiting.
        let Some(guard) = state.begin_start(&project_id) else {
            return session_status_impl(state, project_id.clone());
        };
        _start_guard = guard;
        if state.start_epoch(&project_id) != attempt
            || state.stop_epoch(&project_id) != stop_before
        {
            return session_status_impl(state, project_id.clone());
        }
    }

    // The image exists. Is its CLI the version npm just told us about? If not, rebuild it now,
    // before a container is created -- this is the last moment at which a newer CLI can be
    // installed, and the one the operator never has to hear a prompt about.
    if let Some(version) = cli_version.clone() {
        if let Some(installed) = crate::cli_refresh::outdated(&docker, &launch.image, &version, &data_dir) {
            let _ = app.emit(
                events::BUILD_LOG,
                serde_json::json!({ "line": format!(
                    "Updating the DeepCode CLI in {} from {} to {version} before the sandbox starts.",
                    launch.image,
                    installed.as_deref().unwrap_or("an older build"),
                )}),
            );
            // Waiting for a build is not starting a container: let go of the lock, as the
            // first-build path above does, so a stop or a newer start can take over.
            drop(_start_guard);
            let outcome = crate::cli_refresh::refresh(
                app,
                state,
                &docker,
                &project_id,
                &launch.image,
                &version,
                &data_dir,
                attempt,
                stop_before,
            )
            .await;
            let Some(guard) = state.begin_start(&project_id) else {
                return session_status_impl(state, project_id.clone());
            };
            _start_guard = guard;
            if state.start_epoch(&project_id) != attempt
                || state.stop_epoch(&project_id) != stop_before
            {
                return session_status_impl(state, project_id.clone());
            }
            match outcome {
                crate::cli_refresh::Refresh::Done => {
                    tracing::info!(image = %launch.image, %version, "the DeepCode CLI was updated before the start")
                }
                crate::cli_refresh::Refresh::Failed(why) => {
                    // Never a reason to refuse the start: an older CLI still runs, and the
                    // operator is better served by a sandbox than by an error about npm.
                    tracing::warn!(image = %launch.image, error = %why, "the DeepCode CLI was not updated");
                    let _ = app.emit(
                        events::BUILD_LOG,
                        serde_json::json!({ "line": format!("{why}. Starting with the CLI the image already has.") }),
                    );
                }
                crate::cli_refresh::Refresh::Superseded => {
                    return session_status_impl(state, project_id.clone())
                }
            }
        }
    }

    if without_tools {
        // Recorded against the image the project actually wants, because that is what the build
        // knows when it finishes.
        //
        // Cloned out of the guard rather than read through it: `store(&state)` locks, the lock is
        // not re-entrant, and `settings_for_project` below needs it again on this thread.
        let (tools, packages) = {
            let guard = store(&state);
            let project = guard.project(&project_id).map_err(fail)?;
            (
                Some(project.effective_tools(guard.settings())),
                project.packages.clone(),
            )
        };
        let wanted = container_settings::settings_for_project(
            store(&state).settings(),
            tools.as_deref(),
            &packages,
        )
        .image;
        {
            let mut queue = state.tools_arriving.lock().unwrap_or_else(|p| p.into_inner());
            queue.entry(wanted.clone()).or_default().push(project_id.clone());
        }
        let handle = app.clone();
        let for_build = project_id.clone();
        let image_for_log = wanted;
        std::thread::spawn(move || {
            // A short wait for the sandbox to exist, because the tools are copied into it. A few
            // seconds of polling is cheaper than threading a callback through the rest of the
            // start path, and the build takes minutes anyway.
            for _ in 0..60 {
                let running = {
                    let state = tauri::Manager::state::<AppState>(&handle);
                    let sessions = state.sessions.lock().unwrap_or_else(|p| p.into_inner());
                    sessions.contains_key(&for_build)
                };
                if running {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            let _ = handle.emit(
                events::BUILD_LOG,
                serde_json::json!({ "line": format!("Building {image_for_log} while the sandbox runs.") }),
            );
            let state = tauri::Manager::state::<AppState>(&handle);
            // The same pin every other build uses. This thread is behind the running sandbox,
            // so there is nothing to wait for.
            let cli_version = crate::cli_refresh::pinned_version();
            let _ = build_runtime_image_impl(
                &handle,
                &state,
                Some(for_build),
                None,
                false,
                cli_version,
            );
        });
    }

    // Can the container runtime start a container at all? `docker version` answers even while
    // `docker run` hangs, so this is the only honest test of the wedge -- and it belongs here,
    // after the image is known to exist, because a probe against a missing image would blame
    // the runtime for a missing image.
    //
    // The verdict is *remembered* rather than acted on: it is what makes `docker_status` say the
    // runtime is not answering, which is what puts the window's restart control in front of the
    // operator. Restarting Docker Desktop is the operator's call and not the app's -- it ends every
    // container on the machine, including work that has nothing to do with Deepsand -- and the
    // button that does it also retries this start. `docker_status_watched` clears the verdict by
    // itself if the runtime recovers on its own.
    if let Err(reason) = docker.runtime_check(&launch.image) {
        state.app_state().runtime_wedged.store(true, std::sync::atomic::Ordering::SeqCst);
        return Err(format!(
            "Docker Desktop is running, but its container runtime is not answering: {reason}. \
             Restart Docker Desktop, then try again."
        ));
    }
    state.app_state().runtime_wedged.store(false, std::sync::atomic::Ordering::SeqCst);
    tracing::info!("start: deciding whether to resume");
let wants_resume = resume.unwrap_or(true);
    let can_resume = wants_resume && docker.volume_has_session_index(&launch.volume, &launch.image);
    // Decide before the new CLI starts whether `/continue` is wanted. The DeepCode session
    // index says whether the conversation `--last` will open is unfinished: a completed task
    // must not spend a model turn being told to continue, and a waiting state belongs to an
    // operator answer. A restored popup in the request spool already owns the conversation
    // and its answer is the continuation, so `/continue` must not be queued beside it. A
    // manual stop is honoured even when the status still says processing. An unreadable state
    // skips the automatic turn rather than guessing.
    let auto_continue_allowed = if can_resume {
        let global_auto_continue = store(&state).settings().auto_continue_on_start;
        if !launch.project.auto_continues_on_start(global_auto_continue) {
            false
        } else {
            let broker = state.broker(&project_id);
            let gui_prompt_pending = left_on_gui_prompt(&state, &broker, &project_id);
            let replay_queued = broker.has_replays();
            let manual_stop = broker.manual_stop_set();
            match docker.volume_session_index(&launch.volume, &launch.image) {
                Ok(Some(index)) => match deepsand_core::deepcode_state::latest_session_status(&index)
                {
                    Ok(status) => {
                        match deepsand_core::deepcode_state::auto_continue_skip(
                            status.as_deref(),
                            gui_prompt_pending,
                            replay_queued,
                            manual_stop,
                        ) {
                            None => {
                                tracing::info!(
                                    project = %project_id,
                                    status = ?status,
                                    "the resumed DeepCode session is unfinished; /continue will be queued"
                                );
                                true
                            }
                            Some(skip) => {
                                tracing::info!(
                                    project = %project_id,
                                    status = ?status,
                                    ?skip,
                                    "skipping automatic /continue"
                                );
                                false
                            }
                        }
                    }
                    Err(err) => {
                        tracing::warn!(
                            project = %project_id,
                            error = %err,
                            "could not read the DeepCode session state; skipping automatic /continue"
                        );
                        false
                    }
                },
                Ok(None) => {
                    tracing::info!(
                        project = %project_id,
                        "no DeepCode session index was found; skipping automatic /continue"
                    );
                    false
                }
                Err(err) => {
                    tracing::warn!(
                        project = %project_id,
                        error = %err,
                        "could not read the DeepCode session state; skipping automatic /continue"
                    );
                    false
                }
            }
        }
    } else {
        false
    };

    // Restricted egress: the allowlisting proxy has to exist BEFORE the plan is
    // built, because a restricted plan without a proxy is refused outright. This is
    // the order the code needs; getting it backwards means restricted mode can never
    // start at all.
        tracing::info!(network = %launch.project.network_name(), "start: setting up egress");
let mut restricted_proxy: Option<(deepsand_core::policy::ProxyEndpoint, String)> = None;
    let required_hosts = {
        let store = store(&state);
        let app = store.settings().clone();
        model_hosts(&launch.project, &app)
    };

    // `none` and `restricted` both run behind the proxy. `none` reaches the model
    // endpoint and nothing else; `restricted` adds whatever the project allows.
    if launch.project.network.uses_proxy() {
        let mut allow: Vec<String> = if launch.project.network.honours_allowlist() {
            // Effective, not the raw list: the operator's permanent refusals are deny
            // rules, and starting the proxy without them would leave a blocked host
            // reachable until the next restart.
            launch.project.effective_allowlist()
        } else {
            Vec::new()
        };
        allow.extend(required_hosts.iter().cloned());
        // The per-project network is still created, because it keeps projects on
        // separate bridges. It is no longer where the proxy listens.
        let network = launch.project.network_name();
        {
            let docker = docker.clone();
            let network = network.clone();
            tauri::async_runtime::spawn_blocking(move || docker.network_ensure(&network))
                .await
                .map_err(|err| err.to_string())?
                .map_err(fail)?;
        }

        // Bind to the *host* loopback, not the project network's bridge gateway.
        //
        // On a native Linux daemon the bridge gateway (172.x.0.1) is an address on
        // the host, so binding there works. On Docker Desktop that bridge is inside
        // the Linux VM and the host has no interface on it, so the bind fails with
        // WSAEADDRNOTAVAIL (10049) and restricted mode cannot start at all.
        //
        // Loopback is an address the host really owns, and the container reaches it
        // through `host.docker.internal`, which Docker Desktop forwards to the host.
        // The port is ephemeral (the proxy binds :0) and is passed to the sandbox in
        // DEEPSAND_PROXY_ADDR, so there is no port to reserve.
        let bind: std::net::IpAddr = std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);

        // An already-running proxy is reused rather than replaced, so starting a
        // stopped session does not break a proxy another client is using.
        let existing = state.proxies.lock().unwrap().get(&project_id).cloned();
        let proxy = match existing {
            Some(proxy) => {
                proxy.set_allowlist(allow.clone()).await;
                proxy
            }
            None => {
                let started = EgressProxy::start(ProxyConfig {
                    bind,
                    allow: allow.clone(),
                    ..ProxyConfig::default()
                })
                .await
                .map_err(fail)?;
                let started = Arc::new(started);
                state
                    .proxies
                    .lock()
                    .unwrap()
                    .insert(project_id.clone(), Arc::clone(&started));
                started
            }
        };
        restricted_proxy = Some((
            proxy.endpoint(PROXY_HOSTNAME),
            PROXY_HOSTNAME.to_string(),
        ));
    }

    let (plan, resolved, mut warnings) = prepare_plan(
        &state,
        &project_id,
        can_resume,
        false,
        restricted_proxy.as_ref().map(|(endpoint, _)| endpoint),
        restricted_proxy.as_ref().map(|(_, gateway)| gateway.clone()),
        &required_hosts,
        // The image this launch checked for, which is the no-tools one when the operator
        // asked to start without tools.
        Some(launch.image.as_str()),
    )?;
    // Warnings used to exist only in the Activity tab's plan preview and in the returned
    // `SessionStatus`, which the terminal does not show. A limit that was reduced to fit the
    // engine is exactly the kind of thing that must be in the log when somebody later asks why
    // the sandbox has less memory than the project asked for. `plan.warnings` carries the
    // fitted-limit and any other plan-time notices; merge them here so both the log and the
    // status carry the same list.
    warnings.extend(plan.warnings.iter().cloned());
    for warning in &warnings {
        tracing::warn!(project = %project_id, "start: {warning}");
    }

        tracing::info!("start: plan ready; probing the mounts");
// Preflight: can the container actually read the host directories it is
    // about to mount?
    //
    // Docker Desktop must register every host path it is asked to bind-mount, and
    // when that registration is missing or its IPC call times out the mount does
    // NOT fail -- the directory appears inside the container but every entry in it
    // appears as a zero-length directory. DeepCode would then start against an
    // apparently empty workspace, with no credentials and no sandbox description,
    // and nothing would say why. Refusing here, with the explanation, is far
    // kinder than starting a sandbox that silently cannot work.
    // Container deletion and the sharing probe are serialised by `cleanup_gate`: a sweep
    // already removing a bind-mounted container finishes before the probe starts, and a sweep
    // that begins while this start holds `begin_start` sees `any_starting()` and skips.
    let _probe_gate = state.cleanup_gate();
    for mount in plan.mounts.iter().filter(|m| {
        !m.volume
            && (m.kind.must_be_read_only()
                || matches!(m.kind, MountKind::Workspace | MountKind::Grant))
    }) {
        let dir = std::path::PathBuf::from(&mount.source);
        let check = docker.check_host_sharing(&dir, &plan.image);
        if !check.ok {
            // A probe nobody answered is the sticky unhealthy state, not a directory problem:
            // recording it here is what makes the window show the restart control, instead of
            // leaving the operator with a sentence about file sharing and nothing to press.
            // `docker_status_watched` keeps re-checking, so it clears itself when Docker recovers,
            // and the button retries this start once the operator has pressed it.
            if check.unanswered {
                state
                    .app_state()
                    .runtime_wedged
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
            return Err(format!(
                "The {:?} directory {} cannot be read by a container.\n\n{}",
                mount.kind,
                dir.display(),
                check.detail
            ));
        }
    }
    drop(_probe_gate);

        tracing::info!("start: mounts verified; checking credentials");
if resolved.api_key.is_none() {
        return Err(
            "no API key is configured for this project, so the sandboxed DeepCode would refuse to start. Add one \
             in Settings, or configure ~/.deepcode/settings.json."
                .to_string(),
        );
    }

    let command_line = format!(
        "{} {}",
        docker.program().display(),
        plan.args.join(" ")
    );

    // A container can outlive the app that created it: `--rm` fires when the
    // container exits, so one left running by a killed Deepsand holds this name
    // forever. Freeing it here is the difference between "Run" working and an error
    // the operator can do nothing about.
    if let Some(previous) = docker.reclaim_container_name(&launch.container_name) {
        warnings.push(format!(
            "cleared a sandbox container left over from a previous run of this project ({previous})"
        ));
    }

    // The sandbox cannot run an image that is not there, and `docker run` reports that in the
    // least helpful way there is -- it looks the tag up, tries to pull it, and fails with
    // "pull access denied for deepsand/runtime", as though the image were private. Two things
    // leave it unbuilt at this moment: this launch queuing the build behind a "start without
    // tools", and another project with the same tool selection starting the same build. So
    // the launch waits for the image rather than assuming it.
    // If that image is not there yet, the window is told, so a build that takes minutes looks
    // like a build instead of like a launch that has stopped. Paired: the second event, with
    // no image, clears it whether the wait worked or gave up.
    let waiting = !docker.image_present_within(&launch.image, Docker::START_LEASH);
    if waiting {
        let _ = app.emit(
            events::BUILD_WAIT,
            serde_json::json!({ "image": launch.image.clone() }),
        );
    }
    let waited = await_image(docker.clone(), launch.image.clone()).await;
    if waiting {
        let _ = app.emit(events::BUILD_WAIT, serde_json::json!({ "image": null }));
    }
    if let Err(err) = waited {
        return Err(format!(
            "the runtime image for this project was not built, so the sandbox cannot start: {err}"
        ));
    }
    let life = Arc::new(SessionLife::default());
    let started_at = Instant::now();
    let session = start_container(
        &app,
        &project_id,
        &docker,
        &launch,
        plan.args.clone(),
        warnings.clone(),
        life.clone(),
    )?;

    state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(
            project_id.clone(),
            LiveSession {
                session,
                container_name: launch.container_name.clone(),
                network_mode: launch.project.network.mode_str().to_string(),
                warnings: warnings.clone(),
                command_line: command_line.clone(),
                life: life.clone(),
                started_at,
            },
        );
    // The last line before the terminal is handed over. Without it a start that gets as far as
    // `Session::spawn` has no log entry saying it came back, so a window that stays on
    // "Starting..." cannot be told apart from a container that is merely slow to paint.
    tracing::info!(
        project = %project_id,
        container = %launch.container_name,
        elapsed_ms = started_at.elapsed().as_millis() as u64,
        "start: session registered"
    );

    // The container may have asked the terminal a question while it was starting -- `docker
    // run -t` waits on a cursor-position reply before it settles -- and the answer was held
    // because there was no session to give it to. Deliver it now, with no map lock held.
    let early = state.take_early_input(&project_id);
    if !early.is_empty() {
        let writer = state
            .sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(&project_id)
            .map(|live| live.session.writer());
        if let Some(writer) = writer {
            use std::io::Write as _;
            let mut writer = writer.lock().unwrap_or_else(|p| p.into_inner());
            if writer.write_all(&early).is_ok() {
                let _ = writer.flush();
            }
        }
    }

    // The process can be gone before its session is registered: the waiter runs as soon as
    // the PTY exists, and `start_container` only returns after that. If it is already dead,
    // take it back out -- a dead session left in the map is a terminal that looks live and
    // answers nothing -- and make the restart decision the waiter would have made. Whichever
    // side claims the session schedules at most one restart.
    if life.exited.load(Ordering::SeqCst) {
        // Read the stop clock before claiming: a Stop that lands after the claim still bumps
        // it, and the scheduled restart then abandons itself.
        let epoch = state.stop_epoch(&project_id);
        if state.take_session_if_current(&project_id, &life).is_some() {
            let healthy = started_at.elapsed() >= AUTO_RESTART_HEALTHY_AFTER;
            if should_auto_restart(state.note_early_exit(&project_id, healthy)) {
                schedule_auto_restart(app.clone(), project_id.clone(), epoch);
            } else {
                tracing::error!(
                    project = %project_id,
                    "the sandbox exits before it can start; not restarting it again"
                );
                state.stop_session_internal(&project_id);
            }
        }
        let _ = app.emit(
            events::SESSION_STATUS,
            serde_json::json!({ "projectId": project_id, "status": "stopped" }),
        );
        return Ok(SessionStatus {
            project_id,
            running: false,
            starting: false,
            command_line: Some(command_line),
            container_name: launch.container_name,
            network_mode: launch.project.network.mode_str().to_string(),
            warnings,
        });
    }

    start_broker(app, state, &project_id);
    // An answer to a restored popup may have been queued while no session existed (or while
    // a grant was rebuilding one). Deliver it now that the resumed CLI is on screen.
    if state.broker(&project_id).has_replays() {
        // The replay may have been queued by the previous process; re-establish the input hold
        // from the moment the resumed session is running, before the operator can type.
        state.begin_replay_input(&project_id);
        spawn_replay_flush(app.clone(), project_id.clone(), false);
    } else if auto_continue_allowed {
        // A start that resumed an earlier conversation normally means "continue the work",
        // unless the DeepCode state showed the task already complete or waiting on the
        // operator. A restored popup or an already-queued answer still wins, and
        // `queue_auto_continue` refuses in both cases.
        if queue_auto_continue(app, state, &project_id) {
            tracing::info!(
                project = %project_id,
                "queued /continue for the started project"
            );
        }
    }

    let _ = app.emit(
        events::SESSION_STATUS,
        serde_json::json!({ "projectId": project_id, "status": "running" }),
    );

    Ok(SessionStatus {
        project_id,
        running: true,
        starting: false,
        command_line: Some(command_line),
        container_name: launch.container_name,
        network_mode: launch.project.network.mode_str().to_string(),
        warnings,
    })
}

/// Turn Docker's container-name conflict into something the operator can act on.
///
/// It should now be unreachable -- the name is reclaimed before every run -- so if it
/// appears it means something outside Deepsand created a container with this name, and
/// saying so is more useful than repeating Docker's own message.
fn explain_run_failure(container_name: &str, message: String) -> String {
    if message.contains("is already in use by container") {
        return format!(
            "a container named '{container_name}' already exists and could not be cleared. Run \
             `docker rm -f {container_name}` in a terminal, then try again. This usually means another \
             Deepsand window is using the same project.\n\n{message}"
        );
    }
    message
}

/// Start the container.
///
/// Deliberately does nothing after spawning. An earlier version polled for the
/// container before returning, to catch a name conflict reactively; that starved the
/// terminal handshake -- `docker run -t` waits for the terminal to answer `ESC[6n`,
/// xterm.js supplies that answer, and the frontend only starts pumping once this
/// command has returned -- so the container was never created at all and the start took
/// seventeen seconds. The pre-flight reclaim below is what clears a taken name, and it
/// runs before anything the terminal needs.
fn start_container(
    app: &AppHandle,
    project_id: &str,
    docker: &Docker,
    launch: &Launch,
    args: Vec<String>,
    warnings: Vec<String>,
    life: Arc<SessionLife>,
) -> CmdResult<Session> {
    spawn_session(app, project_id, docker, launch, args, warnings, life)
        .map_err(|err| explain_run_failure(&launch.container_name, err))
}

/// Docker's wording for "that name is in use". Matched on the fragment rather than the
/// whole sentence, which varies with the Docker version.
///
/// Only reached when the *spawn* fails, which a name conflict does not do -- see
/// `start_container`. Kept because it costs nothing and covers a Docker that behaves
/// differently from the one this was written against.
#[allow(dead_code)]
fn is_name_conflict(message: &str) -> bool {
    message.contains("is already in use by container")
}

fn spawn_session(
    app: &AppHandle,
    project_id: &str,
    docker: &Docker,
    launch: &Launch,
    args: Vec<String>,
    warnings: Vec<String>,
    life: Arc<SessionLife>,
) -> CmdResult<Session> {
    let _ = warnings;
    {
        let state = tauri::Manager::state::<AppState>(app);
        // A new CLI process starts its own idle clock, and the report left by the previous one
        // (or by a previous run of this project) must not make it look quiet before it paints.
        state.note_user_input(project_id);
        let broker = state.broker(project_id);
        broker.clear_activity();
        // The Agents tab must not show the previous CLI's tree, and an old focus request must
        // not switch the new process the moment its prompt appears.
        broker.clear_agents_snapshot();
        broker.clear_agent_focus();
        // Anything already in the request spool predates this CLI process, so its MCP call is
        // gone whatever happened to the previous process. A clean stop writes the deferred
        // sidecar, but a crash or a killed app does not; marking them here is what guarantees
        // the operator's answer to a restored popup becomes a replay turn instead of being
        // written and forgotten.
        match broker.mark_open_deferred() {
            Ok(count) if count > 0 => tracing::info!(
                project = %project_id,
                count,
                "marked restored requests for replay"
            ),
            Ok(_) => {}
            Err(err) => tracing::warn!(
                project = %project_id,
                error = %err,
                "could not mark restored requests for replay"
            ),
        }
    }
    let output_app = app.clone();
    let output_project = project_id.to_string();
    let exit_app = app.clone();
    let exit_project = project_id.to_string();
    let exit_life = life.clone();

    // One producer, two consumers: the desktop webview listens on Tauri's event
    // channel, and any remote SSE subscriber reads the broadcast channel. Both get
    // the identical payload from this one place, so the two views cannot drift.
    let event_tx = { tauri::Manager::state::<AppState>(app).remote_events.clone() };

    // Redaction happens here, at the one point session output leaves the host, so it
    // covers the desktop terminal and any remote subscriber identically.
    //
    // It works per chunk. A PTY read can split arbitrarily, so a secret straddling a
    // chunk boundary could in principle slip through; the values are also fixed at
    // session start, so a secret added mid-session is not covered until the next
    // start. Both are stated rather than papered over.
    let secrets = {
        let state = tauri::Manager::state::<AppState>(app);
        open_secrets(&state, project_id).map(|store| store.values())
    };
    let redact = move |chunk: &[u8]| -> Vec<u8> {
        let Some(values) = secrets.as_ref() else {
            return chunk.to_vec();
        };
        if values.is_empty() {
            return chunk.to_vec();
        }
        let text = String::from_utf8_lossy(chunk);
        let mut redacted = text.to_string();
        let mut hit = false;
        for value in values {
            if redacted.contains(value.as_str()) {
                redacted = redacted.replace(value.as_str(), "[redacted]");
                hit = true;
            }
        }
        if hit {
            redacted.into_bytes()
        } else {
            // Untouched when nothing matched, so the byte stream stays exact and a
            // TUI is unaffected in the common case.
            chunk.to_vec()
        }
    };
    let output_tx = event_tx.clone();
    let exit_tx = event_tx;

    tracing::info!("start: credentials ready; entering Session::spawn");
    // The size the window last asked for, not a guess. The pane asks as soon as it lays out,
    // which is before a Run and before every restart; a PTY born at 40x120 inside a different
    // box makes a full-screen TUI scroll on every repaint, which is the status line stacking
    // up the screen. The default is only for a start nobody has given a size to yet.
    let (rows, cols) = {
        let state = tauri::Manager::state::<AppState>(app);
        state
            .terminal_size(project_id)
            .or_else(|| state.fallback_terminal_size())
            .unwrap_or((40, 120))
    };
    tracing::debug!(
        rows,
        cols,
        remembered = ?tauri::Manager::state::<AppState>(app).terminal_size(project_id),
        "terminal born"
    );
    Session::spawn(
        SessionOptions {
            program: docker.program().to_path_buf(),
            args,
            cwd: launch.root_dir.clone(),
            env: vec![],
            rows,
            cols,
        },
        move |chunk| {
            // Base64 because a PTY read can split a UTF-8 sequence; decoding on
            // the far side into a Uint8Array keeps the TUI byte-exact.
            let data =
                base64::engine::general_purpose::STANDARD.encode(redact(chunk));
            let payload = serde_json::json!({ "projectId": output_project, "data": data });
            let _ = output_app.emit(events::TERMINAL_OUTPUT, payload.clone());
            let _ = output_tx.send(crate::remote_server::RemoteEvent {
                event: events::TERMINAL_OUTPUT.to_string(),
                payload,
            });
        },
        move |code| {
            // The waiter is the only place that learns the PTY is gone. Record it before
            // deciding anything, so the start path -- which may not have registered this
            // session yet -- can see it too.
            exit_life.exited.store(true, Ordering::SeqCst);
            let expected = exit_life.expected.load(Ordering::SeqCst);
            let mut restarting = false;
            let mut gave_up = false;

            if !expected {
                let state = tauri::Manager::state::<AppState>(&exit_app);
                // Read the stop clock before claiming: a Stop that lands after the claim still
                // bumps it, and the scheduled restart then abandons itself.
                let epoch = state.stop_epoch(&exit_project);
                // Claim the session. If a Stop already removed it this is `None` and the stop
                // path is cleaning up; if it was never registered, the start path sees
                // `exited` and makes the same decision. Exactly one side gets a `Some`, so a
                // restart is scheduled at most once.
                if let Some(live) = state.take_session_if_current(&exit_project, &exit_life) {
                    let healthy = live.started_at.elapsed() >= AUTO_RESTART_HEALTHY_AFTER;
                    let attempts = state.note_early_exit(&exit_project, healthy);
                    drop(live);
                    if should_auto_restart(attempts) {
                        restarting = true;
                        schedule_auto_restart(exit_app.clone(), exit_project.clone(), epoch);
                    } else {
                        gave_up = true;
                        tracing::error!(
                            project = %exit_project,
                            attempts,
                            "the sandbox keeps exiting; leaving it stopped"
                        );
                        // Clean up the dead session's broker, proxy and container. This does
                        // not schedule anything: the point is to stop trying.
                        state.stop_session_internal(&exit_project);
                    }
                    // Whether or not a restart is coming, the window has to stop saying the
                    // session is live: a dead session left in the map is a terminal that
                    // looks live and answers nothing.
                    let _ = exit_app.emit(
                        events::SESSION_STATUS,
                        serde_json::json!({ "projectId": exit_project, "status": "stopped" }),
                    );
                }
            }

            let payload = serde_json::json!({
                "projectId": exit_project,
                "code": code,
                "expected": expected,
                "restarting": restarting,
                "gaveUp": gave_up,
            });
            let _ = exit_app.emit(events::TERMINAL_EXIT, payload.clone());
            let _ = exit_tx.send(crate::remote_server::RemoteEvent {
                event: events::TERMINAL_EXIT.to_string(),
                payload,
            });
        },
    )
    .map_err(fail)
}

impl AppState {
    /// Stop a session without going through the webview. Also idempotent.
    pub fn stop_session_internal(&self, project_id: &str) {
        // A stop is an operator action even when an automatic restart asked for it; the stage
        // two timer should count from the last thing that happened, not from an old input.
        // The per-project clock matters too: a stale quiet value here would let the broker
        // watcher re-pause the container while this function is removing it.
        self.note_user_input(project_id);
        self.clear_idle_pause(project_id);
        // Thaw before anything else. A frozen container refuses everything -- `docker exec` is
        // refused outright, and the removal below is the one step that has to work whatever state
        // the sandbox was left in. Done here rather than left to `remove_container` so the agent
        // is running again for the moments between the thaw and the teardown, which is when a
        // granted request's answer is still being delivered to it.
        if self.clear_frozen(project_id) {
            if let Ok(docker) = self.docker() {
                let name = self
                    .store
                    .lock()
                    .ok()
                    .and_then(|store| store.project(project_id).ok().map(|p| p.container_name()));
                if let Some(name) = name {
                    docker.unpause_container_within(
                        &name,
                        deepsand_core::docker::REMOVAL_LEASH,
                    );
                }
            }
        }
        // Mark the session expected *before* the PTY is killed: the waiter reads this flag to
        // tell a stop from a crash, and an automatic restart must never undo the operator's
        // answer. Setting it while the map lock is held also orders it against a waiter that
        // is claiming the same session.
        let live = {
            let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            sessions.remove(project_id).map(|live| {
                live.life.expected.store(true, Ordering::SeqCst);
                live
            })
        };
        if let Some(mut live) = live {
            live.session.kill();
        }
        self.cleanup_session(project_id);
        // A restart already sleeping on this project has to abandon itself.
        self.bump_stop_epoch(project_id);
    }

    /// The teardown a deliberate stop and an unexpected exit share.
    ///
    /// The caller has already removed the session -- or is the waiter that removed its own --
    /// so this cannot reach a successor a later start may have registered.
    fn cleanup_session(&self, project_id: &str) {
        // The operator's plain shell is a child of this container and cannot outlive it.
        // Mark it expected and kill its client before the container removal below, so its
        // waiter emits a clean exit rather than reporting a crashed agent.
        let free = self
            .free_shells
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id);
        if let Some(mut free) = free {
            free.life.expected.store(true, Ordering::SeqCst);
            free.session.kill();
        }
        // Input held for a session that never registered must not be typed into the next one.
        self.clear_early_input(project_id);
        // Nothing is frozen once its container is gone. A stale memory would make the window
        // describe a sandbox that no longer exists.
        self.clear_frozen(project_id);
        // The idle reason, the quiet clock and the input gate are all per-session too.
        self.forget_project_idle_state(project_id);
        // A report from this CLI process must not make the next one look idle before it paints.
        let broker = self.broker(project_id);
        broker.clear_activity();
        broker.clear_agents_snapshot();
        broker.clear_agent_focus();
        // `stop_broker` forgets the in-memory pending set, but it deliberately leaves request
        // files alone. An unanswered request is what the next start's broker announces again;
        // only an answer or an explicit close removes the file. That is what makes a popup
        // closed by the app, a crash or an idle sleep re-open on the next run.
        self.stop_broker(project_id);
        if let Some(proxy) = self
            .proxies
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(project_id)
        {
            proxy.shutdown();
        }
        if let Ok(docker) = self.docker() {
            // `--rm` usually handles this, but a container killed mid-flight can
            // survive; removing by name guarantees the next start is clean.
            let name = self
                .store
                .lock()
                .ok()
                .and_then(|store| store.project(project_id).ok().map(|p| p.container_name()));
            if let Some(name) = name {
                docker.remove_container(&name);
            }
        }
    }
}

#[tauri::command]
pub async fn stop_session(app: AppHandle, project_id: String) -> CmdResult<()> {
    // Async: stopping removes the container and kills the PTY, both of which can block.
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        stop_session_impl(&handle, &state, project_id)
    })
    .await
    .map_err(|err| format!("the sandbox could not be stopped: {err}"))?
}

pub fn stop_session_impl(app: &AppHandle, state: &AppState, project_id: String) -> CmdResult<()> {
    // The Stop button is a deliberate stop; the next Run of this conversation must not
    // silently continue it. Shutdown and idle sleep stop through `stop_session_internal`
    // directly, so they are not marked here.
    if state.is_running(&project_id) || state.is_starting(&project_id) {
        if let Err(err) = state.broker(&project_id).mark_manual_stop() {
            tracing::warn!(project = %project_id, error = %err, "could not record the manual stop");
        }
    }
    state.stop_session_internal(&project_id);
    let _ = app.emit(
        events::SESSION_STATUS,
        serde_json::json!({ "projectId": project_id, "status": "stopped" }),
    );
    Ok(())
}

#[tauri::command]
pub async fn restart_session(app: AppHandle, state: State<'_, AppState>, project_id: String) -> CmdResult<SessionStatus> {
    restart_session_impl(&app, &state, project_id).await
}

pub async fn restart_session_impl(app: &AppHandle, state: &AppState, project_id: String) -> CmdResult<SessionStatus> {

    state.stop_session_internal(&project_id);
    // A restart is an explicit start, so it clears the crash-loop verdict.
    start_session_requested(app, state, project_id, Some(true), false).await
}

#[tauri::command]
pub async fn write_to_session(app: AppHandle, project_id: String, data: String) -> CmdResult<()> {
    // Async: a keystroke is written into the PTY, which on Windows is a ConPTY call that can block.
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        let was_idle = state.idle_pause_requested(&project_id);
        let result = write_to_session_impl(&state, project_id, data);
        // The keystroke may have woken an idle sandbox. The project list's "held" badge is
        // read from `is_frozen`, so it needs to hear that the pause is over; a decision freeze
        // is untouched by the write and the event is harmless there.
        if result.is_ok() && was_idle {
            let _ = handle.emit(
                events::STATE_CHANGED,
                serde_json::json!({ "reason": "sandbox-idle-resumed" }),
            );
        }
        result
    })
    .await
    .map_err(|err| format!("the keystroke could not be delivered: {err}"))?
}

/// The bytes the operator's terminal sends for the two interrupt keys: Ctrl+T (mapped by the
/// window to 0x03, the old Ctrl+C) and a bare Escape. Escape sequences for arrows and function
/// keys are longer and must not be mistaken for a stop.
fn is_manual_interrupt_input(data: &str) -> bool {
    data == "\u{3}" || data == "\u{1b}"
}

/// Enter submits a prompt in the agent's input box. Kept separate from a pasted newline so a
/// draft composed after a manual stop does not clear the marker until it is sent.
fn is_submission_enter(data: &str) -> bool {
    data == "\r"
}

pub fn write_to_session_impl(state: &AppState, project_id: String, data: String) -> CmdResult<()> {
    // A restored popup's replay is submitted as one unit. Anything typed meanwhile waits here,
    // so the keystrokes cannot land in the middle of the replay message or before its Enter.
    // During a start, the internal path keeps its established early-input behaviour: the PTY
    // handshake and the first keystrokes are held there rather than behind a replay that may
    // belong to the old process.
    if !state.is_starting(&project_id) && state.buffer_replay_input(&project_id, &data) {
        return Ok(());
    }
    // Track deliberate stops made through the PTY itself: Ctrl+T and Esc interrupt the turn
    // inside the CLI, and that interruption must not be undone by an automatic `/continue`
    // on the next start. A host-side marker also covers a restored popup terminated while the
    // CLI was idle, where the CLI's own status stays `processing`.
    if is_manual_interrupt_input(&data) && state.is_running(&project_id) {
        let busy = state
            .broker(&project_id)
            .read_activity()
            .map(|activity| activity.turn_is_busy())
            .unwrap_or(true);
        if busy {
            if let Err(err) = state.broker(&project_id).mark_manual_stop() {
                tracing::warn!(
                    project = %project_id,
                    error = %err,
                    "could not record the manual interrupt"
                );
            }
        }
    } else if is_submission_enter(&data) {
        // The operator sent a new prompt (or confirmed a native prompt); the conversation is
        // no longer "left off on a manual stop".
        state.broker(&project_id).clear_manual_stop();
    }
    write_to_session_internal(state, project_id, data)
}

/// Write bytes to the agent PTY without the replay-input hold.
///
/// The replay flusher is the only caller that must bypass its own hold; it writes the prompt text,
/// then the Enter separately, and finally drains the held operator input.
pub fn write_to_session_internal(
    state: &AppState,
    project_id: String,
    data: String,
) -> CmdResult<()> {
    // One gate per project makes "wake the paused sandbox" and "write the byte that woke it"
    // one step. Without it, two keystrokes arriving as two commands can both decide to wake,
    // and the second can be reported as a failure after the first already succeeded.
    let gate = state.input_gate(&project_id);
    let _gate = gate.lock().unwrap_or_else(|p| p.into_inner());

    // The wake happens before the write, so the first byte is delivered to a running process
    // rather than sitting in a PTY buffer until somebody else resumes it. The clock resets
    // even if the wake fails: the operator did interact, and a retry should not be suppressed
    // by the idleness timer.
    state.note_user_input(&project_id);
    wake_idle_sandbox(state, &project_id)?;

    // The session map is not held across the write. A PTY whose reader has stopped taking
    // input blocks in `write_all`, and a Stop or a resize waiting for that same lock is the
    // window sitting on "Stopping..." while the operator holds Ctrl+C into a terminal that is
    // already wedged. Clone the input handle, then write with no map lock in hand.
    let writer = {
        let sessions = state.sessions.lock().unwrap_or_else(|p| p.into_inner());
        sessions.get(&project_id).map(|live| live.session.writer())
    };
    let Some(writer) = writer else {
        // `docker run -t` asks the terminal for its cursor position as soon as the PTY exists,
        // and xterm's answer arrives here before the session registers. Refusing it made
        // Docker wait for an answer that never came; holding it for the moment the session
        // needs to land is what lets the handshake finish.
        if state.is_starting(&project_id) {
            state.hold_early_input(&project_id, data.as_bytes());
            return Ok(());
        }
        return Err(format!("no sandbox is running for {project_id}"));
    };
    use std::io::Write as _;
    let mut writer = writer.lock().unwrap_or_else(|p| p.into_inner());
    writer.write_all(data.as_bytes()).map_err(fail)?;
    writer.flush().map_err(fail)
}

/// Write held operator input back to the prompt, preserving xterm's chunk boundaries.
fn write_replay_held(
    state: &AppState,
    project_id: &str,
    chunks: Vec<String>,
) -> CmdResult<()> {
    for chunk in chunks {
        if chunk.is_empty() {
            continue;
        }
        write_to_session_internal(state, project_id.to_string(), chunk)?;
    }
    Ok(())
}

/// Thaw a sandbox that was paused for idleness, before writing the input that woke it.
///
/// Only the idle reason may be taken back by a keystroke. A permission dialog or a
/// presentation keeps the container frozen: the agent must not read the terminal while the
/// operator is still deciding. The reason is cleared unconditionally, because the operator
/// interacting means a later keystroke should not be treated as the same wake.
fn wake_idle_sandbox(state: &AppState, project_id: &str) -> CmdResult<()> {
    let idle = state.clear_idle_pause(project_id);
    let decision_pending = state
        .pending_requests()
        .iter()
        .any(|request| request.project == project_id && request.kind.holds_sandbox());
    if !idle || decision_pending || !state.is_frozen(project_id) {
        return Ok(());
    }

    let name = {
        let store = store(state);
        match store.project(project_id) {
            Ok(project) => project.container_name(),
            Err(err) => {
                state.mark_idle_pause(project_id);
                return Err(fail(err));
            }
        }
    };
    let docker = match state.docker() {
        Ok(docker) => docker,
        Err(err) => {
            state.mark_idle_pause(project_id);
            return Err(fail(err));
        }
    };
    // A successful unpause is the normal path. The bounded inspect is the recovery: Docker can
    // report an error for an unpause that in fact happened, and proceeding to write when the
    // container says it is no longer paused is what keeps the first keystroke. `None` ("could
    // not ask") is not "awake"; the input is reported undelivered instead of written into a
    // frozen PTY.
    let resumed = docker.unpause_container_within(&name, WAKE_LEASH)
        || docker.container_paused_within(&name, WAKE_LEASH) == Some(false);
    if resumed {
        state.clear_frozen(project_id);
        tracing::info!(project = %project_id, "sandbox resumed by the first keystroke");
        return Ok(());
    }

    // The reason goes back, so the next keystroke tries again rather than writing into a
    // container that is still frozen. The caller reports the failure; the input is not lost
    // silently.
    state.mark_idle_pause(project_id);
    Err(
        "the sandbox is paused for idleness and did not resume, so this input was not sent. \
         Try again in a moment."
            .to_string(),
    )
}

#[tauri::command]
pub async fn resize_session(app: AppHandle, project_id: String, rows: u16, cols: u16) -> CmdResult<()> {
    // Async for the same reason writes are: a terminal resize is a ConPTY call.
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        resize_session_impl(&state, project_id, rows, cols)
    })
    .await
    .map_err(|err| format!("the terminal could not be resized: {err}"))?
}

/// A ceiling for a size the window -- or a remote client -- asks for.
///
/// A console allocates for the size it is given, and a layout that momentarily reports
/// thousands of columns must become a clamp, not an allocation.
const MAX_TERMINAL_ROWS: u16 = 400;
const MAX_TERMINAL_COLS: u16 = 1000;

/// The leash for waking a sandbox the idle stage paused.
///
/// The first keystroke waits on this. `docker unpause` answers in well under a second on a
/// healthy daemon; ten seconds means a daemon that has stopped answering fails the keystroke
/// with an explanation instead of holding it for the command timeout.
const WAKE_LEASH: Duration = Duration::from_secs(10);

pub fn resize_session_impl(state: &AppState, project_id: String, rows: u16, cols: u16) -> CmdResult<()> {
    // Zero is a pane that is hidden or not laid out yet, not a request for a 1x1 terminal.
    if rows == 0 || cols == 0 {
        return Ok(());
    }
    let rows = rows.min(MAX_TERMINAL_ROWS);
    let cols = cols.min(MAX_TERMINAL_COLS);
    // A window layout is an interaction with the app; it resets the quiet clock but does not
    // wake a paused sandbox. Waking on every layout pass would make the idle pause impossible,
    // and the first keystroke is what needs a running process.
    state.note_user_input(&project_id);
    // Remembered even when there is no session: the pane asks for its size before a Run, and
    // a restart creates a new PTY, so the last requested size is the size the next start must
    // use. Dropping it is what left the sandbox drawing for 40x120 inside a different box.
    state.remember_terminal_size(&project_id, rows, cols);
    // Clone the resize side while the map is held, then let the map go. `resize` is a ConPTY
    // call and can block; a terminal that has stopped accepting one must not take Stop, a
    // start, or the next resize down with it. Same rule as `write_to_session_impl`.
    let handle = {
        let sessions = state.sessions.lock().unwrap_or_else(|p| p.into_inner());
        sessions.get(&project_id).map(|live| live.session.resize_handle())
    };
    match handle {
        Some(handle) => handle.resize(rows, cols).map_err(fail),
        // Not an error: the frontend lays out before the container starts.
        None => Ok(()),
    }
}

/* ------------------------------------------------------------------------- */
/* The operator's plain shell                                                 */
/* ------------------------------------------------------------------------- */

#[tauri::command]
pub async fn free_shell_status(
    state: State<'_, AppState>,
    project_id: String,
) -> CmdResult<FreeShellStatus> {
    free_shell_status_impl(&state, project_id)
}

pub fn free_shell_status_impl(
    state: &AppState,
    project_id: String,
) -> CmdResult<FreeShellStatus> {
    let project = store(state).project(&project_id).cloned().map_err(fail)?;
    let running = state
        .free_shells
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(&project_id);
    Ok(FreeShellStatus {
        project_id,
        running,
        container_name: project.container_name(),
    })
}

/// Open a plain shell in the project's existing sandbox.
///
/// This is a `docker exec` into the container the agent is already using; it adds no mount and
/// no privilege. The command is refused when the agent is not running, when a permission or
/// presentation is holding the sandbox, or when the container itself has gone.
#[tauri::command]
pub async fn start_free_shell(
    app: AppHandle,
    project_id: String,
) -> CmdResult<FreeShellStatus> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        start_free_shell_impl(&handle, &state, project_id)
    })
    .await
    .map_err(|err| format!("the project shell could not be opened: {err}"))?
}

pub fn start_free_shell_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: String,
) -> CmdResult<FreeShellStatus> {
    let project = store(state).project(&project_id).cloned().map_err(fail)?;
    let container_name = project.container_name();
    if state
        .free_shells
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(&project_id)
    {
        return Ok(FreeShellStatus {
            project_id,
            running: true,
            container_name,
        });
    }

    if !state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(&project_id)
    {
        return Err("start the project before opening a shell in its sandbox".to_string());
    }

    // The shell is a child of the same container, so a paused sandbox would leave it blocked
    // before its first prompt. Wake the idle reason; a permission or presentation freeze is
    // not ours to take back, and is reported rather than waited on.
    wake_idle_sandbox(state, &project_id)?;
    if state.is_frozen(&project_id) {
        return Err(
            "the sandbox is held while a question is open; answer or close it before opening a shell"
                .to_string(),
        );
    }

    let docker = state.docker().map_err(fail)?;
    if !docker.container_running(&container_name) {
        return Err(format!("the sandbox container {container_name} is not running"));
    }
    let (rows, cols) = state
        .terminal_size(&project_id)
        .or_else(|| state.fallback_terminal_size())
        .unwrap_or((40, 120));

    let life = Arc::new(SessionLife::default());
    let exit_life = Arc::clone(&life);
    let output_project = project_id.clone();
    let output_app = app.clone();
    let exit_app = app.clone();
    let exit_project = project_id.clone();
    let session = Session::spawn(
        SessionOptions {
            program: docker.program().to_path_buf(),
            args: deepsand_core::docker::free_shell_args(&container_name),
            cwd: project.root_dir.clone().into(),
            env: vec![],
            rows,
            cols,
        },
        move |chunk| {
            let data = base64::engine::general_purpose::STANDARD.encode(chunk);
            let _ = output_app.emit(
                events::FREE_TERMINAL_OUTPUT,
                serde_json::json!({ "projectId": output_project, "data": data }),
            );
        },
        move |code| {
            exit_life.exited.store(true, Ordering::SeqCst);
            let state = tauri::Manager::state::<AppState>(&exit_app);
            let removed = {
                let mut shells = state
                    .free_shells
                    .lock()
                    .unwrap_or_else(|p| p.into_inner());
                let current = shells
                    .get(&exit_project)
                    .map(|free| Arc::ptr_eq(&free.life, &exit_life))
                    .unwrap_or(false);
                if current {
                    shells.remove(&exit_project)
                } else {
                    None
                }
            };
            let expected = removed
                .as_ref()
                .map(|free| free.life.expected.load(Ordering::SeqCst))
                .unwrap_or(true);
            drop(removed);
            let _ = exit_app.emit(
                events::FREE_TERMINAL_EXIT,
                serde_json::json!({
                    "projectId": exit_project,
                    "code": code,
                    "expected": expected,
                }),
            );
        },
    )
    .map_err(fail)?;

    let running = !life.exited.load(Ordering::SeqCst);
    if running {
        state
            .free_shells
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(
                project_id.clone(),
                FreeShell {
                    session,
                    container_name: container_name.clone(),
                    life: Arc::clone(&life),
                },
            );
    }
    Ok(FreeShellStatus {
        project_id,
        running: !life.exited.load(Ordering::SeqCst),
        container_name,
    })
}

#[tauri::command]
pub async fn stop_free_shell(
    app: AppHandle,
    project_id: String,
) -> CmdResult<()> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        stop_free_shell_impl(&state, project_id)
    })
    .await
    .map_err(|err| format!("the project shell could not be stopped: {err}"))?
}

pub fn stop_free_shell_impl(state: &AppState, project_id: String) -> CmdResult<()> {
    let free = state
        .free_shells
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .remove(&project_id);
    if let Some(mut free) = free {
        free.life.expected.store(true, Ordering::SeqCst);
        free.session.kill();
    }
    Ok(())
}

#[tauri::command]
pub async fn write_to_free_shell(
    app: AppHandle,
    project_id: String,
    data: String,
) -> CmdResult<()> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        write_to_free_shell_impl(&state, project_id, data)
    })
    .await
    .map_err(|err| format!("the shell keystroke could not be delivered: {err}"))?
}

pub fn write_to_free_shell_impl(
    state: &AppState,
    project_id: String,
    data: String,
) -> CmdResult<()> {
    let gate = state.input_gate(&project_id);
    let _gate = gate.lock().unwrap_or_else(|p| p.into_inner());
    state.note_user_input(&project_id);
    wake_idle_sandbox(state, &project_id)?;

    let writer = {
        let shells = state
            .free_shells
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        shells
            .get(&project_id)
            .map(|free| free.session.writer())
    };
    let Some(writer) = writer else {
        return Err(format!("no plain shell is open for {project_id}"));
    };
    use std::io::Write as _;
    let mut writer = writer.lock().unwrap_or_else(|p| p.into_inner());
    writer.write_all(data.as_bytes()).map_err(fail)?;
    writer.flush().map_err(fail)
}

#[tauri::command]
pub async fn resize_free_shell(
    app: AppHandle,
    project_id: String,
    rows: u16,
    cols: u16,
) -> CmdResult<()> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        resize_free_shell_impl(&state, project_id, rows, cols)
    })
    .await
    .map_err(|err| format!("the shell could not be resized: {err}"))?
}

pub fn resize_free_shell_impl(
    state: &AppState,
    project_id: String,
    rows: u16,
    cols: u16,
) -> CmdResult<()> {
    if rows == 0 || cols == 0 {
        return Ok(());
    }
    let rows = rows.min(MAX_TERMINAL_ROWS);
    let cols = cols.min(MAX_TERMINAL_COLS);
    state.note_user_input(&project_id);
    state.remember_terminal_size(&project_id, rows, cols);
    let handle = {
        let shells = state
            .free_shells
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        shells
            .get(&project_id)
            .map(|free| free.session.resize_handle())
    };
    match handle {
        Some(handle) => handle.resize(rows, cols).map_err(fail),
        None => Ok(()),
    }
}

/* ------------------------------------------------------------------------- */
/* Permission broker                                                         */
/* ------------------------------------------------------------------------- */

/// Why this request never needs the operator, or `None` if it does.
///
/// Two things are answered here rather than shown:
///
/// * The project has had asking turned off. This is the real control for that setting —
///   the bridge checks it too, but the bridge is a child of the agent's own process, so a
///   request written straight into the spool has to be refused here as well.
/// * The sandbox already has what it is asking for, judged against the snapshot it was
///   itself given. Judging against the *snapshot* rather than against the store's idea of
///   the mounts is the point: the question is what the sandbox can see.
///
/// The `&'static str` is the audit tag, so the two cases are distinguishable in a log
/// without parsing the message.
fn auto_refusal(
    app: &AppHandle,
    project_id: &str,
    request: &PermissionRequest,
) -> Option<(String, &'static str)> {
    let (project, grants, settings) = {
        let state = app.state::<AppState>();
        let store = state.store.lock().ok()?;
        (
            store.project(project_id).ok()?.clone(),
            store.grants(project_id),
            store.settings().clone(),
        )
    };

    if request.kind.is_presentation() {
        if !project.requests_enabled {
            return Some((
                deepsand_core::model::REQUESTS_DISABLED_MESSAGE.to_string(),
                "requests are turned off",
            ));
        }
        let (enabled, what) = match request.kind {
            RequestKind::PresentHtml => (project.present_html_enabled(&settings), "HTML previews"),
            RequestKind::ShowImage => (project.show_image_enabled(&settings), "image display"),
            _ => unreachable!(),
        };
        if !enabled {
            return Some((
                format!(
                    "The operator has turned off {what} for this project. Do not ask again; \
                     continue in the terminal and say what you could not show."
                ),
                "presentation capability is off",
            ));
        }
        return None;
    }

    if !project.requests_enabled {
        return Some((
            deepsand_core::model::REQUESTS_DISABLED_MESSAGE.to_string(),
            "requests are turned off",
        ));
    }

    // A block the operator made comes before everything else, including "you already have
    // it": the point of "Don't ask again" is that this request never reaches them again.
    // Checked on the host, from stored state, so a request written straight into the spool
    // is refused the same way as one the bridge composed.
    if let Some((message, tag)) = blocked_refusal(&project, request) {
        return Some((message, tag));
    }

    let snapshot = container_settings::build_sandbox_snapshot(
        &project,
        &grants,
        &project.network,
        Vec::new(),
        Vec::new(),
        &settings,
    );
    deepsand_core::covered::already_covered(request, Path::new(&project.root_dir), &snapshot)
        .map(|covered| (covered.message, "already covered"))
}

/// Whether the operator has permanently refused what this request asks for.
///
/// The message has to be explicit about the permanence, because the model's alternative is
/// to try again in a slightly different shape: the block covers the named path and
/// everything under it, or the named host and every subdomain.
fn blocked_refusal(
    project: &deepsand_core::model::Project,
    request: &PermissionRequest,
) -> Option<(String, &'static str)> {
    use deepsand_core::model::RequestKind;

    match request.kind {
        RequestKind::DirectoryAccess => {
            let claimed = request.claimed_host_path()?;
            let blocked = deepsand_core::blocks::blocked_path(
                &project.blocked_paths,
                Path::new(&claimed),
            )?;
            Some((
                format!(
                    "The operator blocked {blocked}, and everything under it, for this project. \
                     {claimed} is inside it. Do not ask again and do not look for another route: \
                     continue with what you have, or tell the operator what you could not do."
                ),
                "blocked by the operator",
            ))
        }
        RequestKind::NetworkAccess => {
            for pattern in request.requested_patterns() {
                if let Some(blocked) =
                    deepsand_core::blocks::blocked_host(&project.blocked_hosts, &pattern)
                {
                    return Some((
                        format!(
                            "The operator blocked {blocked}, and every subdomain of it, for this \
                             project. {pattern} is one of them. Do not ask again and do not look \
                             for another route: continue with what you have."
                        ),
                        "blocked by the operator",
                    ));
                }
            }
            None
        }
        // A block is about a place on the machine or a place on the network. A secret, a
        // tool, a package and "somewhere, I do not know where" have nothing to match against.
        RequestKind::LocateResource
        | RequestKind::ToolInstall
        | RequestKind::PackageInstall
        | RequestKind::Secret
        | RequestKind::PresentHtml
        | RequestKind::ShowImage => None,
    }
}

/// Store the permanent refusal a "don't ask again" answer means.
///
/// Returns whether a *network* block changed, which is the only kind that has to be pushed
/// into a running proxy; a path block takes effect at the next start, and there is nothing
/// to push because the path was never mounted.
fn record_block(
    store: &mut deepsand_core::store::Store,
    request: &PermissionRequest,
    payload: &DecisionPayload,
    operator_path: Option<&str>,
) -> deepsand_core::error::Result<bool> {
    use deepsand_core::model::RequestKind;

    match request.kind {
        RequestKind::DirectoryAccess | RequestKind::LocateResource => {
            // The operator may have named a different directory than the sandbox did, and
            // the one they named is the one they are refusing. A locate request they
            // refused without choosing a folder has nothing concrete to block.
            if let Some(path) = operator_path {
                if store.block_path(&request.project, path)? {
                    store.append_audit(&request.project, &format!("BLOCK path {path}"));
                }
            }
            Ok(false)
        }
        RequestKind::NetworkAccess => {
            let patterns = payload
                .patterns
                .clone()
                .filter(|list| !list.is_empty())
                .unwrap_or_else(|| request.requested_patterns());
            if store.block_hosts(&request.project, &patterns)? {
                store.append_audit(
                    &request.project,
                    &format!("BLOCK host {}", patterns.join(", ")),
                );
                Ok(true)
            } else {
                Ok(false)
            }
        }
        // A secret, a tool or a location has no place to block; the refusal is still final
        // for the model, it just has nothing for the host to enforce later.
        _ => Ok(false),
    }
}

fn request_view(state: &impl AsAppState, request: &PermissionRequest) -> PermissionRequestView {
    let project_name = store(state)
        .project(&request.project)
        .map(|p| p.name.clone())
        .unwrap_or_else(|_| "(unknown project)".to_string());

    let claimed_path = request.claimed_host_path().map(str::to_string);
    let claimed_secret_name = request.secret_name();
    let claimed_secret_value = request.secret_value();

    // Pre-flight the claimed path so the dialog can explain a refusal up front
    // instead of letting the operator approve something that will be rejected.
    let claimed_path_rejection = claimed_path.as_ref().and_then(|path| {
        let store_guard = store(state);
        let guards = store_guard.guards().clone();
        drop(store_guard);
        match paths::canonical_existing_dir(path) {
            Ok(resolved) => paths::reject_reason(&resolved, &guards),
            Err(err) => Some(err.to_string()),
        }
    });

    let title = match request.kind {
        RequestKind::DirectoryAccess => format!(
            "DeepCode is trying to access {}",
            claimed_path.clone().unwrap_or_else(|| request.description())
        ),
        RequestKind::LocateResource => format!(
            "DeepCode is requesting access to {}",
            request.description()
        ),
        RequestKind::NetworkAccess => format!(
            "DeepCode is asking to reach {}",
            request.description()
        ),
        RequestKind::ToolInstall => format!(
            "DeepCode is asking for a tool: {}",
            request.description()
        ),
        // Named "packages" rather than "a tool": the operator is being asked to add a
        // Debian package to the image, which is installed as root at the next build.
        RequestKind::PackageInstall => format!(
            "DeepCode is asking for Debian packages: {}",
            request.description()
        ),
        RequestKind::Secret => match request.secret_name() {
            Some(name) => format!("DeepCode is asking for a secret: {name}"),
            None => "DeepCode is asking for a secret to be added to this project".to_string(),
        },
        // Presentation requests are filtered out of the permission queue and rendered by
        // the presentation panel. These arms exist so the match stays exhaustive and a
        // mistake that lets one through still produces text rather than a panic.
        RequestKind::PresentHtml => format!("DeepCode wants to show: {}", request.description()),
        RequestKind::ShowImage => format!("DeepCode wants to show an image: {}", request.description()),
    };

    // The ids are the sandbox's claim; the label and description are the host's own
    // catalogue. Looking them up here is what lets the dialog say "Puppeteer -- a browser
    // controlled from Node" instead of asking the operator to approve an opaque id.
    let tool_details: Vec<crate::state::RequestedToolView> = if request.kind == RequestKind::ToolInstall {
        request
            .requested_tools()
            .into_iter()
            .map(|id| match deepsand_core::tools::find(&id) {
                Some(tool) => crate::state::RequestedToolView {
                    id,
                    label: tool.label.to_string(),
                    description: tool.description.to_string(),
                },
                // Still shown, so an unknown id cannot hide behind the dialog's absence.
                // The approve path refuses it with the catalogue's own reason.
                None => crate::state::RequestedToolView {
                    id: id.clone(),
                    label: id,
                    description: String::new(),
                },
            })
            .collect()
    } else {
        Vec::new()
    };

    PermissionRequestView {
        id: request.id.clone(),
        deferred: request.deferred,
        project_id: request.project.clone(),
        project_name,
        kind: request.kind.as_str().to_string(),
        title,
        description: request.description(),
        purpose: request.purpose(),
        requested_access: match request.requested_access() {
            Access::ReadOnly => "read".into(),
            Access::ReadWrite => "write".into(),
        },
        requested_kind: request.requested_kind().to_string(),
        has_claimed_path: claimed_path.is_some(),
        claimed_path,
        claimed_path_rejection,
        tool_details,
        secret_name: claimed_secret_name,
        secret_value: claimed_secret_value,
        received_at: request.created_at.clone(),
        surfaced_at_ms: now_ms(),
        provenance: "Requested by the sandbox. Everything here -- the path, the wording, \
                     the purpose -- was written by the contained process, and the spool it \
                     writes to is forgeable by anything running inside it. Deepsand has \
                     checked the shape and re-checked the path; it cannot check that the \
                     reason is honest."
            .to_string(),
    }
}

/// Build the host-side view of a presentation request.
///
/// This is where the untrusted arguments become something the window can render: HTML is
/// sanitised into a complete CSP-bearing document, and an image is resolved inside the
/// sandbox and encoded as a data URL. Any failure is a refusal, never a best-effort render.
fn presentation_view(
    state: &impl AsAppState,
    request: &PermissionRequest,
) -> CmdResult<PresentationView> {
    let (project_name, root_dir, grants) = {
        let guard = store(state);
        let project = guard.project(&request.project).map_err(fail)?;
        (
            project.name.clone(),
            project.root_dir.clone(),
            guard.active_grants(&request.project),
        )
    };

    let common = |kind: &str, title: String, actions| PresentationView {
        id: request.id.clone(),
        deferred: request.deferred,
        project_id: request.project.clone(),
        project_name: project_name.clone(),
        kind: kind.to_string(),
        title,
        note: request.purpose(),
        document: None,
        images: Vec::new(),
        actions,
        task_review: None,
        received_at_ms: now_ms(),
    };

    match request.kind {
        RequestKind::PresentHtml => {
            let parsed = deepsand_core::presentation::parse_html_args(&request.args)?;
            Ok(PresentationView {
                document: Some(parsed.document),
                ..common("html", parsed.title, parsed.actions)
            })
        }
        RequestKind::ShowImage => {
            let parsed = deepsand_core::presentation::parse_image_args(
                &request.args,
                Path::new(&root_dir),
                &grants,
            )?;
            let task_review = match parsed.task_review {
                None => None,
                Some(task_id) => {
                    let guard = store(state);
                    let project = guard.project(&request.project).map_err(fail)?;
                    let task = project.tasks.iter().find(|task| task.id == task_id);
                    let task = task.ok_or_else(|| {
                        format!("task_review task '{task_id}' was not found.")
                    })?;
                    if task.status == deepsand_core::tasks::TaskStatus::Done {
                        return Err(format!(
                            "task_review task '{task_id}' is already done; only an active task \
                             can be reviewed."
                        ));
                    }
                    Some(PresentationTaskReviewView {
                        task_id: task_id.clone(),
                        task_title: review_task_title(&task.text),
                    })
                }
            };
            let images = parsed
                .slides
                .into_iter()
                .map(|slide| PresentationImageView {
                    data_url: slide.data_url,
                    alt: slide.alt,
                    caption: slide.caption,
                })
                .collect();
            Ok(PresentationView {
                images,
                task_review,
                ..common("image", parsed.title, parsed.actions)
            })
        }
        _ => Err("this request is not a presentation.".to_string()),
    }
}

/// First non-empty line of a task, shortened for the host review header. Data only: the
/// labels and colours of the review buttons never come from here.
fn review_task_title(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("Task");
    let mut chars = line.chars();
    let mut title: String = chars.by_ref().take(120).collect();
    if chars.next().is_some() {
        title.push('…');
    }
    title
}

#[tauri::command]
pub fn list_pending_presentations(
    state: State<'_, AppState>,
    project_id: String,
) -> CmdResult<Vec<PresentationView>> {
    list_pending_presentations_impl(&state, &project_id)
}

fn list_pending_presentations_impl(
    state: &AppState,
    project_id: &str,
) -> CmdResult<Vec<PresentationView>> {
    Ok(state
        .pending_requests()
        .into_iter()
        .filter(|request| request.project == project_id && request.kind.is_presentation())
        .filter_map(|request| match presentation_view(state, &request) {
            Ok(view) => Some(view),
            Err(err) => {
                tracing::warn!(request = %request.id, error = %err, "a pending presentation could not be rendered");
                None
            }
        })
        .collect())
}

/// The operator clicked or typed inside a popup.
///
/// Popups are outside the terminal, so without this the idle clock would keep running while
/// the operator reads a long presentation or fills in a question form. It resets the same
/// clocks a terminal keystroke does and decides nothing.
#[tauri::command]
pub fn note_popup_activity(state: State<'_, AppState>, project_id: String) {
    state.note_user_input(&project_id);
}

#[tauri::command]
pub fn list_pending_requests(state: State<'_, AppState>) -> CmdResult<Vec<PermissionRequestView>> {
    list_pending_requests_impl(&state)
}

pub fn list_pending_requests_impl(state: &AppState) -> CmdResult<Vec<PermissionRequestView>> {

    Ok(state
        .pending_requests()
        .iter()
        // Presentations share the spool and the pending map, but they are not permission
        // dialogs: they have their own panel and their own answer command, so they must never
        // appear in this list. They do hold the sandbox while open -- the watcher asks
        // `holds_sandbox`, which is a different question from "is this a permission dialog".
        .filter(|request| request.kind.is_permission())
        .map(|request| request_view(&state, request))
        .collect())
}

/// Answer a secret request once the value has (or has not) been stored.
///
/// The order is load-bearing. The answer is written **before** the request is cleared: the
/// in-container bridge reads the answer file, and a request that disappears without one is
/// no answer at all -- clearing first would lose the decision the operator just made. And
/// the request is cleared on **both** outcomes: a request file left behind is announced
/// again on the next tick and again after a restart, which is how pressing "Grant access"
/// produced the same dialog for ever.
///
/// `save` is a parameter rather than a call so the sequencing can be tested without touching
/// the operating system's keystore.
fn answer_secret_request(
    broker: &Broker,
    request_id: &str,
    name: &str,
    value: &str,
    save: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    match save() {
        Ok(()) => {
            let message = format!(
                "{name} is saved for this project and is handed to the sandbox as an environment \
                 variable. A sandbox that is already running keeps the environment it started with, \
                 so restart the project to pick it up."
            );
            broker
                .answer(
                    &PermissionResponse::allow(request_id, message.as_str(), None, true)
                        .with_secret(SecretSpec {
                            name: name.to_string(),
                            value: value.to_string(),
                        }),
                )
                .map_err(|err| err.to_string())?;
            broker.clear_request(request_id);
            Ok(())
        }
        Err(err) => {
            // A secret that could not be stored is not an approval. The refusal is written
            // and the request cleared, or the sandbox stays frozen with no decision left for
            // the agent to collect.
            let message = format!("{name} could not be saved: {err}");
            broker
                .answer(&PermissionResponse::deny(request_id, message.as_str()))
                .map_err(|err| err.to_string())?;
            broker.clear_request(request_id);
            Err(message)
        }
    }
}

/// Keep a restored popup's answer for the resumed conversation.
///
/// The request file survives the stop, the answer is written to the response file, and this
/// prompt tells the new CLI to collect it with `deepsand_check_request`. A new process cannot
/// be handed the old tool call, so the answer becomes a user turn that carries the decision
/// into the same conversation instead of pretending the suspended call is still waiting.
fn queue_deferred_replay(
    app: &AppHandle,
    state: &AppState,
    broker: &Broker,
    project_id: &str,
    request_id: &str,
) {
    queue_deferred_replay_with(app, state, broker, project_id, request_id, false);
}

/// Queue a restored popup's answer and wait for a scheduled grant restart before delivering it.
fn queue_deferred_replay_after_restart(
    app: &AppHandle,
    state: &AppState,
    broker: &Broker,
    project_id: &str,
    request_id: &str,
) {
    queue_deferred_replay_with(app, state, broker, project_id, request_id, true);
}

fn queue_deferred_replay_with(
    app: &AppHandle,
    state: &AppState,
    broker: &Broker,
    project_id: &str,
    request_id: &str,
    wait_for_restart: bool,
) {
    // The flusher reads and removes the queue under the same lock, so an answer arriving
    // during a flush cannot be read-then-deleted away.
    let _flush = state.replay_flush.lock().unwrap_or_else(|p| p.into_inner());
    if let Err(err) = broker.clear_deferred(request_id) {
        tracing::warn!(project = %project_id, request = %request_id, error = %err, "could not clear a deferred marker");
    }
    // Answering a restored prompt is the operator taking control back; any manual-stop
    // marker from before it no longer applies, and the replay below is the continuation.
    broker.clear_manual_stop();
    let prompt = format!(
        "[Deepsand] The operator answered request {request_id}, which was left pending when \
         this sandbox stopped. Call deepsand_check_request with request_id \"{request_id}\" to \
         read the decision or presentation, then continue from where you left off."
    );
    state.begin_replay_input(project_id);
    if let Err(err) = broker.queue_replay(&prompt) {
        tracing::warn!(project = %project_id, request = %request_id, error = %err, "could not queue a replay prompt");
        let held = state.finish_replay_input(project_id);
        let _ = write_replay_held(state, project_id, held);
        return;
    }
    spawn_replay_flush(app.clone(), project_id.to_string(), wait_for_restart);
}

/// Whether a popup (pending in this process or still open in the request spool) owns this
/// project's conversation. The spool is the durable truth: a restored popup can exist before
/// the broker thread has scanned it into the pending set, and checking only memory is how
/// `/continue` raced an unanswered restored prompt.
fn left_on_gui_prompt(state: &AppState, broker: &Broker, project_id: &str) -> bool {
    state
        .pending_requests()
        .iter()
        .any(|request| request.project == project_id && request.kind.holds_sandbox())
        || !broker.open_request_ids().is_empty()
}

/// Queue `/continue` for a start that resumed an earlier conversation.
///
/// Called by `start_session_impl` after resolving the global auto-continue setting and the
/// project's override, so an ordinary Run and launch resume share one rule. It uses the same
/// replay flusher as a restored popup answer, so it waits for the prompt to report itself
/// ready, submits text and Enter separately, and holds operator input until it has gone.
/// A project with a restored answer already queued, an open popup, or a manual stop does not
/// get this: the answer's replay is the turn continuation, a popup owns the conversation, and
/// a hand-stopped run must stay stopped.
pub fn queue_auto_continue(app: &AppHandle, state: &AppState, project_id: &str) -> bool {
    let broker = state.broker(project_id);
    if broker.has_replays() {
        tracing::info!(
            project = %project_id,
            "a replay prompt is already queued; skipping automatic /continue"
        );
        return false;
    }
    if broker.manual_stop_set() {
        tracing::info!(
            project = %project_id,
            "the last run was stopped by hand; skipping automatic /continue"
        );
        return false;
    }
    // A restored popup is already the conversation's next step. `/continue` would either be
    // typed into a frozen sandbox or start the turn ahead of the operator's answer.
    if left_on_gui_prompt(state, &broker, project_id) {
        tracing::info!(
            project = %project_id,
            "a GUI prompt owns the resumed conversation; skipping automatic /continue"
        );
        return false;
    }
    state.begin_replay_input(project_id);
    if let Err(err) = broker.queue_replay("/continue") {
        tracing::warn!(project = %project_id, %err, "could not queue /continue for a resumed project");
        let held = state.finish_replay_input(project_id);
        let _ = write_replay_held(state, project_id, held);
        return false;
    }
    spawn_replay_flush(app.clone(), project_id.to_string(), false);
    true
}

/// Deliver queued replay prompts once the resumed CLI is actually at its prompt.
///
/// An answer that granted a mount restarts the container; `wait_for_restart` holds the replay
/// until that restart has stopped the old session. After that, the patched CLI's `promptReady`
/// is authoritative: it stays false while a resumed session is still loading, while a native
/// prompt owns the screen, and while a turn is running. An older image without the field falls
/// back to the previous idle-and-fresh heuristic after the grace period.
/// Whether a popup currently owns this sandbox's conversation.
fn replay_popup_holds(state: &AppState, project_id: &str) -> bool {
    state
        .pending_requests()
        .iter()
        .any(|request| request.project == project_id && request.kind.holds_sandbox())
}

/// An automatic `/continue` must never share a flush with a restored popup's answer: the
/// answer is the continuation, and `/continue` in front of it starts a turn the answer then
/// races. Drop every `/continue` when a real answer is queued, and also when the request
/// spool says a prompt is still being answered (the answer's replay may not have been queued
/// yet -- `/continue` must not jump in front of it).
fn prune_replay_prompts(prompts: Vec<String>, prompt_still_pending: bool) -> Vec<String> {
    if prompt_still_pending || prompts.iter().any(|prompt| prompt != "/continue") {
        prompts
            .into_iter()
            .filter(|prompt| prompt != "/continue")
            .collect()
    } else {
        prompts
    }
}

/// The activity clock value that changes when a busy/idle state transition happens. Reading it
/// before sending lets a quick turn (one that starts and finishes between polls) still count
/// as accepted instead of being re-pasted.
fn activity_transition_baseline(broker: &Broker) -> Option<i64> {
    broker.read_activity().map(|activity| activity.since_ms)
}

/// Wait until the CLI accepted the prompt: the turn is busy, or the activity state transitioned
/// after we sent it (a fast turn that already finished still changed `sinceMs`).
fn wait_for_replay_acceptance(
    state: &AppState,
    broker: &Broker,
    project_id: &str,
    timeout: Duration,
    baseline_since: Option<i64>,
) -> bool {
    let began = Instant::now();
    loop {
        if !state.is_running(project_id) {
            return false;
        }
        if let Some(activity) = broker.read_activity() {
            if activity.turn_is_busy() {
                return true;
            }
            if baseline_since.is_some_and(|baseline| activity.since_ms != baseline) {
                return true;
            }
        }
        if began.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Send Enter, retrying a failed write once.
fn send_replay_enter(state: &AppState, project_id: &str) -> bool {
    for attempt in 0..2 {
        match write_to_session_internal(state, project_id.to_string(), "\r".to_string()) {
            Ok(()) => return true,
            Err(err) if attempt == 0 => {
                tracing::warn!(project = %project_id, error = %err, "replay Enter failed; retrying once");
                std::thread::sleep(Duration::from_millis(150));
            }
            Err(err) => {
                tracing::warn!(
                    project = %project_id,
                    error = %err,
                    "a replay prompt's Enter could not be delivered"
                );
            }
        }
    }
    false
}

/// Send one replay prompt as text, then Enter after the prompt has had time to render.
///
/// A single PTY read containing both text and Enter is split by the CLI's input parser into
/// two handlers in the same tick; the Enter handler then sees the old (empty) buffer and
/// submits nothing, leaving the text sitting in the prompt. The retry loop therefore keeps
/// sending lone Enters (which submit the existing buffer) until the activity report shows a
/// state transition, and only clears and re-pastes if that never happens. A failure to write
/// the text itself is returned as an error so the caller requeues.
fn deliver_replay_prompt(
    state: &AppState,
    broker: &Broker,
    project_id: &str,
    prompt: &str,
) -> CmdResult<()> {
    let baseline = activity_transition_baseline(broker);
    write_to_session_internal(state, project_id.to_string(), prompt.to_string())?;
    std::thread::sleep(Duration::from_millis(250));
    if send_replay_enter(state, project_id)
        && wait_for_replay_acceptance(
            state,
            broker,
            project_id,
            Duration::from_millis(2500),
            baseline,
        )
    {
        return Ok(());
    }
    if !state.is_running(project_id) {
        return Err("the sandbox stopped before the replay prompt could be submitted".to_string());
    }
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(400));
        if !state.is_running(project_id) {
            return Err(
                "the sandbox stopped before the replay prompt could be submitted".to_string()
            );
        }
        if send_replay_enter(state, project_id)
            && wait_for_replay_acceptance(
                state,
                broker,
                project_id,
                Duration::from_millis(1500),
                baseline,
            )
        {
            return Ok(());
        }
    }
    // Still idle: the text may never have landed (or a coalesced read swallowed it). Clear the
    // input line and resend once, then keep retrying lone Enters rather than stranding it.
    tracing::warn!(
        project = %project_id,
        "the replay prompt was not accepted; clearing the prompt and retrying once"
    );
    let _ = write_to_session_internal(state, project_id.to_string(), "\u{15}".to_string());
    std::thread::sleep(Duration::from_millis(150));
    write_to_session_internal(state, project_id.to_string(), prompt.to_string())?;
    std::thread::sleep(Duration::from_millis(300));
    if send_replay_enter(state, project_id)
        && wait_for_replay_acceptance(
            state,
            broker,
            project_id,
            Duration::from_millis(2500),
            baseline,
        )
    {
        return Ok(());
    }
    for _ in 0..2 {
        std::thread::sleep(Duration::from_millis(400));
        if !state.is_running(project_id) {
            return Err(
                "the sandbox stopped before the replay prompt could be submitted".to_string()
            );
        }
        if send_replay_enter(state, project_id)
            && wait_for_replay_acceptance(
                state,
                broker,
                project_id,
                Duration::from_millis(1500),
                baseline,
            )
        {
            return Ok(());
        }
    }
    tracing::warn!(
        project = %project_id,
        "a replay prompt could not be confirmed as submitted; leaving the prompt as the CLI has it"
    );
    Ok(())
}

fn spawn_replay_flush(app: AppHandle, project_id: String, wait_for_restart: bool) {
    let _ = std::thread::Builder::new()
        .name(format!("deepsand-replay-{project_id}"))
        .spawn(move || {
            let state = app.state::<AppState>();
            let restart_epoch = state.stop_epoch(&project_id);
            if !wait_for_restart {
                // Let the thaw that follows an answer reach the container; the readiness loop
                // below is what actually gates the prompt.
                std::thread::sleep(Duration::from_millis(150));
            }
            let started = Instant::now();
            let mut ready_since: Option<Instant> = None;
            let mut saw_prompt_readiness = false;
            loop {
                if state.is_shutting_down() {
                    return;
                }
                // A grant answer restarts the container after a 2.5 s hand-off. The old
                // session is still at its prompt (and may still report ready), so do not
                // deliver into it; wait for the stop clock to move and the new session to come
                // up instead.
                if wait_for_restart && state.stop_epoch(&project_id) == restart_epoch {
                    ready_since = None;
                    if started.elapsed() >= Duration::from_secs(30 * 60) {
                        tracing::info!(
                            project = %project_id,
                            "the restart for a replay never happened; leaving the replay queued"
                        );
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
                if !state.is_running(&project_id) {
                    ready_since = None;
                    // If the session is gone (stopped, restarted for a grant, or waiting for
                    // the next Run), leave the replay queued rather than spinning forever. The
                    // next start sees `has_replays()` and spawns another flusher.
                    if started.elapsed() >= Duration::from_secs(90) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
                // A popup owns the conversation and may freeze the sandbox. Deliver nothing
                // until every popup is answered; its answer may queue a replay of its own.
                if replay_popup_holds(&state, &project_id) {
                    ready_since = None;
                    if started.elapsed() >= Duration::from_secs(30 * 60) {
                        tracing::info!(
                            project = %project_id,
                            "a popup stayed open; leaving the replay prompt queued"
                        );
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }

                let broker = state.broker(&project_id);
                let activity = broker.read_activity();
                if activity
                    .as_ref()
                    .is_some_and(|activity| activity.reports_prompt_readiness())
                {
                    saw_prompt_readiness = true;
                }
                // The current CLI reports `promptReady`, which is false while a resumed session
                // is still loading, while a native prompt owns the screen and while a turn is
                // running — so a startup `/continue` or restored answer waits for the real
                // prompt instead of the first idle-looking frame. An older image falls back to
                // the idle-and-fresh heuristic.
                let ready = activity
                    .as_ref()
                    .is_some_and(|activity| activity.ready_for_replay(now_ms(), 30_000));
                if ready {
                    let since = *ready_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= Duration::from_millis(300) {
                        break;
                    }
                } else {
                    ready_since = None;
                }

                if started.elapsed() >= Duration::from_secs(90) {
                    match activity.as_ref() {
                        // An older image has no activity report; writing then is better than
                        // losing the answer.
                        None if !saw_prompt_readiness => break,
                        // The patched CLI clears its report when a session starts; a missing
                        // report during a restart is not readiness yet.
                        None => {
                            if started.elapsed() >= Duration::from_secs(30 * 60) {
                                tracing::info!(
                                    project = %project_id,
                                    "the sandbox never reported its prompt ready; leaving the replay prompt queued"
                                );
                                return;
                            }
                        }
                        // `promptReady` is authoritative: a busy turn, a loaded false prompt or
                        // a native dialog keeps the replay queued rather than guessing.
                        Some(activity) if activity.reports_prompt_readiness() => {
                            if started.elapsed() >= Duration::from_secs(30 * 60) {
                                tracing::info!(
                                    project = %project_id,
                                    busy = activity.turn_is_busy(),
                                    prompt_ready = ?activity.prompt_ready,
                                    "the sandbox never became ready; leaving the replay prompt queued"
                                );
                                return;
                            }
                        }
                        // The old activity shape cannot tell a turn from a background process.
                        Some(activity) if activity.turn_busy.is_none() && activity.busy => {
                            tracing::info!(
                                project = %project_id,
                                "the resumed sandbox is busy; leaving its replay prompt queued"
                            );
                            return;
                        }
                        Some(activity) if activity.turn_busy.is_some() && activity.turn_is_busy() => {
                            if started.elapsed() >= Duration::from_secs(30 * 60) {
                                tracing::info!(
                                    project = %project_id,
                                    "the sandbox stayed busy; leaving its replay prompt queued"
                                );
                                return;
                            }
                        }
                        Some(_) => break,
                    }
                }
                std::thread::sleep(Duration::from_millis(250));
            }

            let broker = state.broker(&project_id);
            // Hold the queue lock across the short delivery. Queueing another replay waits for
            // it, and a second flusher cannot take the same prompts; the lock is never held
            // while waiting for the CLI to become ready above.
            let flush_guard = state.replay_flush.lock().unwrap_or_else(|p| p.into_inner());
            let prompts = broker.take_replays();
            if prompts.is_empty() {
                let held = state.finish_replay_input(&project_id);
                let _ = write_replay_held(&state, &project_id, held);
                return;
            }
            // The pending set can be cleared a tick before the answer's replay is queued.
            // The spool (open request or deferred mark) still proves a prompt is being
            // answered, so a stale `/continue` from an earlier run cannot start a turn in
            // that gap and make the CLI re-execute the pending prompt tool call.
            let prompt_waiting = replay_popup_holds(&state, &project_id)
                || !broker.deferred_ids().is_empty()
                || !broker.open_request_ids().is_empty();
            let prompts = prune_replay_prompts(prompts, prompt_waiting);
            if prompts.is_empty() {
                let held = state.finish_replay_input(&project_id);
                let _ = write_replay_held(&state, &project_id, held);
                return;
            }
            state.begin_replay_input(&project_id);

            let mut remaining = prompts.into_iter();
            let mut failed: Option<(String, String)> = None;
            while let Some(prompt) = remaining.next() {
                // A popup that appeared between queueing and reaching the prompt owns the
                // conversation now. `/continue` is dropped -- the operator's answer resumes the
                // turn instead -- while a restored answer stays queued for after the popup.
                if replay_popup_holds(&state, &project_id) {
                    if prompt == "/continue" {
                        tracing::info!(
                            project = %project_id,
                            "a popup is waiting; skipping automatic /continue"
                        );
                        continue;
                    }
                    let _ = broker.queue_replay(&prompt);
                    for rest in remaining.by_ref() {
                        let _ = broker.queue_replay(&rest);
                    }
                    drop(flush_guard);
                    spawn_replay_flush(app.clone(), project_id, false);
                    return;
                }
                match deliver_replay_prompt(&state, &broker, &project_id, &prompt) {
                    Ok(()) => {
                        // The replay is an operator-driven turn; the manual-stop marker from
                        // before it no longer describes how the conversation was left.
                        broker.clear_manual_stop();
                    }
                    Err(err) => {
                        failed = Some((prompt, err));
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(180));
            }

            if let Some((prompt, err)) = failed {
                tracing::warn!(project = %project_id, error = %err, "a replay prompt could not be delivered");
                let _ = broker.queue_replay(&prompt);
                for rest in remaining.by_ref() {
                    let _ = broker.queue_replay(&rest);
                }
                drop(flush_guard);
                if state.is_running(&project_id) {
                    // The session was there but the write was refused. A later attempt is
                    // better than releasing the held input into the middle of the message.
                    spawn_replay_flush(app.clone(), project_id, false);
                } else {
                    let held = state.finish_replay_input(&project_id);
                    let _ = write_replay_held(&state, &project_id, held);
                }
                return;
            }

            // Nothing typed during the replay is lost, and nothing joins the replay message:
            // drain the hold into the prompt only after every replay Enter has been sent.
            loop {
                let held = state.take_replay_input(&project_id);
                if held.is_empty() {
                    break;
                }
                if let Err(err) = write_replay_held(&state, &project_id, held) {
                    tracing::warn!(project = %project_id, error = %err, "held operator input could not be delivered after a replay");
                    break;
                }
            }
            let tail = state.finish_replay_input(&project_id);
            let _ = write_replay_held(&state, &project_id, tail);
            drop(flush_guard);
        });
}

/// `async` on purpose: answering a secret reaches the OS keystore and writes the project's
/// encrypted store. A synchronous Tauri command runs on the UI thread, so any slow keystore
/// call there is a window that stops painting. The re-entrant-lock deadlock this command used
/// to have is fixed, but nothing that may block belongs on that thread.
#[tauri::command]
pub async fn answer_request(app: AppHandle, state: State<'_, AppState>, payload: DecisionPayload) -> CmdResult<bool> {
    answer_request_impl(&app, &state, payload)
}

pub fn answer_request_impl(app: &AppHandle, state: &AppState, payload: DecisionPayload) -> CmdResult<bool> {

    let request_id = payload.request_id.clone();
    let request = state
        .resolve_request(&request_id)
        .ok_or_else(|| format!("request {request_id} is no longer waiting for a decision"))?;
    let deferred = request.deferred;
    // Answering a dialog is activity. Without this, a sandbox that had also become idle
    // while the dialog was open would be thawed by the decision and then paused again on the
    // next tick, because its quiet clock was still old.
    state.note_user_input(&request.project);

    let broker = state.broker(&request.project);
    // Answering a dialog is the operator taking control back; a manual stop from before it
    // no longer describes how the conversation was left.
    broker.clear_manual_stop();
    let allow = payload.decision.eq_ignore_ascii_case("allow");
    // "Not now" is a refusal, but not a final one: the model is told it may ask once more
    // later. Anything this build does not recognise is a final refusal, so a typo can only
    // ever produce the stricter answer.
    let defer = payload.decision.eq_ignore_ascii_case("defer");
    let access = match payload.access.as_deref() {
        Some("write") => Access::ReadWrite,
        Some("read") => Access::ReadOnly,
        _ => request.requested_access(),
    };
    let operator_path = payload
        .host_path
        .clone()
        .filter(|p| !p.trim().is_empty())
        .or_else(|| request.claimed_host_path().map(str::to_string));

    // Named `guard`, not `store`, so it never shadows the `store()` helper.
    let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());

    if !allow {
        let decision = if defer { "defer" } else { "deny" };

        // "Don't ask again" is a decision the host enforces, not advice to the model.
        //
        // Recording it here is what turns the answer into something every later request is
        // checked against: a refused directory is stored as a path (covering everything
        // beneath it), and a refused destination as a host (covering every subdomain). A
        // "not now" records nothing -- the operator did not say never.
        //
        // A failure to store the block is logged and audited rather than returned: the
        // sandbox is frozen while this dialog is open, so refusing to answer because the
        // disk is full would leave the operator with no way to continue at all. The deny
        // still reaches the model; what is lost is its permanence, and that is written down.
        let mut blocked_network = false;
        if !defer {
            match record_block(&mut guard, &request, &payload, operator_path.as_deref()) {
                Ok(changed) => blocked_network = changed,
                Err(err) => {
                    tracing::error!(
                        project = %request.project,
                        error = %err,
                        "the permanent refusal could not be stored"
                    );
                    guard.append_audit(
                        &request.project,
                        &format!("BLOCK FAILED {}: {err}", request.description()),
                    );
                }
            }
        }

        let response = if defer {
            PermissionResponse::defer(&request_id, payload.message.clone())
        } else {
            PermissionResponse::deny(&request_id, payload.message.clone())
        };
        broker.answer(&response).map_err(fail)?;
        broker.clear_request(&request_id);
        if deferred {
            queue_deferred_replay(app, state, &broker, &request.project, &request_id);
        }
        guard.append_audit(
            &request.project,
            &format!(
                "{}  {} ({})",
                if defer { "DEFER" } else { "DENY" },
                request.description(),
                if payload.message.is_empty() { "no reason given" } else { &payload.message }
            ),
        );
        // A deny that stored a host block must reach the proxy that is already running, or
        // the block would only take effect at the next start -- which is exactly the kind
        // of "it says no but it still works" gap this is meant to close.
        if blocked_network {
            let handle = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = tauri::Manager::state::<AppState>(&handle);
                refresh_proxies(&state).await;
            });
        }
        drop(guard);
        let _ = app.emit(
            events::BROKER_RESOLVED,
            serde_json::json!({ "requestId": request_id, "decision": decision }),
        );
        return Ok(false);
    }

    // Network and tool requests change what the project can reach, not what it can
    // see, so they are answered before a directory is required. Both are refused with
    // a reason rather than applied blindly, so the operator is told why nothing
    // happened instead of being left guessing.
    match request.kind {
        RequestKind::NetworkAccess => {
            let patterns = payload
                .patterns
                .clone()
                .filter(|list| !list.is_empty())
                .unwrap_or_else(|| request.requested_patterns());

            // The same engine that enforces the list validates it, so an entry that
            // could never match is refused here rather than stored as a dead rule the
            // operator believes is in force.
            let validation = allowlist::validate(&patterns);
            let in_allowlisted_mode =
                matches!(guard.project(&request.project).map(|p| &p.network), Ok(NetworkPolicy::Allowlisted { .. }));
            // Approving something the operator has blocked would be a grant that the very
            // next request check refuses. The way out is the Permissions tab, where the
            // block is visible and removable -- not a dialog that quietly reverses it.
            let blocked_pattern = guard.project(&request.project).ok().and_then(|project| {
                patterns.iter().find_map(|pattern| {
                    deepsand_core::blocks::blocked_host(&project.blocked_hosts, pattern)
                        .map(|blocked| (pattern.clone(), blocked))
                })
            });

            let refusal = if !validation.is_acceptable() {
                Some(validation.problems.join("; "))
            } else if let Some((pattern, blocked)) = &blocked_pattern {
                Some(format!(
                    "{blocked} is blocked for this project, and {pattern} is covered by that block. \
                     Remove the block in Permissions before allowing it."
                ))
            } else if !in_allowlisted_mode {
                // Refused rather than acted on: the only way an entry could take
                // effect is by switching the project's whole network mode, which
                // would restrict everything else as a side effect of approving one
                // host. That is the operator's decision to make deliberately.
                Some(format!(
                    "This project is not in allowlisted network mode, so an allowlist entry would have no \
                     effect. Switch the project to 'Allowlisted' first. Asked for: {}",
                    patterns.join(", ")
                ))
            } else {
                None
            };

            if let Some(message) = refusal {
                broker
                    .answer(&PermissionResponse::deny(&request_id, &message))
                    .map_err(fail)?;
                broker.clear_request(&request_id);
                if deferred {
                    queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                }
                guard.append_audit(
                    &request.project,
                    &format!("DENY  network {} ({message})", patterns.join(", ")),
                );
                drop(guard);
                let _ = app.emit(
                    events::BROKER_RESOLVED,
                    serde_json::json!({ "requestId": request_id, "decision": "deny" }),
                );
                return Ok(false);
            }

            {
                let project = guard.project_mut(&request.project).map_err(fail)?;
                let mut entries = match &project.network {
                    NetworkPolicy::Allowlisted { allow } => allow.clone(),
                    _ => Vec::new(),
                };
                entries.extend(patterns.iter().cloned());
                entries.sort();
                entries.dedup();
                project.network = NetworkPolicy::Allowlisted { allow: entries };
            }
            guard.save().map_err(fail)?;
            guard.append_audit(
                &request.project,
                &format!("ALLOW network {}", patterns.join(", ")),
            );
            drop(guard);

            broker
                .answer(&PermissionResponse::allow(
                    &request_id,
                    format!(
                        "Approved. These destinations are now reachable for this project: {}.                          Retry the command that was blocked; it does not need a restart.",
                        patterns.join(", ")
                    ),
                    None,
                    false,
                ))
                .map_err(fail)?;
            broker.clear_request(&request_id);
            if deferred {
                queue_deferred_replay(app, state, &broker, &request.project, &request_id);
            }

            // Push the new list into the live proxy so the agent's next attempt
            // succeeds without a restart.
            {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let state = tauri::Manager::state::<AppState>(&handle);
                    refresh_proxies(&state).await;
                });
            }

            let _ = app.emit(
                events::BROKER_RESOLVED,
                serde_json::json!({ "requestId": request_id, "decision": "allow" }),
            );
            return Ok(true);
        }

        RequestKind::Secret => {
            // What the operator settled on wins over what the sandbox claimed: the request
            // is a prefill, not an instruction, and the operator may have replaced either
            // half of it in the dialog.
            let name = payload
                .secret_name
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .or_else(|| request.secret_name())
                .unwrap_or_default();
            let value = payload
                .secret_value
                .clone()
                .filter(|value| !value.is_empty())
                .or_else(|| request.secret_value())
                .unwrap_or_default();

            let refusal = if name.is_empty() {
                Some(
                    "a secret needs a name, and neither the operator nor the sandbox supplied one."
                        .to_string(),
                )
            } else {
                match deepsand_core::secrets::validate_name(&name) {
                    Err(err) => Some(format!("that name cannot be used as a secret: {err}")),
                    Ok(name) if deepsand_core::secrets::reserved_names().contains(&name) => {
                        Some(format!("{name} is reserved by Deepsand and cannot be set as a secret."))
                    }
                    Ok(name) if value.is_empty() => Some(format!(
                        "{name} was approved without a value, so there is nothing to hand to the sandbox yet."
                    )),
                    Ok(_) => None,
                }
            };

            if let Some(refusal) = refusal {
                broker
                    .answer(&PermissionResponse::deny(&request_id, &refusal))
                    .map_err(fail)?;
                // Leaving the request file behind re-announces it on the next tick -- and,
                // worse, on the next launch -- so a refused secret would keep coming back.
                broker.clear_request(&request_id);
                if deferred {
                    queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                }
                guard.append_audit(&request.project, &format!("DENY  secret ({refusal})"));
                drop(guard);
                let _ = app.emit(
                    events::BROKER_RESOLVED,
                    serde_json::json!({ "requestId": request_id, "decision": "deny" }),
                );
                return Ok(false);
            }

            // The store lock must not be held across the keystore work, and must never be
            // taken a second time from this thread. `store(&state)` locks the same
            // `Mutex<Store>` that `guard` already holds, and a re-entrant lock on a
            // `std::sync::Mutex` deadlocks instead of failing. That is what froze the whole
            // window on "Grant access": the command was synchronous then, so it ran on the UI
            // thread and never returned, and nothing was saved, answered or cleared. Read
            // what is needed, drop the guard, then do the slow part.
            let data_dir = guard.data_dir().to_path_buf();
            drop(guard);

            let stored = deepsand_core::secrets::Secrets::open(&data_dir, &request.project)
                .and_then(|secrets| secrets.set(&name, &value));
            let outcome = answer_secret_request(&broker, &request_id, &name, &value, || {
                stored.map_err(|err| err.to_string())
            });

            match outcome {
                Ok(()) => {
                    store(&state).append_audit(&request.project, &format!("ALLOW secret {name}"));
                    tracing::info!("a secret was added from an approved request");
                    let _ = app.emit(
                        events::BROKER_RESOLVED,
                        serde_json::json!({ "requestId": request_id, "decision": "allow" }),
                    );
                    let _ = app.emit(
                        events::STATE_CHANGED,
                        serde_json::json!({ "reason": "secret-added" }),
                    );
                    if deferred {
                        queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                    }
                    return Ok(true);
                }
                Err(message) => {
                    store(&state).append_audit(
                        &request.project,
                        &format!("DENY  secret {name} ({message})"),
                    );
                    let _ = app.emit(
                        events::BROKER_RESOLVED,
                        serde_json::json!({
                            "requestId": request_id,
                            "decision": "deny",
                            "reason": message
                        }),
                    );
                    // `Ok(false)`, not an error: the answer did arrive. The window shows
                    // "Nothing was applied", the model gets the reason, and the dialog is
                    // gone. An `Err` here would report a delivery failure for a decision
                    // that was delivered.
                    if deferred {
                        queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                    }
                    return Ok(false);
                }
            }
        }

        RequestKind::ToolInstall => {
            let requested = payload
                .tools
                .clone()
                .filter(|list| !list.is_empty())
                .unwrap_or_else(|| request.requested_tools());

            // Refuse anything unknown or impossible, with the catalogue's own reason,
            // rather than storing an id the build would silently drop.
            let mut refusal = None;
            for id in &requested {
                match deepsand_core::tools::find(id) {
                    None => {
                        refusal = Some(format!("'{id}' is not a tool Deepsand knows about."));
                        break;
                    }
                    Some(tool) => {
                        if let Some(reason) = deepsand_core::tools::unavailable_reason(tool) {
                            refusal = Some(reason);
                            break;
                        }
                    }
                }
            }

            if let Some(message) = refusal {
                broker
                    .answer(&PermissionResponse::deny(&request_id, &message))
                    .map_err(fail)?;
                broker.clear_request(&request_id);
                if deferred {
                    queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                }
                guard.append_audit(
                    &request.project,
                    &format!("DENY  tool {} ({message})", requested.join(", ")),
                );
                drop(guard);
                let _ = app.emit(
                    events::BROKER_RESOLVED,
                    serde_json::json!({ "requestId": request_id, "decision": "deny" }),
                );
                return Ok(false);
            }

            let applied = {
                let app_settings = guard.settings().clone();
                let project = guard.project_mut(&request.project).map_err(fail)?;
                project.seed_tool_modes();
                for id in &requested {
                    project.tool_modes.insert(id.clone(), ToolMode::Enabled);
                }
                project.tools = Some(project.effective_tools(&app_settings));
                project.tools.clone().unwrap_or_default()
            };
            guard.save().map_err(fail)?;
            guard.append_audit(
                &request.project,
                &format!(
                    "ALLOW tool {} (image rebuild needed before it is installed)",
                    requested.join(", ")
                ),
            );
            drop(guard);

            broker
                .answer(&PermissionResponse::allow(
                    &request_id,
                    format!(
                        "Approved: {}. The tool is added to this project, but it is baked into the                          container image, so it will not be on PATH until the image has been rebuilt                          and the sandbox restarted. Do not try to install it yourself in the meantime;                          it would not persist.",
                        applied.join(", ")
                    ),
                    None,
                    // Signals to the operator that a rebuild is outstanding.
                    true,
                ))
                .map_err(fail)?;
            broker.clear_request(&request_id);
            if deferred {
                queue_deferred_replay(app, state, &broker, &request.project, &request_id);
            }
            let _ = app.emit(
                events::BROKER_RESOLVED,
                serde_json::json!({ "requestId": request_id, "decision": "allow" }),
            );
            return Ok(true);
        }

        // A package request has the same answer as a tool request -- stored on the project,
        // installed by the build, unusable until the image is rebuilt and the sandbox
        // restarted -- but the list comes from the agent rather than the catalogue. So it is
        // re-validated here. `sanitize_args` already filtered the spool's copy for the
        // dialog; that is a courtesy to the window, and this is the check that decides what
        // reaches an `apt-get install` argument list.
        RequestKind::PackageInstall => {
            let named = payload
                .packages
                .clone()
                .filter(|list| !list.is_empty())
                .unwrap_or_else(|| request.requested_packages());

            let invalid = deepsand_core::packages::invalid(&named);
            let packages = deepsand_core::packages::normalise(&named);
            let refusal = if !invalid.is_empty() {
                Some(format!(
                    "This is not a Debian package name, so nothing was installed: {}. Names are \
                     lower case letters, digits, '+', '-' and '.', and apt is never handed \
                     anything else.",
                    invalid.join(", ")
                ))
            } else if packages.is_empty() {
                Some("No package was named, so there was nothing to install.".to_string())
            } else {
                None
            };

            if let Some(message) = refusal {
                broker
                    .answer(&PermissionResponse::deny(&request_id, &message))
                    .map_err(fail)?;
                broker.clear_request(&request_id);
                if deferred {
                    queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                }
                guard.append_audit(
                    &request.project,
                    &format!("DENY  package {} ({message})", named.join(", ")),
                );
                drop(guard);
                let _ = app.emit(
                    events::BROKER_RESOLVED,
                    serde_json::json!({
                        "requestId": request_id,
                        "decision": "deny",
                        "reason": message,
                    }),
                );
                return Ok(false);
            }

            {
                let project = guard.project_mut(&request.project).map_err(fail)?;
                let mut ids = project.packages.clone();
                ids.extend(packages.iter().cloned());
                project.packages = deepsand_core::packages::normalise(&ids);
            }
            guard.save().map_err(fail)?;
            guard.append_audit(
                &request.project,
                &format!(
                    "ALLOW package {} (image rebuild needed before it is installed)",
                    packages.join(", ")
                ),
            );
            drop(guard);

            broker
                .answer(&PermissionResponse::allow(
                    &request_id,
                    format!(
                        "Approved: {}. Debian packages are installed by this project's image \
                         build, as root, so it is not available yet: the image has to be rebuilt \
                         and the sandbox restarted, which the next Run of this project does. Do \
                         not run apt-get install yourself in the meantime -- this sandbox has no \
                         root and a read-only filesystem, so it cannot install anything into \
                         itself, and this is now on the project rather than being something to \
                         retry.",
                        deepsand_core::packages::list_phrase(&packages)
                    ),
                    None,
                    // Signals to the operator that a rebuild is outstanding.
                    true,
                ))
                .map_err(fail)?;
            broker.clear_request(&request_id);
            if deferred {
                queue_deferred_replay(app, state, &broker, &request.project, &request_id);
            }
            let _ = app.emit(
                events::BROKER_RESOLVED,
                serde_json::json!({ "requestId": request_id, "decision": "allow" }),
            );
            return Ok(true);
        }

        // A presentation is not a permission decision and has its own answer command.
        // Reaching here means a caller used the wrong command; refuse rather than turn a
        // click into a directory grant.
        RequestKind::PresentHtml | RequestKind::ShowImage => {
            drop(guard);
            return Err("a presentation is answered with answer_presentation, not answer_request."
                .to_string());
        }

        // Directory needs were already handled above.
        RequestKind::DirectoryAccess | RequestKind::LocateResource => {}
    }

    let Some(host_path) = operator_path else {
        let message = "no directory was chosen, so there was nothing to share";
        broker.answer(&PermissionResponse::deny(&request_id, message)).map_err(fail)?;
        broker.clear_request(&request_id);
        if deferred {
            queue_deferred_replay(app, state, &broker, &request.project, &request_id);
        }
        guard.append_audit(&request.project, &format!("DENY  {} ({message})", request.description()));
        drop(guard);
        let _ = app.emit(
            events::BROKER_RESOLVED,
            serde_json::json!({ "requestId": request_id, "decision": "deny" }),
        );
        return Ok(false);
    };

    // Everything is re-validated here. The UI already checked it, but a grant
    // must never be able to enter the store that the guards would refuse.
    let grant_result = guard.add_grant(
        &request.project,
        &host_path,
        access,
        "",
        request.purpose().as_deref().unwrap_or_default(),
        GrantSource::Request,
    );
    drop(guard);

    match grant_result {
        Ok(grant) => {
            broker
                .answer(&PermissionResponse::allow(
                    &request_id,
                    payload.message.clone(),
                    Some(GrantSpec {
                        host_path: grant.host_path.clone(),
                        container_path: grant.container_path.clone(),
                        access: grant.access,
                    }),
                    true,
                ))
                .map_err(fail)?;
            broker.clear_request(&request_id);
            store(&state).append_audit(
                &request.project,
                &format!(
                    "ALLOW {} {} -> {} ({})",
                    grant.access.label(),
                    grant.host_path,
                    grant.container_path,
                    request.description()
                ),
            );
            let _ = app.emit(
                events::BROKER_RESOLVED,
                serde_json::json!({
                    "requestId": request_id,
                    "decision": "allow",
                    "hostPath": grant.host_path,
                    "containerPath": grant.container_path,
                }),
            );

            // A new bind mount cannot be added to a live container, so the
            // sandbox is recreated and its session resumed. That happens on a
            // background task so the dialog closes immediately rather than
            // waiting out the hand-off grace period.
            let auto = {
                let guard = store(&state);
                guard.settings().auto_restart_on_grant
            };
            let wants_restart = payload.restart.unwrap_or(auto);
            let restarting = wants_restart && state.is_running(&request.project);
            if deferred {
                if restarting {
                    // The old session is still alive and may look ready, but it is about to
                    // be replaced; hold the answer's replay for the restarted sandbox.
                    queue_deferred_replay_after_restart(
                        app,
                        state,
                        &broker,
                        &request.project,
                        &request_id,
                    );
                } else {
                    queue_deferred_replay(app, state, &broker, &request.project, &request_id);
                }
            }
            if restarting {
                let restart_app = app.clone();
                let project_id = request.project.clone();
                tauri::async_runtime::spawn(restart_after_grant(restart_app, project_id));
            }
            let _ = app.emit(events::STATE_CHANGED, serde_json::json!({ "reason": "grant-added" }));
            Ok(true)
        }
        Err(err) => {
            let message = err.to_string();
            broker
                .answer(&PermissionResponse::deny(&request_id, &message))
                .map_err(fail)?;
            broker.clear_request(&request_id);
            if deferred {
                queue_deferred_replay(app, state, &broker, &request.project, &request_id);
            }
            store(&state).append_audit(
                &request.project,
                &format!("DENY  {} (refused by policy: {message})", request.description()),
            );
            let _ = app.emit(
                events::BROKER_RESOLVED,
                serde_json::json!({ "requestId": request_id, "decision": "deny", "reason": message }),
            );
            Err(message)
        }
    }
}

/// Replace a running sandbox so a newly approved mount takes effect.
///
/// Runs as its own task so the operator's dialog is not held open: the
/// in-container MCP bridge needs a moment to deliver the approval to the model
/// before the container it lives in disappears.
async fn restart_after_grant(app: AppHandle, project_id: String) {
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let state = app.state::<AppState>();
    state.stop_session_internal(&project_id);
    // A grant-triggered restart is a background start: its failure has no caller waiting to
    // show it, so it keeps the SESSION_STATUS error event.
    let _ = start_session_impl(&app, &state, project_id, Some(true), false).await;
}

/// Hold the project's sandbox still while an operator decision is open or the agent has been
/// idle, and thaw it once neither is true.
///
/// "Decision" includes a presentation: a preview or a question form is something the agent
/// asked the operator to look at or answer, and letting it keep working means it can act on an
/// answer that has not been given yet. The panel is the dialog, from the sandbox's point of
/// view; only the window's surface differs.
///
/// Idleness is the second reason. The patched CLI reports when its prompt is waiting (see
/// `runtime/bin/patch-deepcode-activity.mjs`), and `deepsand_core::idle::pause_due` combines
/// that with the operator's own quiet clock. The rule is deliberately asymmetric: a missing
/// report, a busy report, a stale report, or a turn that ended a moment ago all keep the
/// sandbox awake. Pausing a running turn would cost the turn; leaving an idle one alone only
/// costs CPU.
///
/// Edge-triggered from the desired state rather than run every tick. Docker costs 180-600 ms a
/// call here and the watcher ticks every 400 ms, so pausing unconditionally would be a Docker
/// invocation per tick; the `frozen` set is the memory of what Docker agreed to. The idle
/// reason is tracked separately so a keystroke can tell an idle pause from a decision freeze.
fn sync_frozen_sandbox(app: &AppHandle, project_id: &str) {
    let state = app.state::<AppState>();
    let has_pending = state
        .pending_requests()
        .iter()
        .any(|request| request.project == project_id && request.kind.holds_sandbox());
    let quiet = state.project_user_quiet_for(project_id);

    // The activity file is only read once the operator has been quiet long enough for it to
    // matter, and never while a dialog is open. A pending decision is already a reason to
    // pause, and its own path owns the transition; the popup's age is a better clock than the
    // agent's report there, because the agent is blocked on the operator rather than working.
    let (name, activity) = {
        let store = store(&state);
        let project = match store.project(project_id) {
            Ok(project) => project,
            Err(_) => return,
        };
        let activity = if !has_pending
            && !state.is_starting(project_id)
            && quiet.is_some_and(|quiet| quiet >= deepsand_core::idle::PAUSE_AFTER)
        {
            Broker::new(store.data_dir(), project_id).read_activity()
        } else {
            None
        };
        (project.container_name(), activity)
    };

    // A build or the copy of its tools into a running sandbox is work, and `docker exec` into
    // a paused container is refused. The prompt may look idle while the host is still busy.
    let host_busy = state.any_build_in_flight() || state.any_tools_arriving();
    // A popup the operator has stopped interacting with is idleness too. The sandbox is already
    // frozen for the decision, but without this the idle reason is cleared and the AFK stage
    // never sees the time spent waiting; a popup that is aborted by the environment would then
    // leave the sandbox with no idle state at all. The popup's creation time is the clock, and
    // `note_popup_activity` keeps it fresh while the operator is actually using it.
    let pending_idle = has_pending
        && quiet.is_some_and(|quiet| quiet >= deepsand_core::idle::PAUSE_AFTER)
        && state
            .pending_idle_for(project_id)
            .is_some_and(|age| age >= deepsand_core::idle::PAUSE_AFTER);
    let idle_due = !state.is_starting(project_id)
        && !host_busy
        && (pending_idle
            || quiet.is_some_and(|quiet| {
                deepsand_core::idle::pause_due(now_ms(), quiet, activity.as_ref())
            }));
    // Keep the reason current even when Docker needs no call. A decision freeze can become an
    // idle pause without a thaw in between; without this the keystroke that follows the
    // answer would have no reason to wake the sandbox.
    if idle_due {
        state.mark_idle_pause(project_id);
    } else {
        state.clear_idle_pause(project_id);
    }

    let desired = has_pending || idle_due;
    // The rule lives in the core, where it is tested: it is what keeps this from being a Docker
    // invocation on every 400 ms tick of the watcher.
    let Some(freeze) =
        deepsand_core::docker::freeze_transition(desired, state.is_frozen(project_id))
    else {
        return;
    };

    let Ok(docker) = state.docker() else {
        return;
    };

    if freeze {
        if docker.pause_container(&name) {
            state.mark_frozen(project_id);
            if idle_due && !has_pending {
                tracing::info!(
                    project = %project_id,
                    quiet_secs = quiet.map(|quiet| quiet.as_secs()).unwrap_or_default(),
                    "sandbox paused while the agent waits for input"
                );
                let _ = app.emit(
                    events::STATE_CHANGED,
                    serde_json::json!({ "reason": "sandbox-idle-paused" }),
                );
            } else {
                tracing::info!(project = %project_id, "sandbox frozen while the operator decides");
            }
        } else {
            // Not fatal, and not retried in a loop: a container that is not running cannot be
            // frozen, and the dialog is still the control either way.
            tracing::warn!(project = %project_id, "could not freeze the sandbox");
        }
        return;
    }

    // Forgetting it even when Docker refuses is deliberate: keeping the memory would mean asking
    // again on every tick, and the container is about to be stopped or recreated in the case
    // where a grant changed what it can see -- `stop_session_internal` thaws before that.
    if state.clear_frozen(project_id) && docker.unpause_container(&name) {
        if has_pending {
            tracing::info!(project = %project_id, "sandbox resumed after a decision");
        } else {
            tracing::info!(project = %project_id, "sandbox resumed by the operator");
            let _ = app.emit(
                events::STATE_CHANGED,
                serde_json::json!({ "reason": "sandbox-idle-resumed" }),
            );
        }
    }
}

/* ------------------------------------------------------------------------- */
/* Task actions and automatic dispatch                                        */
/* ------------------------------------------------------------------------- */

/// Apply task actions the bridge wrote into `<requests>/tasks/`.
///
/// The sandbox can ask to add a task, mark one done, or park one with a question. It cannot
/// delete a task or change its auto-submit setting; those stay the operator's decisions. Every
/// result is written to `<responses>/tasks/` so the bridge tool call learns what happened.
fn process_task_actions(app: &AppHandle, state: &AppState, broker: &Broker, project_id: &str) {
    let paths = broker.pending_task_actions();
    if paths.is_empty() {
        return;
    }
    let mut changed = false;
    let mut results: Vec<deepsand_core::tasks::TaskActionResult> = Vec::new();
    for path in paths {
        let fallback_id = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_string();
        match broker.read_task_action(&path) {
            Ok(action) => {
                let outcome = {
                    let mut store = store(state);
                    store.apply_task_action(project_id, &action)
                };
                let result = match outcome {
                    Ok(task) => {
                        changed = true;
                        deepsand_core::tasks::TaskActionResult::ok(
                            action.id.clone(),
                            Some(task.id),
                        )
                    }
                    Err(err) => deepsand_core::tasks::TaskActionResult::failed(
                        action.id.clone(),
                        err.to_string(),
                    ),
                };
                results.push(result);
            }
            Err(err) => {
                tracing::warn!(
                    project = %project_id,
                    file = %path.display(),
                    error = %err,
                    "refused a task action"
                );
                if deepsand_core::tasks::is_safe_action_id(&fallback_id) {
                    results.push(deepsand_core::tasks::TaskActionResult::failed(
                        fallback_id,
                        err.to_string(),
                    ));
                }
            }
        }
        broker.clear_task_action(&path);
    }
    // Rewrite the snapshot before the results wake the bridge: a tool call that sees `ok`
    // and immediately calls deepsand_tasks_list must read the updated queue, not the old one.
    if changed {
        sync_tasks_snapshot(state, project_id);
        let _ = app.emit(
            events::STATE_CHANGED,
            serde_json::json!({ "reason": "tasks" }),
        );
    }
    for result in results {
        if let Err(err) = broker.write_task_action_result(&result) {
            tracing::warn!(
                project = %project_id,
                action = %result.id,
                error = %err,
                "could not write a task action result"
            );
        }
    }
}

struct TaskDispatchGuard {
    app: AppHandle,
    project_id: String,
}

impl Drop for TaskDispatchGuard {
    fn drop(&mut self) {
        let state = self.app.state::<AppState>();
        state.end_task_dispatch(&self.project_id);
    }
}

/// Copy every outside attachment on a task that is being sent into the running sandbox and
/// record the resulting sandbox path on the task.
///
/// Workspace/grant attachments already carry their sandbox path from when the task was saved.
/// This is the only point where an outside file or folder is copied: the operator attached it
/// to the task, so it enters through the same attachment rules as a terminal drop, and the
/// agent only ever receives the sandbox path. Only tasks being dispatched now are prepared:
/// queued auto-send tasks and tasks explicitly forced with Send now while still pending, plus
/// a task already claimed (`submitted`) whose files must exist before the agent reads it. An
/// auto-send-off note waits until the operator actually sends it. Any failure aborts the
/// dispatch rather than sending the agent a task whose files are missing.
fn prepare_task_attachments(state: &AppState, project_id: &str) -> CmdResult<()> {
    use deepsand_core::tasks::TaskStatus;
    let tasks = store(state).tasks(project_id).map_err(fail)?;
    let forced = state.forced_tasks(project_id);
    let mut changed = false;
    for task in tasks {
        let being_sent = match task.status {
            TaskStatus::Pending => task.auto_submit || forced.contains(&task.id),
            TaskStatus::Submitted => true,
            TaskStatus::Waiting | TaskStatus::Done => false,
        };
        if !being_sent {
            continue;
        }
        for attachment in task
            .attachments
            .iter()
            .filter(|attachment| attachment.sandbox_path.is_none())
        {
            let host = attachment.path.trim();
            if host.is_empty() {
                continue;
            }
            let sandbox_path = if attachment.is_dir {
                let view = copy_folder_impl(state, project_id, host)?;
                view.paths.into_iter().next().ok_or_else(|| {
                    if view.problems.is_empty() {
                        format!("the folder '{host}' could not be attached")
                    } else {
                        format!(
                            "the folder '{host}' could not be attached: {}",
                            view.problems.join("; ")
                        )
                    }
                })?
            } else {
                let view = attach_paths_confirmed_impl(
                    state,
                    project_id,
                    vec![host.to_string()],
                    true,
                    true,
                )?;
                view.paths.into_iter().next().ok_or_else(|| {
                    if view.problems.is_empty() {
                        format!("the attachment '{host}' could not be attached")
                    } else {
                        format!(
                            "the attachment '{host}' could not be attached: {}",
                            view.problems.join("; ")
                        )
                    }
                })?
            };
            {
                let mut guard = store(state);
                guard
                    .set_task_attachment_sandbox_path(
                        project_id,
                        &task.id,
                        &attachment.path,
                        &sandbox_path,
                    )
                    .map_err(fail)?;
            }
            changed = true;
        }
    }
    if changed {
        sync_tasks_snapshot(state, project_id);
    }
    Ok(())
}

/// The compact task-queue lead prompt for the project, plus the forced task id it names as
/// the starting point (when the operator clicked "Send now").
///
/// The prompt itself carries only counts and instructions; task text stays in the task store
/// and is fetched by the agent with `deepsand_tasks_list` / `deepsand_task_claim`. That keeps
/// repeated dispatches from copying the backlog into the main conversation.
fn task_queue_prompt(
    state: &AppState,
    project_id: &str,
) -> Option<(String, Option<String>)> {
    let forced = state.forced_tasks(project_id);
    let store = store(state);
    let project = store.project(project_id).ok()?;
    let prompt = deepsand_core::tasks::lead_prompt(project, &forced)?;
    let forced_id = deepsand_core::tasks::forced_dispatchable(project, &forced).map(|t| t.id.clone());
    Some((prompt, forced_id))
}

/// Spawn the one-per-project dispatcher when a task is eligible and the whole agent tree is
/// idle at its prompt.
///
/// Called from the broker watcher every 400 ms. `ready_for_task_dispatch` requires
/// `promptReady`, no running turn, and no active subagents/waiting_for_agent state: a queue
/// lead prompt must not land while children are still working or their results are pending.
/// Tasks marked `Waiting` are skipped by the eligibility check, so the prompt can still cover
/// the other queued tasks while the operator thinks.
fn maybe_spawn_task_dispatch(
    app: &AppHandle,
    state: &AppState,
    broker: &Broker,
    project_id: &str,
) {
    if state.is_shutting_down() || !state.is_running(project_id) {
        return;
    }
    if replay_popup_holds(state, project_id) {
        return;
    }
    if !broker.deferred_ids().is_empty()
        || !broker.open_request_ids().is_empty()
        || broker.has_replays()
    {
        return;
    }
    let Some((_, forced_id)) = task_queue_prompt(state, project_id) else {
        return;
    };
    if broker.manual_stop_set() && forced_id.is_none() {
        return;
    }
    let Some(activity) = broker.read_activity() else {
        return;
    };
    if !activity.ready_for_task_dispatch(now_ms(), 30_000) {
        return;
    }
    if !state.begin_task_dispatch(project_id) {
        return;
    }
    let guard_app = app.clone();
    let app_thread = app.clone();
    let project_thread = project_id.to_string();
    let spawned = std::thread::Builder::new()
        .name(format!("deepsand-task-{project_id}"))
        .spawn(move || {
            let _guard = TaskDispatchGuard {
                app: guard_app,
                project_id: project_thread.clone(),
            };
            let state = app_thread.state::<AppState>();
            // Let a one-tick transition settle before typing into the prompt. The watcher only
            // spawns us after the CLI reported ready, so this is confirmation, not the wait.
            std::thread::sleep(Duration::from_millis(300));
            if state.is_shutting_down() || !state.is_running(&project_thread) {
                return;
            }
            let broker = state.broker(&project_thread);
            let _flush = state
                .replay_flush
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            if state.is_shutting_down()
                || !state.is_running(&project_thread)
                || replay_popup_holds(&state, &project_thread)
                || !broker.deferred_ids().is_empty()
                || !broker.open_request_ids().is_empty()
                || broker.has_replays()
            {
                return;
            }
            let Some((prompt, forced_id)) = task_queue_prompt(&state, &project_thread) else {
                return;
            };
            if broker.manual_stop_set() && forced_id.is_none() {
                return;
            }
            let Some(activity) = broker.read_activity() else {
                return;
            };
            if !activity.ready_for_task_dispatch(now_ms(), 30_000) {
                return;
            }
            if let Err(err) = prepare_task_attachments(&state, &project_thread) {
                tracing::warn!(
                    project = %project_thread,
                    error = %err,
                    "task attachments could not be prepared; holding the queue"
                );
                return;
            }
            state.begin_replay_input(&project_thread);
            match deliver_replay_prompt(&state, &broker, &project_thread, &prompt) {
                Ok(()) => {
                    // No task status changes here: the agent claims each task it takes on with
                    // deepsand_task_claim, and the task list stays pending until then. Clearing
                    // the forced id only acknowledges that the "Send now" prompt was delivered;
                    // the prompt itself names it as the starting task.
                    if let Some(id) = forced_id {
                        state.clear_forced_task(&project_thread, &id);
                    }
                    broker.clear_manual_stop();
                    tracing::info!(
                        project = %project_thread,
                        context_tokens = ?activity.context_tokens,
                        subagents_active = ?activity.subagents_active,
                        "task queue lead prompt submitted to the agent"
                    );
                    // Release input typed while the prompt was in flight, after its Enter, so it
                    // cannot join the prompt and is not lost.
                    loop {
                        let held = state.take_replay_input(&project_thread);
                        if held.is_empty() {
                            break;
                        }
                        if let Err(err) = write_replay_held(&state, &project_thread, held) {
                            tracing::warn!(
                                project = %project_thread,
                                error = %err,
                                "held operator input could not be delivered after a task prompt"
                            );
                            break;
                        }
                    }
                }
                Err(err) => {
                    tracing::warn!(
                        project = %project_thread,
                        error = %err,
                        "a task queue prompt could not be delivered"
                    );
                }
            }
            let tail = state.finish_replay_input(&project_thread);
            let _ = write_replay_held(&state, &project_thread, tail);
        });
    if let Err(err) = spawned {
        state.end_task_dispatch(project_id);
        tracing::warn!(
            project = %project_id,
            error = %err,
            "could not start the task dispatcher thread"
        );
    }
}

/// Background thread that surfaces requests from a running sandbox.
fn start_broker(app: &AppHandle, state: &AppState, project_id: &str) {
    let stop = Arc::new(AtomicBool::new(false));
    let control = BrokerControl { stop: Arc::clone(&stop), seen: Arc::new(Mutex::new(Default::default())) };
    if state.brokers.lock().unwrap().insert(project_id.to_string(), control).is_some() {
        // An older thread is still winding down; the stop flag above is what
        // matters, and the new thread re-reads the spool from scratch.
    }

    let app = app.clone();
    let project_id = project_id.to_string();
    let data_dir = state.store.lock().unwrap().data_dir().to_path_buf();

    std::thread::Builder::new()
        .name(format!("deepsand-broker-{project_id}"))
        .spawn(move || {
            let broker = Broker::new(&data_dir, &project_id);
            if broker.ensure().is_err() {
                return;
            }
            let mut announced: HashMap<String, ()> = HashMap::new();
            let mut last_agents_digest: Option<u64> = None;
            let mut last_suggestions_digest: Option<u64> = None;
            while !stop.load(Ordering::Relaxed) {
                let (requests, rejected) = broker.scan_detailed();

                {
                    let state = app.state::<AppState>();
                    // Task actions live in a subdirectory of the writable request mount, so they
                    // are processed here beside the request scan and never surface as dialogs.
                    process_task_actions(&app, &state, &broker, &project_id);
                    let open: Vec<String> = requests.iter().map(|r| r.id.clone()).collect();
                    state.reconcile_pending(&project_id, &open);

                    for bad in rejected {
                        let _ = app.emit(
                            events::BROKER_REJECTED,
                            serde_json::json!({
                                "projectId": project_id,
                                "file": bad.file,
                                "reason": bad.reason,
                            }),
                        );
                    }

                    for request in requests {
                        if announced.contains_key(&request.id) {
                            continue;
                        }
                        announced.insert(request.id.clone(), ());

                        // Asking for something the sandbox already has -- or asking at all,
                        // when the operator has turned requests off -- is answered here
                        // rather than shown: a prompt with nothing to decide trains the
                        // operator to approve without reading. The bar is "certain", so
                        // anything ambiguous still reaches them.
                        if let Some((message, reason)) = auto_refusal(&app, &project_id, &request)
                        {
                            let _ = broker.answer(&PermissionResponse::deny(&request.id, &message));
                            broker.clear_request(&request.id);
                            let _ = broker.clear_deferred(&request.id);
                            if let Ok(store) = app.state::<AppState>().store.lock() {
                                store.append_audit(
                                    &project_id,
                                    &format!(
                                        "DENY  {} ({reason}: {})",
                                        request.kind.as_str(),
                                        request.id
                                    ),
                                );
                            }
                            let _ = app.emit(
                                events::BROKER_RESOLVED,
                                serde_json::json!({
                                    "requestId": request.id,
                                    "decision": "deny",
                                    "auto": true,
                                    "reason": message,
                                }),
                            );
                            continue;
                        }

                        if request.kind.is_presentation() {
                            let request_id = request.id.clone();
                            let kind = request.kind.as_str().to_string();
                            match presentation_view(&state, &request) {
                                Ok(view) => {
                                    state.register_request(request);
                                    let _ = app.emit(events::PRESENTATION_REQUEST, &view);
                                }
                                Err(message) => {
                                    let _ = broker.answer(&PermissionResponse::deny(
                                        &request_id,
                                        &message,
                                    ));
                                    broker.clear_request(&request_id);
                                    let _ = broker.clear_deferred(&request_id);
                                    if let Ok(store) = state.store.lock() {
                                        store.append_audit(
                                            &project_id,
                                            &format!("DENY  {kind} (bad presentation: {message})"),
                                        );
                                    }
                                    let _ = app.emit(
                                        events::PRESENTATION_RESOLVED,
                                        serde_json::json!({
                                            "requestId": request_id,
                                            "projectId": project_id,
                                            "status": "refused",
                                        }),
                                    );
                                }
                            }
                            continue;
                        }

                        let view = request_view(&app.state::<AppState>(), &request);
                        app.state::<AppState>().register_request(request);
                        let _ = app.emit(events::BROKER_REQUEST, &view);
                    }

                    // Last thing in the tick, so it sees exactly what the operator can: a request
                    // that was refused on the way in is not a decision anybody is making, and it
                    // must not freeze anything.
                    sync_frozen_sandbox(&app, &project_id);
                    // After the freeze decision: a task is only typed when the prompt is
                    // actually ready, and the dispatcher re-checks that itself before writing.
                    maybe_spawn_task_dispatch(&app, &state, &broker, &project_id);
                }

                // The Agents tab re-reads the tree and its open feeds when the snapshot's bytes
                // change. Re-read after the state block so no store or pending lock is held.
                let changed = match broker.read_agents_snapshot() {
                    Some((digest, _)) => last_agents_digest.replace(digest) != Some(digest),
                    None => last_agents_digest.take().is_some(),
                };
                if changed {
                    let _ = app.emit(
                        events::AGENTS_CHANGED,
                        serde_json::json!({ "projectId": project_id }),
                    );
                }

                // Pending agent task suggestions arrive as files in the spool. Announce only
                // when their bounded digest changes; the window re-reads the parsed view.
                let suggestions_digest = broker.task_suggestions_digest();
                if suggestions_digest != last_suggestions_digest {
                    last_suggestions_digest = suggestions_digest;
                    let _ = app.emit(
                        events::TASK_SUGGESTIONS_CHANGED,
                        serde_json::json!({ "projectId": project_id }),
                    );
                }

                // The proxy's refusals are surfaced so the operator can allow a
                // host without having to read logs.
                let blocked = {
                    let state = app.state::<AppState>();
                    let proxies = state.proxies.lock().unwrap();
                    proxies.get(&project_id).map(|p| p.blocked())
                };
                if let Some(blocked) = blocked {
                    for entry in blocked {
                        let _ = app.emit(
                            events::EGRESS_BLOCKED,
                            serde_json::json!({
                                "host": entry.host,
                                "port": entry.port,
                                "atMs": entry.at_ms,
                                "reason": entry.reason,
                            }),
                        );
                    }
                    if let Some(proxy) = app.state::<AppState>().proxies.lock().unwrap().get(&project_id) {
                        proxy.clear_blocked();
                    }
                }

                std::thread::sleep(Duration::from_millis(400));
            }
        })
        .ok();
}

/* ------------------------------------------------------------------------- */
/* Settings and maintenance                                                  */
/* ------------------------------------------------------------------------- */

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> CmdResult<AppSettings> {
    get_settings_impl(&state)
}

pub fn get_settings_impl(state: &AppState) -> CmdResult<AppSettings> {

    Ok(store(&state).settings().clone())
}

#[tauri::command]
pub fn set_settings(state: State<'_, AppState>, settings: AppSettings) -> CmdResult<AppSettings> {
    set_settings_impl(&state, settings)
}

pub fn set_settings_impl(state: &AppState, settings: AppSettings) -> CmdResult<AppSettings> {

    let mut store = store(&state);
    *store.settings_mut() = settings;
    // Global tool defaults can change what a project on Default resolves to. Update the
    // compatibility snapshots older builds read, while leaving a project that predates the
    // tri-state model alone.
    let app = store.settings().clone();
    let ids: Vec<String> = store.projects().iter().map(|project| project.id.clone()).collect();
    for id in &ids {
        if let Ok(project) = store.project_mut(id) {
            if project.tool_modes_initialized {
                project.present_html = project.present_html_enabled(&app);
                project.show_image = project.show_image_enabled(&app);
                project.tools = Some(project.effective_tools(&app));
            }
        }
    }
    store.save().map_err(fail)?;
    let saved = store.settings().clone();
    drop(store);
    // A changed global task-completion policy changes what tasks without an override resolve
    // to, so running sessions need the snapshot rewritten as well.
    for id in &ids {
        sync_tasks_snapshot(state, id);
    }
    Ok(saved)
}

/// Whether the app-wide model API key is present, and its last four characters.
///
/// Only the mask crosses the IPC boundary: the window never receives the key,
/// which is the same rule the per-project secrets panel follows.
#[tauri::command]
pub fn default_api_key_status(state: State<'_, AppState>) -> CmdResult<Option<String>> {
    default_api_key_status_impl(&state)
}

pub fn default_api_key_status_impl(state: &AppState) -> CmdResult<Option<String>> {
    let data_dir = store(state).data_dir().to_path_buf();
    deepsand_core::secrets::load_app_api_key(&data_dir)
        .map(|key| key.map(|value| deepsand_core::secrets::mask_app_api_key(&value)))
        .map_err(fail)
}

/// Store the app-wide model API key in the operating system's keystore.
#[tauri::command]
pub fn set_default_api_key(state: State<'_, AppState>, key: String) -> CmdResult<Option<String>> {
    let data_dir = store(&state).data_dir().to_path_buf();
    let key = key.trim();
    deepsand_core::secrets::store_app_api_key(&data_dir, key).map_err(fail)?;
    Ok(Some(deepsand_core::secrets::mask_app_api_key(key)))
}

/// Remove the app-wide model API key from the operating system's keystore.
#[tauri::command]
pub fn clear_default_api_key(state: State<'_, AppState>) -> CmdResult<()> {
    let data_dir = store(&state).data_dir().to_path_buf();
    deepsand_core::secrets::clear_app_api_key(&data_dir).map_err(fail)
}

/* ------------------------------------------------------------------------- */
/* Custom sound effects                                                      */
/* ------------------------------------------------------------------------- */

/// The largest uploaded sound Deepsand will copy and hand to the webview.
const MAX_CUSTOM_SOUND_BYTES: u64 = 8 * 1024 * 1024;

/// One uploaded sound's bytes as base64. Never a host path: the window only learns the
/// contents of the file Deepsand itself copied into its data directory.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CustomSoundAudio {
    pub mime: String,
    pub data: String,
}

fn custom_sound_mime(extension: &str) -> Option<&'static str> {
    match extension.to_ascii_lowercase().as_str() {
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" => Some("audio/ogg"),
        "m4a" => Some("audio/mp4"),
        "aac" => Some("audio/aac"),
        "flac" => Some("audio/flac"),
        "webm" => Some("audio/webm"),
        _ => None,
    }
}

/// A stored name is a single plain audio file name inside the sounds directory.
fn valid_custom_sound_file(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 160
        && !name.contains("..")
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.'))
        && name
            .rsplit_once('.')
            .and_then(|(_, extension)| custom_sound_mime(extension))
            .is_some()
}

fn custom_sounds_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("sounds")
}

/// Copy an operator-chosen audio file into Deepsand's data directory and describe it.
///
/// The bytes go to a sibling `.tmp` file and are synced before the rename, so a crash cannot
/// leave a half-written sound that an event later tries to decode.
pub fn import_custom_sound_impl(data_dir: &Path, source: &Path) -> CmdResult<CustomSound> {
    let metadata = std::fs::metadata(source)
        .map_err(|error| format!("could not read the selected file: {error}"))?;
    if !metadata.is_file() {
        return Err("the selected path is not a file".into());
    }
    if metadata.len() == 0 {
        return Err("the selected file is empty".into());
    }
    if metadata.len() > MAX_CUSTOM_SOUND_BYTES {
        return Err(format!(
            "the selected file is larger than {} MB",
            MAX_CUSTOM_SOUND_BYTES / (1024 * 1024)
        ));
    }
    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mime = custom_sound_mime(&extension).ok_or_else(|| {
        "choose an MP3, WAV, OGG, M4A, AAC, FLAC or WebM audio file".to_string()
    })?;
    let bytes = std::fs::read(source)
        .map_err(|error| format!("could not read the selected file: {error}"))?;
    if bytes.len() as u64 > MAX_CUSTOM_SOUND_BYTES {
        return Err(format!(
            "the selected file is larger than {} MB",
            MAX_CUSTOM_SOUND_BYTES / (1024 * 1024)
        ));
    }

    let dir = custom_sounds_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(fail)?;
    let id = format!("sound-{}", uuid::Uuid::new_v4().simple());
    let file = format!("{id}.{extension}");
    let target = dir.join(&file);
    let temp = dir.join(format!("{file}.tmp"));
    let write_result = (|| -> std::io::Result<()> {
        use std::io::Write as _;
        let mut handle = std::fs::File::create(&temp)?;
        handle.write_all(&bytes)?;
        handle.sync_all()?;
        drop(handle);
        std::fs::rename(&temp, &target)
    })();
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("could not save the sound: {error}"));
    }

    let name = source
        .file_stem()
        .and_then(|value| value.to_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Custom sound")
        .chars()
        .take(80)
        .collect::<String>();
    Ok(CustomSound {
        id,
        name,
        file,
        mime: mime.to_string(),
        bytes: bytes.len() as u64,
    })
}

/// Read one stored custom sound as base64 for the webview's decoder.
pub fn read_custom_sound_impl(data_dir: &Path, file: &str) -> CmdResult<CustomSoundAudio> {
    if !valid_custom_sound_file(file) {
        return Err("that is not a sound file in Deepsand's data directory".into());
    }
    let path = custom_sounds_dir(data_dir).join(file);
    let metadata = std::fs::metadata(&path)
        .map_err(|error| format!("could not read the sound file: {error}"))?;
    if !metadata.is_file() || metadata.len() > MAX_CUSTOM_SOUND_BYTES {
        return Err("the sound file is missing or too large".into());
    }
    let bytes = std::fs::read(&path)
        .map_err(|error| format!("could not read the sound file: {error}"))?;
    let extension = file.rsplit_once('.').map(|(_, value)| value).unwrap_or("");
    let mime = custom_sound_mime(extension).ok_or_else(|| "unsupported sound format".to_string())?;
    Ok(CustomSoundAudio {
        mime: mime.to_string(),
        data: base64::engine::general_purpose::STANDARD.encode(&bytes),
    })
}

/// Remove one stored custom sound. A file that is already gone is not an error.
pub fn delete_custom_sound_impl(data_dir: &Path, file: &str) -> CmdResult<()> {
    if !valid_custom_sound_file(file) {
        return Err("that is not a sound file in Deepsand's data directory".into());
    }
    let path = custom_sounds_dir(data_dir).join(file);
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("could not remove the sound file: {error}")),
    }
}

#[tauri::command]
pub async fn import_custom_sound(
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<CustomSound> {
    let data_dir = store(&state).data_dir().to_path_buf();
    tokio::task::spawn_blocking(move || import_custom_sound_impl(&data_dir, Path::new(&path)))
        .await
        .map_err(|error| format!("the sound import did not finish: {error}"))?
}

#[tauri::command]
pub async fn read_custom_sound(
    state: State<'_, AppState>,
    file: String,
) -> CmdResult<CustomSoundAudio> {
    let data_dir = store(&state).data_dir().to_path_buf();
    tokio::task::spawn_blocking(move || read_custom_sound_impl(&data_dir, &file))
        .await
        .map_err(|error| format!("the sound could not be read: {error}"))?
}

#[tauri::command]
pub fn delete_custom_sound(state: State<'_, AppState>, file: String) -> CmdResult<()> {
    let data_dir = store(&state).data_dir().to_path_buf();
    delete_custom_sound_impl(&data_dir, &file)
}

#[cfg(test)]
mod custom_sound_tests {
    use super::*;

    fn scratch(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("deepsand-{prefix}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The imported file lives inside Deepsand's own data directory, is read back as the
    /// audio bytes it was, and a stored file name can never escape that directory.
    #[test]
    fn an_uploaded_sound_stays_inside_the_data_directory() {
        let data_dir = scratch("sound-data");
        let source_dir = scratch("sound-source");
        let source = source_dir.join("Fanfare.wav");
        std::fs::write(&source, b"RIFF....WAVEfmt ").unwrap();

        let imported = import_custom_sound_impl(&data_dir, &source).expect("import");
        assert_eq!(imported.name, "Fanfare");
        assert_eq!(imported.mime, "audio/wav");
        assert!(imported.id.starts_with("sound-"));
        assert!(imported.file.ends_with(".wav"));
        assert!(data_dir.join("sounds").join(&imported.file).is_file());

        let audio = read_custom_sound_impl(&data_dir, &imported.file).expect("read");
        assert_eq!(audio.mime, "audio/wav");
        assert!(!audio.data.is_empty());

        assert!(
            read_custom_sound_impl(&data_dir, "../state.json").is_err(),
            "a stored name must not walk out of the sounds directory"
        );
        assert!(read_custom_sound_impl(&data_dir, "..\\state.json").is_err());
        assert!(delete_custom_sound_impl(&data_dir, "../state.json").is_err());

        delete_custom_sound_impl(&data_dir, &imported.file).expect("delete");
        assert!(!data_dir.join("sounds").join(&imported.file).is_file());
        // Deleting an already missing sound is idempotent.
        delete_custom_sound_impl(&data_dir, &imported.file).expect("delete again");

        let _ = std::fs::remove_dir_all(&data_dir);
        let _ = std::fs::remove_dir_all(&source_dir);
    }

    #[test]
    fn a_sound_with_the_wrong_extension_or_too_large_is_refused() {
        let data_dir = scratch("sound-limit-data");
        let source_dir = scratch("sound-limit-source");
        let text = source_dir.join("notes.txt");
        std::fs::write(&text, b"not audio").unwrap();
        assert!(import_custom_sound_impl(&data_dir, &text).is_err());

        let empty = source_dir.join("empty.mp3");
        std::fs::write(&empty, b"").unwrap();
        assert!(import_custom_sound_impl(&data_dir, &empty).is_err());

        let huge = source_dir.join("huge.mp3");
        let handle = std::fs::File::create(&huge).unwrap();
        handle.set_len(MAX_CUSTOM_SOUND_BYTES + 1).unwrap();
        drop(handle);
        assert!(import_custom_sound_impl(&data_dir, &huge).is_err());

        let _ = std::fs::remove_dir_all(&data_dir);
        let _ = std::fs::remove_dir_all(&source_dir);
    }
}

#[tauri::command]
pub async fn set_egress_allowlist(state: State<'_, AppState>, hosts: Vec<String>) -> CmdResult<Vec<String>> {
    set_egress_allowlist_impl(&state, hosts).await
}

pub async fn set_egress_allowlist_impl(state: &AppState, hosts: Vec<String>) -> CmdResult<Vec<String>> {

    let cleaned = accept_allowlist(&hosts)?;

    {
        let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
        guard.settings_mut().egress_allowlist = cleaned.clone();
        guard.save().map_err(fail)?;
    }

    refresh_proxies(&state).await;
    Ok(cleaned)
}

/// Re-push each running proxy's **effective** allowlist, so an operator can unblock
/// a host without restarting the sandbox.
///
/// This deliberately does not send the global list on its own. Doing that discards
/// every project's own entries from its live proxy, and a later restart brings them
/// back from the project record -- so the same host would work, then stop working,
/// then work again. Each proxy is given the union instead, which is also what it
/// was started with and what the next start will use.
async fn refresh_proxies(state: &impl AsAppState) {
    let running: Vec<(String, Arc<EgressProxy>)> = {
        let guard = state.app_state().proxies.lock().unwrap();
        guard
            .iter()
            .map(|(id, proxy)| (id.clone(), Arc::clone(proxy)))
            .collect()
    };
    if running.is_empty() {
        return;
    }

    let per_project: HashMap<String, Vec<String>> = {
        let store = store(state);
        let global = store.settings().egress_allowlist.clone();
        running
            .iter()
            .map(|(id, _)| {
                // Effective, not the raw list: a host the operator refused is a deny rule,
                // and a proxy refreshed without it would keep serving the destination that
                // was just blocked.
                let project_entries = store
                    .project(id)
                    .map(|project| {
                        if project.network.honours_allowlist() {
                            project.effective_allowlist()
                        } else {
                            Vec::new()
                        }
                    })
                    .unwrap_or_default();
                let (merged, problems) = allowlist::effective(&global, &project_entries);
                for problem in &problems {
                    tracing::warn!("allowlist entry ignored for project {id}: {problem}");
                }
                (id.clone(), merged.to_entries())
            })
            .collect()
    };

    for (id, proxy) in running {
        if let Some(entries) = per_project.get(&id) {
            proxy.set_allowlist(entries.clone()).await;
        }
    }
}

/// A project whose restricted allowlist is the merged global + project list.
///
/// The merge happens here, once, so the plan, the sandbox snapshot the agent reads,
/// and the proxy env all agree on the same list. A project that is not in
/// restricted mode is returned untouched, since nothing consults its allowlist.
fn with_effective_allowlist(project: &Project, app: &AppSettings) -> Project {
    let mut effective = project.clone();
    if project.network.honours_allowlist() {
        // The project's own entries plus the deny rules its blocks produce. Passing only
        // `network.allow()` here would drop the blocks on the floor at exactly the point
        // the plan, the snapshot and the proxy are supposed to agree.
        let (merged, problems) =
            allowlist::effective(&app.egress_allowlist, &project.effective_allowlist());
        for problem in &problems {
            tracing::warn!("allowlist entry ignored for project {}: {problem}", project.id);
        }
        effective.network = NetworkPolicy::Allowlisted {
            allow: merged.to_entries(),
        };
    }
    effective
}

/// Build the view a UI renders for one project's allowlist.
fn allowlist_view(project: &Project, global: &[String]) -> AllowlistView {
    let (project_entries, mode) = match &project.network {
        NetworkPolicy::Allowlisted { allow } => (allow.clone(), "allowlisted".to_string()),
        other => (Vec::new(), other.mode_str().to_string()),
    };
    let allowlisted = matches!(project.network, NetworkPolicy::Allowlisted { .. });

    let (merged, mut problems) = allowlist::effective(global, &project_entries);
    let effective = merged.to_entries();
    // Malformed entries were dropped by the lenient parse, so validation runs over
    // what survived -- which is what catches a blanket `*`.
    let validation = allowlist::validate(&effective);
    problems.extend(validation.problems);

    AllowlistView {
        project_id: project.id.clone(),
        mode,
        allowlisted,
        project: project_entries,
        global: global.to_vec(),
        effective,
        problems,
        risky: validation.risky,
    }
}

fn view_for(state: &impl AsAppState, project_id: &str) -> CmdResult<AllowlistView> {
    let store = store(state);
    let global = store.settings().egress_allowlist.clone();
    let project = store.project(project_id).map_err(fail)?;
    Ok(allowlist_view(project, &global))
}

/// The name a sandbox uses to reach the egress proxy running on the host.
///
/// Docker Desktop injects this automatically; the plan also maps it with
/// `--add-host`, so a native Linux daemon resolves it too.
const PROXY_HOSTNAME: &str = "host.docker.internal";

/* ------------------------------------------------------------------------- */
/* Remote access                                                             */
/* ------------------------------------------------------------------------- */

/// The whole remote access section, including which servers are actually up.
pub fn get_remote_access_impl(state: &AppState) -> CmdResult<RemoteAccessView> {
    Ok(remote_access_view(state))
}

fn remote_access_view(state: &AppState) -> RemoteAccessView {
    let settings = store(state).settings().remote.clone();
    let running = state.remote_servers.lock().unwrap_or_else(|p| p.into_inner());

    let servers = settings
        .servers
        .iter()
        .map(|server| {
            let live = running.get(&server.id);
            RemoteServerView {
                id: server.id.clone(),
                label: server.label.clone(),
                scope_kind: match &server.scope {
                    deepsand_core::remote::RemoteScope::App => "app".to_string(),
                    deepsand_core::remote::RemoteScope::Project(_) => "project".to_string(),
                },
                project_id: match &server.scope {
                    deepsand_core::remote::RemoteScope::App => None,
                    deepsand_core::remote::RemoteScope::Project(id) => Some(id.clone()),
                },
                bind: server.bind.clone(),
                port: server.port,
                tls: match server.tls {
                    deepsand_core::remote::RemoteTls::Off => "off".to_string(),
                    deepsand_core::remote::RemoteTls::SelfSigned => "selfSigned".to_string(),
                },
                capabilities: server.capabilities,
                token: server.token.clone(),
                redacted_token: server.redacted_token(),
                display_url: server.display_url(),
                loopback_only: server.is_loopback(),
                running: live.is_some(),
                bound_addr: live.map(|l| l.addr.to_string()),
            }
        })
        .collect();

    RemoteAccessView {
        enabled: settings.enabled,
        persist_across_restarts: settings.persist_across_restarts,
        lockout_after_failures: settings.lockout_after_failures,
        servers,
        ui_dir: crate::remote_server::ui_dir().map(|dir| dir.display().to_string()),
    }
}

/// Save the remote configuration and bring the running servers in line with it.
///
/// Reconciliation is by comparison, not by restarting everything: a server whose
/// configuration is unchanged keeps running, because restarting it would drop every
/// connected client. A server whose configuration changed can only take effect on a
/// new listener, so it is stopped and started again.
pub async fn set_remote_access_impl(
    app: &AppHandle,
    state: &AppState,
    settings: deepsand_core::remote::RemoteAccessSettings,
) -> CmdResult<RemoteAccessView> {
    if settings.enabled {
        // A port already in use should be reported now, not silently at the next
        // launch when nobody is looking.
        let mut seen: Vec<(String, u16)> = Vec::new();
        for server in &settings.servers {
            if server.tls != deepsand_core::remote::RemoteTls::Off {
                // Refuse rather than quietly serving plain HTTP when TLS was asked
                // for, which would be a silent downgrade of the only thing standing
                // between the network and the token.
                return Err(format!(
                    "'{}': self-signed TLS is not implemented yet. Run this server on loopback and \
                     let a reverse proxy terminate TLS.",
                    server.label
                ));
            }
            let key = (server.bind.clone(), server.port);
            if seen.contains(&key) {
                return Err(format!(
                    "'{}' would listen on {}:{} which another server already uses.",
                    server.label, server.bind, server.port
                ));
            }
            seen.push(key);
        }
    }

    {
        let mut guard = state.store.lock().unwrap_or_else(|p| p.into_inner());
        guard.settings_mut().remote = settings.clone();
        guard.save().map_err(fail)?;
    }

    reconcile_remote_servers(app, state).await;
    Ok(remote_access_view(state))
}

/// Start, stop and restart servers so the running set matches the saved settings.
pub async fn reconcile_remote_servers(app: &AppHandle, state: &AppState) {
    let settings = store(state).settings().remote.clone();

    // What should be listening.
    let wanted: Vec<deepsand_core::remote::RemoteServerConfig> = if settings.enabled {
        settings.servers.clone()
    } else {
        Vec::new()
    };

    // Stop anything that is gone or has changed.
    let to_stop: Vec<String> = {
        let running = state.remote_servers.lock().unwrap_or_else(|p| p.into_inner());
        running
            .iter()
            .filter(|(id, live)| {
                wanted
                    .iter()
                    .find(|candidate| &&candidate.id == id)
                    .map(|candidate| &live.config != candidate)
                    .unwrap_or(true)
            })
            .map(|(id, _)| id.clone())
            .collect()
    };
    for id in to_stop {
        let removed = {
            let mut running = state.remote_servers.lock().unwrap_or_else(|p| p.into_inner());
            running.remove(&id)
        };
        if let Some(live) = removed {
            live.stop();
            tracing::info!("remote server '{id}' stopped");
        }
    }

    // Start anything wanted that is not already up.
    for config in wanted {
        let already = {
            let running = state.remote_servers.lock().unwrap_or_else(|p| p.into_inner());
            running.contains_key(&config.id)
        };
        if already {
            continue;
        }
        match crate::remote_server::start(app, config.clone(), settings.lockout_after_failures).await {
            Ok(live) => {
                let mut running = state.remote_servers.lock().unwrap_or_else(|p| p.into_inner());
                running.insert(config.id.clone(), live);
            }
            Err(err) => {
                // Recorded rather than returned, so one bad server does not stop the
                // others from coming up; the UI shows which are running.
                tracing::warn!("remote server '{}' could not start: {err}", config.id);
            }
        }
    }
}

/// Stop every remote server, for app shutdown.
pub fn stop_all_remote_servers(state: &AppState) {
    let mut running = state.remote_servers.lock().unwrap_or_else(|p| p.into_inner());
    for (_, live) in running.drain() {
        live.stop();
    }
}

#[tauri::command]
pub fn get_remote_access(state: State<'_, AppState>) -> CmdResult<RemoteAccessView> {
    get_remote_access_impl(&state)
}

#[tauri::command]
pub async fn set_remote_access(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: deepsand_core::remote::RemoteAccessSettings,
) -> CmdResult<RemoteAccessView> {
    set_remote_access_impl(&app, &state, settings).await
}

/// The shipped allowlist presets, so a UI can offer them without duplicating the
/// entries in TypeScript and letting the two drift apart.
#[tauri::command]
pub fn network_presets() -> Vec<serde_json::Value> {
    allowlist::presets()
        .into_iter()
        .map(|(name, entries)| {
            serde_json::json!({
                "name": name,
                "entries": entries,
            })
        })
        .collect()
}

/// The per-project allowlist, with the inherited global entries alongside it.
#[tauri::command]
pub fn project_allowlist(state: State<'_, AppState>, project_id: String) -> CmdResult<AllowlistView> {
    project_allowlist_impl(&state, project_id)
}

pub fn project_allowlist_impl(state: &AppState, project_id: String) -> CmdResult<AllowlistView> {

    view_for(&state, &project_id)
}

/// Replace a project's own allowlist entries.
///
/// The global list is not touched: this is the project-scoped half of the pair, and
/// the whole point of having both is that a permission granted for one project does
/// not silently widen every other one.
#[tauri::command]
pub async fn set_project_allowlist(state: State<'_, AppState>, project_id: String, entries: Vec<String>) -> CmdResult<AllowlistView> {
    set_project_allowlist_impl(&state, project_id, entries).await
}

pub async fn set_project_allowlist_impl(state: &AppState, project_id: String, entries: Vec<String>) -> CmdResult<AllowlistView> {

    let cleaned = accept_allowlist(&entries)?;

    {
        let mut store = store(&state);
        let project = store.project_mut(&project_id).map_err(fail)?;
        match project.network {
            NetworkPolicy::Allowlisted { ref mut allow } => *allow = cleaned,
            // Saving into a mode that never consults an allowlist would store
            // entries that do nothing. The UI shows `allowlisted: false` and offers
            // the switch, so refuse here rather than accept a silent no-op.
            _ => {
                return Err(
                    "This project is not using the allowlisted network mode, so an allowlist would                      have no effect. Switch the project to 'restricted' first."
                        .to_string(),
                )
            }
        }
        store.save().map_err(fail)?;
    }

    refresh_proxies(&state).await;
    view_for(&state, &project_id)
}

/// Validate an allowlist before storing it.
///
/// This replaces a sanitiser that understood only bare hostnames. It silently
/// discarded any entry containing a character outside `[a-z0-9._-*]`, which meant
/// `!deny.example`, `re:^api\.example\.com$` and `github.com/org/repo` were all
/// dropped without a word -- the entry appeared saved and enforced nothing.
///
/// Now the entry syntax is parsed by the same engine that enforces it, so an entry
/// is either accepted and effective, or refused with the reason. A blanket `*` is
/// refused rather than flagged, because it is the one entry that makes the list
/// meaningless and the unrestricted network mode already exists for that intent.
fn accept_allowlist(hosts: &[String]) -> CmdResult<Vec<String>> {
    let entries: Vec<String> = hosts
        .iter()
        .map(|entry| entry.trim().to_string())
        .filter(|entry| !entry.is_empty())
        .collect();

    let validation = allowlist::validate(&entries);
    if !validation.is_acceptable() {
        return Err(validation.problems.join("\n"));
    }
    Ok(entries)
}

/* ------------------------------------------------------------------------- */
/* Tools                                                                     */
/* ------------------------------------------------------------------------- */

fn tool_view(
    tool: &deepsand_core::tools::Tool,
    selected: &[String],
    project: &Project,
    app: &AppSettings,
) -> ToolView {
    let reason = deepsand_core::tools::unavailable_reason(tool);
    ToolView {
        id: tool.id.to_string(),
        label: tool.label.to_string(),
        description: tool.description.to_string(),
        category: tool.category.label().to_string(),
        homepage: tool.homepage().map(str::to_string),
        provider: tool.provider.label().to_string(),
        enabled: selected.iter().any(|id| id == tool.id),
        mode: project.tool_mode(tool.id),
        default_enabled: ToolMode::Default.resolve(
            Some(app.global_tool_mode(tool.id)),
            deepsand_core::model::app_default_tool_enabled(tool.id),
        ),
        available: reason.is_none(),
        unavailable_reason: reason,
        hosts: tool.hosts.iter().map(|host| (*host).to_string()).collect(),
        cost_note: tool.cost.map(str::to_string),
        requires: tool.base.label().to_string(),
    }
}

/// The catalogue as it applies to one project, with the current selection.
pub fn list_tools_impl(state: &AppState, project_id: &str) -> CmdResult<ToolCatalogView> {
    let (project, app) = {
        let store = store(state);
        (
            store.project(project_id).map_err(fail)?.clone(),
            store.settings().clone(),
        )
    };
    let selection = project.effective_tools(&app);
    let project_image = container_settings::settings_for_project_modes(&app, &project).image;

    // The resolved set, so an entry that is selected but unavailable shows as not
    // enabled rather than as a lie about what the image contains.
    let selected: Vec<String> = deepsand_core::tools::resolve(Some(&selection))
        .iter()
        .map(|tool| tool.id.to_string())
        .collect();

    // Display order, not catalogue order: the panel groups consecutive entries, so this is
    // what puts the sections in the order the operator asked for.
    let tools = deepsand_core::tools::catalogue_in_display_order()
        .into_iter()
        .map(|tool| tool_view(tool, &selected, &project, &app))
        .collect();

    let running_image = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(project_id)
        .map(|live| live.container_name.clone());

    Ok(ToolCatalogView {
        project_id: project_id.to_string(),
        tools,
        effective_hosts: deepsand_core::tools::hosts_for(Some(&selection)),
        image: project_image,
        running_image,
    })
}

#[tauri::command]
pub fn list_tools(state: State<'_, AppState>, project_id: String) -> CmdResult<ToolCatalogView> {
    list_tools_impl(&state, &project_id)
}

/// Replace a project's tool selection.
///
/// The running proxies are refreshed afterwards, which is what makes switching the
/// search tool close its domains immediately rather than at the next restart: the
/// allowlist is recomputed from the new selection and pushed to the live listener.
/// Replace a project's per-tool answers.
///
/// `Default` is resolved on the host against the custom global defaults first and the
/// app defaults second, so this command stores opinions rather than a flat selection.
/// A running proxy is refreshed afterwards; switching the search tool off closes its
/// domains immediately rather than at the next restart.
pub async fn set_project_tool_modes_impl(
    state: &AppState,
    project_id: &str,
    modes: BTreeMap<String, ToolMode>,
) -> CmdResult<ToolCatalogView> {
    // Refuse an unknown id rather than storing a typo, and refuse an explicitly enabled
    // tool that this image cannot install. Default is allowed: it may resolve to off.
    for (id, mode) in &modes {
        if id == PRESENT_HTML_TOOL || id == SHOW_IMAGE_TOOL {
            continue;
        }
        let Some(tool) = deepsand_core::tools::find(id) else {
            return Err(format!("'{id}' is not a tool Deepsand knows about."));
        };
        if matches!(mode, ToolMode::Enabled) {
            if let Some(reason) = deepsand_core::tools::unavailable_reason(tool) {
                return Err(reason);
            }
        }
    }

    // What the project was building until now, captured before the modes change.
    let previous_image = {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?.clone();
        let app = store.settings().clone();
        container_settings::settings_for_project_modes(&app, &project).image
    };

    let (project, app) = {
        let mut store = store(state);
        let app = store.settings().clone();
        let project = {
            let project = store.project_mut(project_id).map_err(fail)?;
            // A project from before the tri-state model keeps its old selection when it
            // joins: seeding first is what makes one changed tool leave every other answer
            // exactly where it was.
            project.seed_tool_modes();
            for (id, mode) in &modes {
                project.tool_modes.insert(id.clone(), *mode);
            }
            // The two booleans are the effective snapshot older builds read. Keep them in
            // step with the modes, while the modes remain the thing this build resolves.
            project.present_html = project.present_html_enabled(&app);
            project.show_image = project.show_image_enabled(&app);
            project.tools = Some(project.effective_tools(&app));
            project.clone()
        };
        store.save().map_err(fail)?;
        (project, app)
    };

    // The new selection is a different tag, so a build still running for the old one is
    // building an image nothing will ask for. Cancel it rather than let it compete with the
    // build this selection needs.
    let wanted_image = container_settings::settings_for_project_modes(&app, &project).image;
    if deepsand_core::docker::Docker::cancel_superseded(&previous_image, &wanted_image) {
        tracing::info!(
            %previous_image,
            %wanted_image,
            "a build for the previous tool selection was cancelled"
        );
    }

    // The bridge reads its own copy of the two presentation flags. Both are sent because
    // a mode change can alter either one through the global defaults.
    let broker = state.broker(project_id);
    let _ = broker.set_presentation_enabled(Some(project.present_html), Some(project.show_image));

    refresh_proxies(state).await;
    list_tools_impl(state, project_id)
}

#[tauri::command]
pub async fn set_project_tool_modes(
    state: State<'_, AppState>,
    project_id: String,
    modes: BTreeMap<String, ToolMode>,
) -> CmdResult<ToolCatalogView> {
    set_project_tool_modes_impl(&state, &project_id, modes).await
}

pub async fn set_project_tools_impl(
    state: &AppState,
    project_id: &str,
    ids: Vec<String>,
) -> CmdResult<ToolCatalogView> {
    // The old flat contract is still accepted for a caller that has not moved: every
    // catalogue tool becomes an explicit Enabled or Disabled. Presentation modes are left
    // untouched, because the old call never spoke about them.
    for id in &ids {
        if deepsand_core::tools::find(id).is_none() {
            return Err(format!("'{id}' is not a tool Deepsand knows about."));
        }
    }
    let modes: BTreeMap<String, ToolMode> = deepsand_core::tools::catalogue_in_display_order()
        .iter()
        .map(|tool| {
            let mode = if ids.iter().any(|id| id == tool.id) {
                ToolMode::Enabled
            } else {
                ToolMode::Disabled
            };
            (tool.id.to_string(), mode)
        })
        .collect();
    set_project_tool_modes_impl(state, project_id, modes).await
}

#[tauri::command]
pub async fn set_project_tools(
    state: State<'_, AppState>,
    project_id: String,
    ids: Vec<String>,
) -> CmdResult<ToolCatalogView> {
    set_project_tools_impl(&state, &project_id, ids).await
}

/* ------------------------------------------------------------------------- */
/* Thinking intensity                                                        */
/* ------------------------------------------------------------------------- */

/// Write the current thinking settings into the project's `settings.json`, and into
/// a running sandbox if there is one. Returns whether a running sandbox was updated.
pub(crate) fn push_live_settings(state: &AppState, project_id: &str) -> CmdResult<bool> {
    let (config_dir, container, resolved) = {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?.clone();
        let app = store.settings().clone();
        let config_dir = store
            .data_dir()
            .join("projects")
            .join(project_id)
            .join("config");
        drop(store);
        let host = credentials::read_host_config();
        let stored_key = app_api_key(state);
        let resolved =
            credentials::resolve_with_app_key(&project, &app, &host, stored_key.as_deref());
        let container = state
            .sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(project_id)
            .map(|live| live.container_name.clone());
        (config_dir, container, resolved)
    };

    // Read-modify-write rather than regenerate, so a live change cannot drop a setting it
    // did not come here to change. The file already holds the model, the
    // token and the permissions, and reproducing that here would be a second
    // implementation of `build_deepcode_settings`, free to drift from the first.
    let path = config_dir.join("settings.json");
    let mut root: serde_json::Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new()));

    if let Some(map) = root.as_object_mut() {
        map.insert(
            "thinkingEnabled".into(),
            serde_json::Value::Bool(resolved.thinking_enabled),
        );
        map.insert(
            "reasoningEffort".into(),
            serde_json::Value::String(resolved.reasoning_effort.clone()),
        );
        // The model lives in the settings' `env` block, which is where the CLI reads it from.
        // Written from the resolved credentials, so clearing a project's override puts the
        // configured model back rather than leaving the last choice behind.
        let env = map
            .entry("env")
            .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
        if let Some(env) = env.as_object_mut() {
            env.insert(
                "MODEL".into(),
                serde_json::Value::String(resolved.model.clone()),
            );
        }
    }

    let bytes = serde_json::to_vec_pretty(&root)
        .map_err(|err| format!("could not encode the settings: {err}"))?;
    if config_dir.exists() {
        std::fs::write(&path, &bytes)
            .map_err(|err| format!("could not update {}: {err}", path.display()))?;
    }

    let Some(container) = container else {
        return Ok(false);
    };
    // A missing daemon is not a failure: the setting is saved, and the next start
    // will pick it up.
    let Ok(docker) = state.docker() else {
        return Ok(false);
    };
    match docker.write_into_container(&container, "/home/deepcode/.deepcode/settings.json", &bytes) {
        Ok(()) => Ok(true),
        Err(err) => {
            // A warning rather than an error: the setting is saved either way, and
            // reporting a hard failure would make a cosmetic problem look fatal.
            tracing::warn!("could not push the thinking setting into {container}: {err}");
            Ok(false)
        }
    }
}

pub fn get_effort_impl(state: &AppState, project_id: &str) -> CmdResult<EffortView> {
    let project = store(state).project(project_id).map_err(fail)?.clone();
    let controlling = project.credentials.reasoning_effort.is_none();
    let running = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(project_id);
    // Set by the setter after it pushes; a plain read means nothing was pushed.
    let applied_live = false;
    Ok(EffortView {
        project_id: project_id.to_string(),
        value: project.reasoning_effort.as_str().to_string(),
        deferring: project.reasoning_effort.is_deferring(),
        options: ReasoningEffort::ALL
            .iter()
            .map(|effort| EffortOption {
                value: effort.as_str().to_string(),
                label: effort.label().to_string(),
                description: effort.description().to_string(),
            })
            .collect(),
        controlling,
        // Only a real problem when the sandbox did not receive the change, which the
        // setter reports by overriding this after a failed push.
        restart_needed: running && !applied_live,
        applied_live,
    })
}

#[tauri::command]
pub fn get_effort(state: State<'_, AppState>, project_id: String) -> CmdResult<EffortView> {
    get_effort_impl(&state, &project_id)
}

/// Change how hard the model thinks.
///
/// Saved and written into the project's generated configuration in one step, so the
/// switch does not need a separate Save: what the operator sees is already on disk.
///
/// Note that DeepCode reads its configuration when it starts, so an in-flight sandbox
/// keeps the effort it began with until it is restarted. The switch is immediate for
/// the sandbox's configuration, not for the model conversation already in progress.
pub fn set_effort_impl(
    state: &AppState,
    project_id: &str,
    value: &str,
) -> CmdResult<EffortView> {
    let effort = ReasoningEffort::parse(value).ok_or_else(|| {
        format!(
            "'{value}' is not a thinking intensity. Expected one of none, low, high, max, default."
        )
    })?;

    {
        let mut store = store(state);
        let project = store.project_mut(project_id).map_err(fail)?;
        project.reasoning_effort = effort;
        store.save().map_err(fail)?;
    }

    // Applied now, not at the next start: the CLI reads its settings file per run,
    // so rewriting the file the sandbox reads is enough.
    let applied_live = push_live_settings(state, project_id)?;

    let mut view = get_effort_impl(state, project_id)?;
    view.applied_live = applied_live;
    view.restart_needed = view.restart_needed && !applied_live;
    Ok(view)
}

#[tauri::command]
pub fn set_effort(
    state: State<'_, AppState>,
    project_id: String,
    value: String,
) -> CmdResult<EffortView> {
    set_effort_impl(&state, &project_id, &value)
}

/* ------------------------------------------------------------------------- */
/* Cancelling a build                                                        */
/* ------------------------------------------------------------------------- */

/// Stop a build that is running.
///
/// The operator's own control: installing tools takes minutes and can stall, and until now the
/// only way out of a stalled build was to close the app -- which, before `terminate_our_clients`,
/// left the build running behind it. Passing no image stops whatever is being built.
pub fn cancel_build_impl(image: Option<String>) -> CmdResult<Vec<String>> {
    let targets = match image {
        Some(image) => vec![image],
        None => deepsand_core::docker::builds_in_flight(),
    };
    let mut stopped = Vec::new();
    for tag in targets {
        if deepsand_core::docker::cancel_build(&tag) {
            stopped.push(tag);
        }
    }
    Ok(stopped)
}

#[tauri::command]
pub async fn cancel_build(app: AppHandle, image: Option<String>) -> CmdResult<Vec<String>> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _ = tauri::Manager::state::<AppState>(&handle);
        cancel_build_impl(image)
    })
    .await
    .map_err(|err| format!("the build could not be cancelled: {err}"))?
}

/* ------------------------------------------------------------------------- */
/* Attachments                                                               */
/* ------------------------------------------------------------------------- */

/// The two host attachment directories live in `deepsand_core::attachments`, shared with the
/// presentation validator so a file the host placed can always be named in an answer.
use deepsand_core::attachments::{dropped_file_dir, warns_about_size, ATTACHMENTS_DIR, INCOMING_DIR};

/// The largest attachment. These bytes travel through the app's memory and then through
/// `docker exec`'s stdin, so a dropped disk image should be a message rather than a hang.
/// A ceiling for something pasted. Those bytes come through the window encoded as base64, so
/// they are held in memory more than once before they are anywhere.
const MAX_ATTACHMENT_BYTES: u64 = 25 * 1024 * 1024;

/// A dropped file larger than this is streamed unchanged rather than read into memory for
/// redaction. The model-request redactor is the backstop if the agent reads it and sends it.
const MAX_REDACT_ATTACHMENT_BYTES: u64 = 32 * 1024 * 1024;

/// A ceiling for a dropped file, which is streamed off the disk into the container: never all
/// in memory at once, and no requirement that Docker can see the drive. Generous on purpose,
/// because a tarball or a log an operator wants looked at is exactly what gets dropped in.
const MAX_DROPPED_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// A folder is copied as one tree, so its ceiling is about the whole tree rather than one
/// file. The scan stops before a staging copy can fill the disk, and the number of entries
/// keeps a directory with millions of tiny files from becoming a multi-minute silence.
const MAX_FOLDER_BYTES: u64 = 512 * 1024 * 1024;
const MAX_FOLDER_ENTRIES: usize = 20_000;
const MAX_FOLDER_DEPTH: usize = 64;
const FOLDER_COPY_TIMEOUT: Duration = Duration::from_secs(600);

/// Run host→container work while a decision freeze may be holding the container.
///
/// A presentation or permission dialog pauses the container, and a paused container refuses
/// `docker exec` outright -- so an upload from an HTML or image field failed before it began.
/// Copying an operator-chosen attachment is host work, not an answer to the pending decision,
/// so the sandbox is thawed for the operation and put back immediately afterwards. The frozen
/// flag is left as it was unless pausing back fails, in which case the watcher can try again.
fn with_thawed_container<T>(
    state: &AppState,
    project_id: &str,
    container: &str,
    docker: &Docker,
    work: impl FnOnce() -> CmdResult<T>,
) -> CmdResult<T> {
    let thawed = if state.is_frozen(project_id) {
        if !docker.unpause_container_within(container, Docker::START_LEASH) {
            return Err(
                "the sandbox is held by an open popup and did not resume, so the file could \
                 not be copied in."
                    .to_string(),
            );
        }
        true
    } else {
        false
    };
    let result = work();
    if thawed && !docker.pause_container(container) {
        state.clear_frozen(project_id);
        tracing::warn!("an attachment finished but the sandbox could not be paused again");
    }
    result
}

/// A safe name for an attachment, prefixed so two pastes never collide.
///
/// The suggestion comes from a filename or from whatever the webview decided to call a pasted
/// image, so it is reduced to its last component and to characters that cannot mean anything to
/// a shell or a path.
fn attachment_name(suggested: &str, stamp: u64) -> String {
    let last = suggested
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("file")
        .to_string();
    let cleaned: String = last
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() {
        format!("{stamp}-file")
    } else {
        format!("{stamp}-{cleaned}")
    }
}

/// The container to put an attachment in, or an explanation of why there is none.
fn attachment_container(state: &AppState, project_id: &str) -> CmdResult<String> {
    state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(project_id)
        .map(|live| live.container_name.clone())
        .ok_or_else(|| {
            "There is no sandbox running for this project, so there is nowhere inside it to put \
             that. Start the project, then paste or drop it again."
                .to_string()
        })
}

/// Redact known secret values from a text attachment before it enters the sandbox.
///
/// This is deliberately for files the host is *copying*. A file already in the workspace is
/// never rewritten -- editing the operator's project to hide a token would be a much worse
/// bug than the leak being prevented. The model-request redactor is the backstop for those.
///
/// Binary content (including any file with a NUL byte) is left byte-for-byte alone.
fn redact_attachment(
    state: &impl AsAppState,
    project_id: &str,
    name: &str,
    bytes: &[u8],
) -> Option<Vec<u8>> {
    let redactor = deepsand_core::redaction::Redactor::new(redaction_values(state, project_id));
    let redacted = redactor.redact_bytes(bytes)?;
    tracing::info!(
        "redacted known secret values from attachment {name} before it entered the sandbox"
    );
    Some(redacted)
}

/// Put bytes inside the running sandbox and return the path to type into the terminal.
fn put_attachment(
    state: &AppState,
    project_id: &str,
    container: &str,
    suggested: &str,
    bytes: &[u8],
) -> CmdResult<String> {
    let redacted = redact_attachment(state, project_id, suggested, bytes);
    let bytes = redacted.as_deref().unwrap_or(bytes);
    if bytes.len() as u64 > MAX_ATTACHMENT_BYTES {
        return Err(format!(
            "{} is {} MB, and the limit for something pasted or dropped in is {} MB.",
            suggested,
            bytes.len() / (1024 * 1024),
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        ));
    }
    let docker = state.docker().map_err(fail)?;
    let path = format!(
        "{ATTACHMENTS_DIR}/{}",
        attachment_name(suggested, deepsand_core::now_ms().max(0) as u64)
    );
    // A presentation holds the sandbox paused while it waits for an answer; a paused container
    // refuses `docker exec`, so copying the operator's chosen file is done with the container
    // thawed for this one host operation and paused again immediately afterwards.
    with_thawed_container(state, project_id, container, &docker, || {
        docker
            .make_dirs_in_container(container, ATTACHMENTS_DIR)
            .map_err(|err| format!("could not prepare the sandbox's attachments directory: {err}"))?;
        docker
            .write_into_container(container, &path, bytes)
            .map_err(|err| format!("could not write {suggested} into the sandbox: {err}"))?;
        // A write that says it worked is still a claim. The agent is about to be handed this
        // path, and a path to nothing is worse than a refusal that names the problem.
        if !docker.container_has_file(container, &path).map_err(fail)? {
            return Err(format!(
                "{suggested} was written but the sandbox cannot read {path} back, so it was not              attached. Paste it again if the sandbox was restarted."
            ));
        }
        Ok(path)
    })
}

/// Attach paths from a drop.
///
/// A path the sandbox can already see -- inside the workspace *or inside a grant* -- is named
/// where the sandbox sees it, and nothing is copied. A file from outside is outside the
/// project's permitted directories: it is copied in, and only after the operator has said yes
/// to the outside warning (unless they have turned that off) and, for a large file, to the
/// size warning. A **directory** from outside is not copied or granted here at all: it is
/// returned in `AttachmentView::folders`, and the window asks whether to grant access or copy
/// the tree in.
///
/// The four-argument form is kept as the default entry point (large files are unconfirmed, so
/// the first call reports them). The command uses the confirmed form.
pub fn attach_paths_impl(
    state: &AppState,
    project_id: &str,
    paths: Vec<String>,
    confirmed_outside: bool,
) -> CmdResult<AttachmentView> {
    attach_paths_confirmed_impl(state, project_id, paths, confirmed_outside, false)
}

/// Attach paths with both the outside and the large-file confirmations.
pub fn attach_paths_confirmed_impl(
    state: &AppState,
    project_id: &str,
    paths: Vec<String>,
    confirmed_outside: bool,
    confirmed_large: bool,
) -> CmdResult<AttachmentView> {
    let (project, grants, warn) = {
        let guard = store(state);
        let project = guard.project(project_id).map_err(fail)?.clone();
        // Active grants only: an expired grant is not a place the sandbox can still see.
        let grants = guard.active_grants(project_id);
        let warn = guard.settings().warn_on_outside_drops;
        (project, grants, warn)
    };
    let container = attachment_container(state, project_id)?;
    let docker = state.docker().map_err(fail)?;

    let mut view = AttachmentView {
        paths: Vec::new(),
        problems: Vec::new(),
        outside: Vec::new(),
        folders: Vec::new(),
        large: Vec::new(),
    };

    with_thawed_container(state, project_id, &container, &docker, || {
        for raw in paths {
            // Canonical first: a symlink or a `..` must not be able to name something outside a
            // permitted directory and be treated as if it were inside one.
            let Ok(canonical) = std::fs::canonicalize(&raw) else {
                view.problems.push(format!("{raw} could not be read"));
                continue;
            };

            // A file the sandbox already sees -- in the workspace or under a grant -- needs no
            // copy at all: the path it needs is the mount path. This is the same rule for both,
            // because from the sandbox's point of view a grant is just another mount.
            if let Some(sandbox_path) = deepsand_core::attachments::in_sandbox_path(
                &canonical,
                Path::new(&project.root_dir),
                &grants,
            ) {
                view.paths.push(sandbox_path);
                continue;
            }

            let meta = match std::fs::metadata(&canonical) {
                Ok(meta) => meta,
                Err(err) => {
                    view.problems.push(format!("{raw} could not be read: {err}"));
                    continue;
                }
            };
            let name = canonical
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| "file".to_string());

            if meta.is_dir() {
                // A folder has two possible answers -- a mount, or a copy -- and they mean
                // different things. Return it untouched; the window asks which one the operator
                // wants before anything is written or granted.
                view.folders.push(canonical.to_string_lossy().to_string());
                continue;
            }
            // Streamed from its path, rather than read into memory and sent with `docker cp` as
            // it used to be. Reading it in put a ceiling on it that had nothing to do with what
            // the sandbox can hold, and copying it asked the daemon to be able to see the drive
            // it is on, which is what a file from outside the project directory trips over.
            if meta.len() > MAX_DROPPED_BYTES {
                view.problems.push(format!(
                    "{} is {} MB, and the limit for a dropped file is {} MB.",
                    name,
                    meta.len() / (1024 * 1024),
                    MAX_DROPPED_BYTES / (1024 * 1024)
                ));
                continue;
            }

            // Both questions are collected before anything is copied. The window shows what
            // each means and calls again with the confirmations, so a refusal costs nothing
            // and a large file outside the project asks once instead of twice.
            let needs_outside = warn && !confirmed_outside;
            let needs_large = warns_about_size(meta.len()) && !confirmed_large;
            if needs_outside {
                view.outside.push(canonical.to_string_lossy().to_string());
            }
            if needs_large {
                view.large.push(AttachmentLargeFile {
                    path: canonical.to_string_lossy().to_string(),
                    size_bytes: meta.len(),
                });
            }
            if needs_outside || needs_large {
                continue;
            }

            // Never the workspace: a dropped file is not part of the repository, and a
            // `git add -A` after a screenshot should not pick it up. Large files go to the
            // disk-backed state volume because `/tmp` is a RAM-limited tmpfs and a 1.4 GB
            // file there can take the container (and the VM) down with an OOM kill.
            let dir = dropped_file_dir(meta.len());
            let dest = attachment_name(&name, deepsand_core::now_ms().max(0) as u64);
            let inside = format!("{dir}/{dest}");
            // A text file small enough to hold in memory is inspected before it is copied.
            // Larger files keep the streaming path untouched; the model-request redactor still
            // covers a secret the agent reads out of one and sends.
            let redacted = if meta.len() <= MAX_REDACT_ATTACHMENT_BYTES {
                std::fs::read(&canonical)
                    .ok()
                    .and_then(|bytes| redact_attachment(state, project_id, &name, &bytes))
            } else {
                None
            };
            let written = if let Some(bytes) = redacted {
                docker
                    .make_dirs_in_container(&container, dir)
                    .and_then(|()| docker.write_into_container(&container, &inside, &bytes))
            } else {
                docker.write_file_into_container(&container, dir, &dest, &canonical)
            };
            match written {
                Ok(()) => match docker.container_has_file(&container, &inside) {
                    Ok(true) => view.paths.push(inside),
                    Ok(false) => view.problems.push(format!(
                        "{name} was copied but the sandbox cannot see {inside}, so it was not attached.                      Paste or drop it again if the sandbox was restarted."
                    )),
                    Err(err) => view.problems.push(err.to_string()),
                },
                Err(err) => view.problems.push(err.to_string()),
            }
        }
        Ok(())
    })?;

    Ok(view)
}

/// Copy dropped files into the sandbox.
///
/// Async because a dropped file can be gigabytes and streaming it would otherwise hold the
/// window's UI thread for the whole copy.
#[tauri::command]
pub async fn attach_paths(
    app: AppHandle,
    project_id: String,
    paths: Vec<String>,
    confirmed_outside: bool,
    confirmed_large: Option<bool>,
) -> CmdResult<AttachmentView> {
    let handle = app.clone();
    let confirmed_large = confirmed_large.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        attach_paths_confirmed_impl(
            &state,
            &project_id,
            paths,
            confirmed_outside,
            confirmed_large,
        )
    })
    .await
    .map_err(|err| format!("the attachment could not be completed: {err}"))?
}

/// Attach bytes with no path of their own: what a pasted image or file gives the window.
pub fn attach_bytes_impl(
    state: &AppState,
    project_id: &str,
    name: String,
    base64_data: String,
) -> CmdResult<AttachmentView> {
    use base64::Engine as _;
    let container = attachment_container(state, project_id)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_data.as_bytes())
        .map_err(|err| format!("{name} did not arrive intact: {err}"))?;

    let mut view = AttachmentView {
        paths: Vec::new(),
        problems: Vec::new(),
        // A pasted image has no host path, so it is never "outside" anything.
        outside: Vec::new(),
        folders: Vec::new(),
        large: Vec::new(),
    };
    match put_attachment(state, project_id, &container, &name, &bytes) {
        Ok(path) => view.paths.push(path),
        Err(err) => view.problems.push(err),
    }
    Ok(view)
}

#[tauri::command]
pub async fn attach_bytes(
    app: AppHandle,
    project_id: String,
    name: String,
    base64_data: String,
) -> CmdResult<AttachmentView> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        attach_bytes_impl(&state, &project_id, name, base64_data)
    })
    .await
    .map_err(|err| format!("the attachment could not be completed: {err}"))?
}

/// What a folder staging pass counted, and what it had to leave behind.
#[derive(Default)]
struct FolderStage {
    entries: usize,
    bytes: u64,
    skipped: usize,
}

/// Copy one directory tree into a staging directory, redacting small text files on the way.
///
/// The staging copy exists so the tree can be sent with one `docker cp` while still giving the
/// redactor a chance at each text file. Symlinks and special files are skipped: a link copied
/// into the sandbox can point at something the original did not mean inside the container, and
/// a FIFO has no meaningful bytes to copy. The count is reported rather than pretending the
/// copy was complete.
fn stage_folder(
    state: &AppState,
    project_id: &str,
    from: &Path,
    to: &Path,
    depth: usize,
    stage: &mut FolderStage,
) -> CmdResult<()> {
    if depth > MAX_FOLDER_DEPTH {
        return Err(format!(
            "the folder is deeper than {MAX_FOLDER_DEPTH} levels; copy it into the project or grant it instead."
        ));
    }
    let entries = std::fs::read_dir(from)
        .map_err(|err| format!("{} could not be read: {err}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("{} could not be read: {err}", from.display()))?;
        stage.entries += 1;
        if stage.entries > MAX_FOLDER_ENTRIES {
            return Err(format!(
                "the folder has more than {MAX_FOLDER_ENTRIES} entries; copy it into the project or grant it instead."
            ));
        }
        let source = entry.path();
        let target = to.join(entry.file_name());
        let meta = std::fs::symlink_metadata(&source)
            .map_err(|err| format!("{} could not be read: {err}", source.display()))?;
        if meta.file_type().is_symlink() {
            stage.skipped += 1;
            continue;
        }
        if meta.is_dir() {
            std::fs::create_dir_all(&target)
                .map_err(|err| format!("{} could not be copied: {err}", target.display()))?;
            stage_folder(state, project_id, &source, &target, depth + 1, stage)?;
            continue;
        }
        if !meta.is_file() {
            stage.skipped += 1;
            continue;
        }
        stage.bytes = stage.bytes.saturating_add(meta.len());
        if stage.bytes > MAX_FOLDER_BYTES {
            return Err(format!(
                "the folder is larger than {} MB; copy it into the project or grant it instead.",
                MAX_FOLDER_BYTES / (1024 * 1024)
            ));
        }
        let name = source
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string());
        let redacted = if meta.len() <= MAX_REDACT_ATTACHMENT_BYTES {
            std::fs::read(&source)
                .ok()
                .and_then(|bytes| redact_attachment(state, project_id, &name, &bytes))
        } else {
            None
        };
        if let Some(bytes) = redacted {
            std::fs::write(&target, bytes)
                .map_err(|err| format!("{} could not be copied: {err}", target.display()))?;
        } else {
            std::fs::copy(&source, &target)
                .map_err(|err| format!("{} could not be copied: {err}", source.display()))?;
        }
    }
    Ok(())
}

/// Copy a dropped folder into the same disposable directory files use.
///
/// A folder is staged locally so text files can be redacted before they enter the sandbox; the
/// tree then goes through one `docker cp`. The result is a sandbox path, never a host path.
pub fn copy_folder_impl(
    state: &AppState,
    project_id: &str,
    raw: &str,
) -> CmdResult<AttachmentView> {
    let container = attachment_container(state, project_id)?;
    let canonical = std::fs::canonicalize(raw)
        .map_err(|err| format!("{raw} could not be read: {err}"))?;
    let meta = std::fs::metadata(&canonical)
        .map_err(|err| format!("{raw} could not be read: {err}"))?;
    if !meta.is_dir() {
        return Err(format!("{raw} is not a folder."));
    }
    let name = canonical
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "folder".to_string());
    let stamp = deepsand_core::now_ms().max(0) as u64;
    let dest = attachment_name(&name, stamp);
    let inside = format!("{INCOMING_DIR}/{dest}");
    let staging = std::env::temp_dir().join(format!(
        "deepsand-folder-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));

    let mut view = AttachmentView {
        paths: Vec::new(),
        problems: Vec::new(),
        outside: Vec::new(),
        folders: Vec::new(),
        // A folder has its own grant-versus-copy dialog, so it never needs the large-file
        // confirmation this list drives for single dropped files.
        large: Vec::new(),
    };
    let outcome: CmdResult<usize> = (|| {
        std::fs::create_dir_all(&staging).map_err(|err| {
            format!(
                "a temporary folder for {name} could not be created: {err}"
            )
        })?;
        let mut stage = FolderStage::default();
        stage_folder(state, project_id, &canonical, &staging, 0, &mut stage)?;
        let docker = state.docker().map_err(fail)?;
        // A presentation keeps the sandbox paused, and `docker exec` is refused by a paused
        // container. The operator explicitly chose to copy; the agent's tool call is still
        // blocked on the unanswered presentation, so a short thaw for the host copy is not a
        // decision and the container is put back immediately afterwards.
        let thawed = if state.is_frozen(project_id) {
            if !docker.unpause_container_within(&container, Docker::START_LEASH) {
                return Err(format!(
                    "{name} could not be copied because the sandbox is held by an open popup and did not resume."
                ));
            }
            true
        } else {
            false
        };
        let operation: CmdResult<usize> = (|| {
            docker
                .make_dirs_in_container(&container, &inside)
                .map_err(|err| format!("could not prepare {inside}: {err}"))?;
            docker
                .copy_into_container_within(&container, &staging, &inside, FOLDER_COPY_TIMEOUT)
                .map_err(|err| format!("{name} could not be copied into the sandbox: {err}"))?;
            // `docker cp` writes as root. Root can hand the tree to the sandbox user because
            // this container keeps CAP_CHOWN; without the hand-off the agent cannot read its
            // own copy.
            docker
                .chown_in_container(&container, &inside)
                .map_err(|err| {
                    format!("{name} was copied but could not be handed to the sandbox user: {err}")
                })?;
            if !docker
                .container_has_dir(&container, &inside)
                .map_err(fail)?
            {
                return Err(format!(
                    "{name} was copied but the sandbox cannot see {inside}, so it was not attached."
                ));
            }
            Ok(stage.skipped)
        })();
        if thawed && !docker.pause_container(&container) {
            // Let the watcher try again on its next tick; it reads this set rather than asking
            // Docker on every tick.
            state.clear_frozen(project_id);
            tracing::warn!("a folder copy finished but the sandbox could not be paused again");
        }
        operation
    })();
    let _ = std::fs::remove_dir_all(&staging);

    match outcome {
        Ok(skipped) => {
            view.paths.push(inside);
            if skipped > 0 {
                view.problems.push(format!(
                    "{name}: {skipped} symbolic link(s) or special file(s) were skipped."
                ));
            }
        }
        Err(err) => view.problems.push(err),
    }
    Ok(view)
}

/// Copy a folder into the sandbox. Async because `docker cp` can stream a large tree, and a
/// synchronous command would hold the UI thread while it does.
#[tauri::command]
pub async fn copy_folder(
    app: AppHandle,
    project_id: String,
    path: String,
) -> CmdResult<AttachmentView> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        copy_folder_impl(&state, &project_id, &path)
    })
    .await
    .map_err(|err| format!("the folder copy could not be completed: {err}"))?
}

/* ------------------------------------------------------------------------- */
/* Model                                                                     */
/* ------------------------------------------------------------------------- */

/// The dropdown's view of a project: what it runs, what configuration says, and what its API
/// offers.
fn model_view(state: &AppState, project_id: &str) -> CmdResult<ModelView> {
    let (chosen, configured, running) = {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?.clone();
        let app = store.settings().clone();
        drop(store);
        let host = credentials::read_host_config();
        let stored_key = app_api_key(state);
        let resolved =
            credentials::resolve_with_app_key(&project, &app, &host, stored_key.as_deref());
        let running = state
            .sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains_key(project_id);
        (
            project
                .credentials
                .model
                .clone()
                .filter(|model| !model.trim().is_empty()),
            resolved.model,
            running,
        )
    };

    let options = state
        .models
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .as_ref()
        .map(|(_, choices)| choices.clone())
        .unwrap_or_default();

    Ok(ModelView {
        project_id: project_id.to_string(),
        deferring: chosen.is_none(),
        value: chosen,
        configured,
        options,
        problem: None,
        // A plain read pushed nothing; the setter overrides this.
        applied_live: false,
        restart_needed: running,
    })
}

pub fn get_model_impl(state: &AppState, project_id: &str) -> CmdResult<ModelView> {
    model_view(state, project_id)
}

#[tauri::command]
pub fn get_model(state: State<'_, AppState>, project_id: String) -> CmdResult<ModelView> {
    get_model_impl(&state, &project_id)
}

/// DeepSeek's surge-pricing schedule for this project, when it uses DeepSeek's own API.
///
/// The provider decision goes through the same credential resolution a sandbox start uses,
/// so a project override, the host's settings file and Deepsand's default base URL all agree.
/// A DeepSeek model served through another provider gets no badge: its billing follows that
/// provider's rate card, not DeepSeek's.
#[tauri::command]
pub fn get_deepseek_pricing(
    state: State<'_, AppState>,
    project_id: String,
) -> CmdResult<DeepSeekPricingView> {
    get_deepseek_pricing_impl(&state, &project_id)
}

pub fn get_deepseek_pricing_impl(
    state: &AppState,
    project_id: &str,
) -> CmdResult<DeepSeekPricingView> {
    let (project, app) = {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?.clone();
        let app = store.settings().clone();
        (project, app)
    };
    let host = credentials::read_host_config();
    let resolved = credentials::resolve(&project, &app, &host);
    let is_deepseek = deepsand_core::deepseek_pricing::uses_deepseek_api(&resolved.base_url);
    Ok(DeepSeekPricingView {
        project_id: project_id.to_string(),
        is_deepseek,
        peak_windows_utc: if is_deepseek {
            deepsand_core::deepseek_pricing::peak_windows_utc()
        } else {
            Vec::new()
        },
    })
}

/// Choose the model, or go back to deferring.
///
/// Saved and pushed in one step, like the thinking switch, so what the operator sees is what is
/// on disk. DeepCode reads its configuration when it starts, so a conversation already in
/// progress keeps the model it began with until the sandbox is restarted.
pub fn set_model_impl(
    state: &AppState,
    project_id: &str,
    model: Option<String>,
) -> CmdResult<ModelView> {
    let value = model
        .map(|model| model.trim().to_string())
        .filter(|model| !model.is_empty());

    {
        let mut store = store(state);
        let project = store.project_mut(project_id).map_err(fail)?;
        project.credentials.model = value.clone();
        store.save().map_err(fail)?;
    }

    let applied_live = push_live_settings(state, project_id)?;
    let mut view = model_view(state, project_id)?;
    view.applied_live = applied_live;
    view.restart_needed = view.restart_needed && !applied_live;
    Ok(view)
}

#[tauri::command]
pub fn set_model(
    state: State<'_, AppState>,
    project_id: String,
    model: Option<String>,
) -> CmdResult<ModelView> {
    set_model_impl(&state, &project_id, model)
}

/// Ask the project's own API which models it offers.
///
/// The request is made here rather than in the window because it is signed with the API key,
/// and that key belongs to the sandbox's configuration rather than to the frontend. A list that
/// cannot be read is not an error the operator has to act on: the answer comes back with
/// `problem` set, so the dropdown still offers the two choices that need no list at all.
pub async fn list_models_impl(state: &AppState, project_id: &str) -> CmdResult<ModelView> {
    let (base_url, api_key) = {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?.clone();
        let app = store.settings().clone();
        drop(store);
        let host = credentials::read_host_config();
        let stored_key = app_api_key(state);
        let resolved =
            credentials::resolve_with_app_key(&project, &app, &host, stored_key.as_deref());
        (resolved.base_url.trim().to_string(), resolved.api_key)
    };

    let mut view = model_view(state, project_id)?;
    if base_url.is_empty() {
        view.problem = Some(
            "No base URL is configured for this project's API, so its models cannot be listed."
                .into(),
        );
        return Ok(view);
    }
    let Some(api_key) = api_key.filter(|key| !key.trim().is_empty()) else {
        view.problem = Some(
            "No API key is configured for this project's API, so its models cannot be listed. \
             Custom still works: type a model name and it is used as it is."
                .into(),
        );
        return Ok(view);
    };

    // The key is digested, never kept: this cache exists to avoid repeating a request, not to
    // hold a second copy of a secret.
    let cache_key = format!(
        "{base_url}|{}",
        deepsand_core::seccomp::digest(api_key.as_bytes())
    );
    {
        let cached = state.models.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((key, choices)) = cached.as_ref() {
            if *key == cache_key && !choices.is_empty() {
                view.options = choices.clone();
                return Ok(view);
            }
        }
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
    {
        Ok(client) => client,
        Err(err) => {
            view.problem = Some(format!("could not prepare the request: {err}"));
            return Ok(view);
        }
    };

    let mut problem = None;
    for url in deepsand_core::models::model_endpoints(&base_url) {
        match client
            .get(&url)
            .bearer_auth(&api_key)
            .header("accept", "application/json")
            .send()
            .await
        {
            Ok(response) => {
                let status = response.status();
                let body = response.text().await.unwrap_or_default();
                let choices = deepsand_core::models::parse_models(&body);
                if status.is_success() && !choices.is_empty() {
                    *state.models.lock().unwrap_or_else(|p| p.into_inner()) =
                        Some((cache_key.clone(), choices.clone()));
                    view.options = choices;
                    return Ok(view);
                }
                // Why it failed decides what to advise: no enumeration at all is a reason to
                // use Custom, a refused key is a reason to fix the key.
                problem = Some(deepsand_core::models::listing_problem(&url, status.as_u16(), &body));
            }
            Err(err) => {
                problem = Some(format!("{url} could not be reached: {err}"));
            }
        }
    }

    tracing::warn!("could not list models for {project_id}: {problem:?}");
    view.problem = Some(
        problem.unwrap_or_else(|| "the model list could not be read".to_string())
            + ". Custom still works: type a model name and it is used as it is.",
    );
    Ok(view)
}

#[tauri::command]
pub async fn list_models(state: State<'_, AppState>, project_id: String) -> CmdResult<ModelView> {
    list_models_impl(&state, &project_id).await
}

/* ------------------------------------------------------------------------- */
/* Secrets                                                                   */
/* ------------------------------------------------------------------------- */

fn secret_view(name: &str, value: &str, enabled: bool) -> SecretView {
    SecretView {
        name: name.to_string(),
        enabled,
        // A fixed run of dots rather than a partial reveal: a preview is a leak that
        // looks like a convenience.
        masked: "\u{2022}".repeat(12),
        length: value.chars().count(),
    }
}

pub fn list_secrets_impl(state: &AppState, project_id: &str) -> CmdResult<SecretListView> {
    // Check the project exists first, so a typo is a clear error rather than an
    // empty table.
    {
        let store = store(state);
        store.project(project_id).map_err(fail)?;
    }
    let restart_needed = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(project_id);

    let secrets = match open_secrets(state, project_id) {
        Some(store) => store,
        None => {
            return Ok(SecretListView {
                project_id: project_id.to_string(),
                secrets: Vec::new(),
                available: false,
                unavailable_reason: Some(
                    "Deepsand could not open the encryption key for your secrets. It normally keeps one \
                     in your operating system's keystore. Set DEEPSAND_SECRETS_KEY to a 64-character \
                     hex value to run without a keystore, and restart Deepsand."
                        .to_string(),
                ),
                restart_needed,
                reserved: deepsand_core::secrets::reserved_names(),
            });
        }
    };

    let view = secret_view_list(
        &secrets,
        project_id,
        restart_needed,
        &disabled_secrets(state, project_id),
    );
    Ok(view)
}

/// The secret names this project has switched off.
///
/// Read from the project rather than passed around: every caller that builds a view wants
/// the same answer, and reading it in one place is what keeps them agreeing.
fn disabled_secrets(state: &impl AsAppState, project_id: &str) -> Vec<String> {
    store(state)
        .project(project_id)
        .map(|project| project.disabled_secrets.clone())
        .unwrap_or_default()
}

fn secret_view_list(
    secrets: &deepsand_core::secrets::Secrets,
    project_id: &str,
    restart_needed: bool,
    disabled: &[String],
) -> SecretListView {
    match secrets.all() {
        Ok(map) => SecretListView {
            project_id: project_id.to_string(),
            secrets: map.iter().map(|(name, value)| {
                secret_view(name, value, !disabled.iter().any(|off| off == name))
            }).collect(),
            available: true,
            unavailable_reason: None,
            restart_needed,
            reserved: deepsand_core::secrets::reserved_names(),
        },
        Err(err) => SecretListView {
            project_id: project_id.to_string(),
            secrets: Vec::new(),
            available: false,
            unavailable_reason: Some(err.to_string()),
            restart_needed,
            reserved: deepsand_core::secrets::reserved_names(),
        },
    }
}

#[tauri::command]
pub fn list_secrets(state: State<'_, AppState>, project_id: String) -> CmdResult<SecretListView> {
    list_secrets_impl(&state, &project_id)
}

/// Store or replace one secret.
///
/// Put text on the clipboard without it passing through the window.
///
/// The value goes to the child's stdin and never into an argument, so it is not in a process
/// listing; and it is never returned to the UI, so the panel can say it copied a secret
/// without ever holding one. Every platform helper here reads stdin for exactly this reason.
fn set_clipboard(text: &str) -> std::result::Result<(), String> {
    #[cfg(target_os = "windows")]
    let candidates: &[&[&str]] = &[&["clip.exe"]];
    #[cfg(target_os = "macos")]
    let candidates: &[&[&str]] = &[&["pbcopy"]];
    #[cfg(all(unix, not(target_os = "macos")))]
    let candidates: &[&[&str]] = &[
        &["wl-copy"],
        &["xclip", "-selection", "clipboard"],
        &["xsel", "--clipboard", "--input"],
    ];

    let mut last = String::from("no clipboard tool is installed");
    for candidate in candidates {
        let mut command = std::process::Command::new(candidate[0]);
        command
            .args(&candidate[1..])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        // A GUI app must not flash a console window for the clip helper either; the same
        // mistake as the docker spawn on the upload path.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let Ok(mut child) = command.spawn() else {
            continue;
        };
        let mut wrote = false;
        if let Some(mut pipe) = child.stdin.take() {
            use std::io::Write as _;
            wrote = pipe.write_all(text.as_bytes()).is_ok();
        }
        match child.wait() {
            Ok(status) if status.success() && wrote => return Ok(()),
            Ok(status) => last = format!("{} exited with {status}", candidate[0]),
            Err(err) => last = format!("{} could not be waited on: {err}", candidate[0]),
        }
    }
    Err(format!("the secret could not be copied: {last}"))
}

/// Copy a secret's value to the clipboard.
///
/// The value is read here, handed to the clipboard, and dropped. It is not in the return
/// value and so never reaches the window, which is the same rule the rest of this panel
/// follows -- see the module note on SecretsPanel.
pub fn copy_secret_impl(state: &AppState, project_id: &str, name: &str) -> CmdResult<()> {
    let secrets = open_secrets(state, project_id).ok_or_else(|| {
        "Deepsand could not open the encryption key for your secrets.".to_string()
    })?;
    let map = secrets.all().map_err(fail)?;
    let value = map.get(name.trim()).ok_or_else(|| {
        format!("there is no secret called '{}'.", name.trim())
    })?;
    set_clipboard(value)
}

#[tauri::command]
pub fn copy_secret(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
) -> CmdResult<()> {
    copy_secret_impl(&state, &project_id, &name)
}

/// Switch a secret out of, or back into, the sandbox environment.
///
/// Disabling does not delete anything: the value stays encrypted and the row stays visible,
/// it simply is not written into the environment file the container is handed.
pub fn set_secret_enabled_impl(
    state: &AppState,
    project_id: &str,
    name: &str,
    enabled: bool,
) -> CmdResult<SecretListView> {
    let name = name.trim().to_string();
    {
        let mut store = store(state);
        let project = store.project_mut(project_id).map_err(fail)?;
        project.disabled_secrets.retain(|off| off != &name);
        if !enabled {
            project.disabled_secrets.push(name.clone());
        }
        let project_id = project.id.clone();
        store.append_audit(
            &project_id,
            &format!("{} secret {name}", if enabled { "ENABLE " } else { "DISABLE" }),
        );
        store.save().map_err(fail)?;
    }

    let secrets = open_secrets(state, project_id).ok_or_else(|| {
        "Deepsand could not open the encryption key for your secrets.".to_string()
    })?;
    let restart_needed = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(project_id);
    Ok(secret_view_list(
        &secrets,
        project_id,
        restart_needed,
        &disabled_secrets(state, project_id),
    ))
}

#[tauri::command]
pub fn set_secret_enabled(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
    enabled: bool,
) -> CmdResult<SecretListView> {
    set_secret_enabled_impl(&state, &project_id, &name, enabled)
}

/// Rename a secret, keeping its value and its on/off state.
pub fn rename_secret_impl(
    state: &AppState,
    project_id: &str,
    from: &str,
    to: &str,
) -> CmdResult<SecretListView> {
    let from = from.trim();
    let to = to.trim();
    let secrets = open_secrets(state, project_id).ok_or_else(|| {
        "Deepsand could not open the encryption key for your secrets, so nothing was renamed."
            .to_string()
    })?;
    secrets.rename(from, to).map_err(fail)?;

    {
        let mut store = store(state);
        let project = store.project_mut(project_id).map_err(fail)?;
        // The off switch belongs to the name the operator chose, so it travels with the
        // rename rather than being left behind pointing at a name that no longer exists.
        if let Some(index) = project.disabled_secrets.iter().position(|off| off == from) {
            project.disabled_secrets[index] = to.to_string();
        }
        let project_id = project.id.clone();
        store.append_audit(&project_id, &format!("RENAME secret {from} -> {to}"));
        store.save().map_err(fail)?;
    }

    let restart_needed = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(project_id);
    Ok(secret_view_list(
        &secrets,
        project_id,
        restart_needed,
        &disabled_secrets(state, project_id),
    ))
}

#[tauri::command]
pub fn rename_secret(
    state: State<'_, AppState>,
    project_id: String,
    from: String,
    to: String,
) -> CmdResult<SecretListView> {
    rename_secret_impl(&state, &project_id, &from, &to)
}

/// The value is written and then dropped: it is never echoed back, never logged, and
/// the returned view contains only the name and a length.
pub fn set_secret_impl(
    state: &AppState,
    project_id: &str,
    name: &str,
    value: &str,
) -> CmdResult<SecretListView> {
    {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?;
        let name = name.trim().to_string();
        // The audit log records that a secret changed, never its value.
        store.append_audit(
            &project.id,
            &format!("SET   secret {name}"),
        );
        store.save().map_err(fail)?;
    }

    let secrets = open_secrets(state, project_id).ok_or_else(|| {
        "Deepsand could not open the encryption key for your secrets, so nothing was saved.".to_string()
    })?;
    secrets.set(name, value).map_err(fail)?;

    let restart_needed = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(project_id);
    Ok(secret_view_list(
        &secrets,
        project_id,
        restart_needed,
        &disabled_secrets(state, project_id),
    ))
}

#[tauri::command]
pub fn set_secret(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
    value: String,
) -> CmdResult<SecretListView> {
    set_secret_impl(&state, &project_id, &name, &value)
}

pub fn delete_secret_impl(
    state: &AppState,
    project_id: &str,
    name: &str,
) -> CmdResult<SecretListView> {
    {
        let store = store(state);
        let project = store.project(project_id).map_err(fail)?;
        store.append_audit(&project.id, &format!("REMOVE secret {name}"));
        store.save().map_err(fail)?;
    }

    let secrets = open_secrets(state, project_id).ok_or_else(|| {
        "Deepsand could not open the encryption key for your secrets, so nothing was removed."
            .to_string()
    })?;
    secrets.remove(name).map_err(fail)?;

    let restart_needed = state
        .sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(project_id);
    Ok(secret_view_list(
        &secrets,
        project_id,
        restart_needed,
        &disabled_secrets(state, project_id),
    ))
}

#[tauri::command]
pub fn delete_secret(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
) -> CmdResult<SecretListView> {
    delete_secret_impl(&state, &project_id, &name)
}

/* ------------------------------------------------------------------------- */
/* Starting with the computer                                                */
/* ------------------------------------------------------------------------- */

/// The argument that tells a background launch apart from a normal one.
///
/// The operating system starts the same binary either way: "in the background" is this one word
/// rather than a second program.
pub const BACKGROUND_ARG: &str = "--minimized";

/// Whether this process was started by the operating system in the background.
pub fn started_in_background() -> bool {
    std::env::args().any(|arg| arg == BACKGROUND_ARG)
}

/// The binary to register, which is this executable, and how it should start.
fn autostart_entry(mode: StartupMode) -> Result<auto_launch::AutoLaunch, String> {
    let exe = std::env::current_exe()
        .map_err(|err| format!("could not locate the Deepsand binary: {err}"))?;
    let mut builder = auto_launch::AutoLaunchBuilder::new();
    builder
        .set_app_name("Deepsand")
        .set_app_path(&exe.to_string_lossy())
        // macOS has no equivalent of a Run key, so this is ignored elsewhere.
        .set_use_launch_agent(true);
    if mode.starts_hidden() {
        // The app shows its window unless it is told not to, so `Background` is the same binary
        // with one argument rather than a second way of running.
        builder.set_args(&[BACKGROUND_ARG]);
    }
    builder
        .build()
        .map_err(|err| format!("could not prepare the autostart entry: {err}"))
}

/// The startup mode, as the operating system and the settings file agree on it.
///
/// The operating system is the truth for *whether* there is an entry -- an operator who removes
/// it by hand should see that rather than being contradicted -- and the settings file is the
/// truth for *how* it starts, which the OS cannot express beyond the argument it was given.
pub fn startup_mode_impl(state: &AppState) -> CmdResult<String> {
    let entry = autostart_entry(StartupMode::Foreground)?;
    let enabled = entry
        .is_enabled()
        .map_err(|err| format!("could not read the autostart state: {err}"))?;
    if !enabled {
        return Ok(StartupMode::Off.as_str().to_string());
    }
    let stored = store(state).settings().startup;
    // An entry that exists while the setting says off was written by something else, or before
    // there was a mode to store: showing it as foreground is what it will actually do.
    let mode = if stored.is_on() {
        stored
    } else {
        StartupMode::Foreground
    };
    Ok(mode.as_str().to_string())
}

pub fn set_startup_mode_impl(state: &AppState, mode: StartupMode) -> CmdResult<String> {
    // Cleared first, always: an entry already there carries the arguments of the mode it was
    // made for, and enabling over it would keep them -- which is how "start hidden" would
    // outlive being turned off.
    autostart_entry(StartupMode::Off)?
        .disable()
        .map_err(|err| format!("could not remove the old startup entry ({err})"))?;
    if mode.is_on() {
        autostart_entry(mode)?.enable().map_err(|err| {
            format!(
                "could not add Deepsand to your startup items ({err}). On Linux this needs a \
                 desktop session with a writable autostart directory."
            )
        })?;
    }

    // Only stored once the machine has accepted it, so the setting and the machine agree.
    {
        let mut store = store(state);
        store.settings_mut().startup = mode;
        store.save().map_err(fail)?;
    }
    Ok(mode.as_str().to_string())
}

#[tauri::command]
pub fn get_startup_mode(state: State<'_, AppState>) -> CmdResult<String> {
    startup_mode_impl(&state)
}

#[tauri::command]
pub fn set_startup_mode(state: State<'_, AppState>, mode: String) -> CmdResult<String> {
    let mode =
        StartupMode::from_str(&mode).ok_or_else(|| format!("unknown startup mode {mode:?}"))?;
    set_startup_mode_impl(&state, mode)
}

/// Whether closing the window hides Deepsand instead of stopping it.
pub fn closes_to_tray(state: &AppState) -> bool {
    store(state).settings().close_to_tray
}

/// Set that, and put the tray icon where it is now needed -- or take it away.
#[tauri::command]
pub fn set_close_to_tray(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> CmdResult<bool> {
    {
        let mut store = store(state.inner());
        store.settings_mut().close_to_tray = enabled;
        store.save().map_err(fail)?;
    }
    crate::tray::set_visible(&app, enabled);
    Ok(enabled)
}

/// Exit the application completely, even when closing the window would normally hide it.
///
/// This is the power menu's "Quit to Desktop". It removes the tray icon first and then goes
/// through Tauri's normal exit path, so `shutdown_cleanup` still stops the sandboxes and the
/// window does not leave a tray icon or a taskbar entry behind.
#[tauri::command]
pub fn quit_to_desktop(app: tauri::AppHandle) -> CmdResult<()> {
    note_explicit_quit(app.state::<AppState>().inner());
    tracing::info!("quitting to desktop from the window");
    crate::tray::remove(&app);
    app.exit(0);
    Ok(())
}

/// Remember that this exit is an explicit quit, so `shutdown_cleanup` may stop Docker Desktop.
///
/// The setting is read once, here, while the store is certainly available. A disabled setting
/// leaves the request unset, and that is the whole of the "off" behaviour: nothing later in the
/// shutdown path asks why the process is going away. An update restart never calls this, which
/// is what keeps a new binary from costing a Docker Desktop stop and start.
pub fn note_explicit_quit(state: &AppState) {
    if store(state).settings().stop_docker_on_quit {
        state.request_quit_docker();
    } else {
        tracing::info!("Docker Desktop will be left running; quitting it is turned off");
    }
}

/// Hide the window but leave Deepsand running, reachable through the tray icon.
///
/// This is the power menu's one-off hide, not the persisted `close_to_tray` setting: the
/// operator asked for this once. The icon is installed **before** the window is hidden,
/// because a successful hide with a failed icon is exactly the state this app refuses to
/// create -- a window that can vanish with no way back. `tray::install` is idempotent, so
/// using it repeatedly while the setting is off is harmless, and the ordinary exit path
/// still removes it.
#[tauri::command]
pub fn minimize_to_tray(app: tauri::AppHandle) -> CmdResult<()> {
    crate::tray::install(&app).map_err(fail)?;
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "the main window is not available".to_string())?;
    window.hide().map_err(fail)?;
    tracing::info!("the window was hidden from the power menu; the tray icon is the way back");
    Ok(())
}

/// Ask the registries now, whatever the cadence says.
///
/// This is the button in Settings: the operator asking rather than the app deciding, so it works
/// whether or not the automatic checks are turned on.
#[tauri::command]
pub fn check_tool_updates_now(app: tauri::AppHandle) -> CmdResult<Vec<String>> {
    Ok(crate::tool_updates::check(app, true))
}

#[tauri::command]
pub fn host_config_summary() -> CmdResult<std::collections::BTreeMap<String, String>> {
    Ok(credentials::describe_host_config(&credentials::read_host_config()))
}

#[tauri::command]
pub async fn build_runtime_image(
    app: AppHandle,
    project_id: Option<String>,
    build_tools: Option<bool>,
) -> CmdResult<()> {
    // Async: a build takes minutes, and a sync command runs on the main thread -- one Build click
    // used to freeze the entire window for the whole build.
    //
    // The release pin, resolved before the build starts on its thread: it is the version the
    // image records in its label, and the one the next start compares against.
    let cli_version = crate::cli_refresh::pinned_version();
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        build_runtime_image_impl(&handle, &state, project_id, build_tools, false, cli_version)
    })
    .await
    .map_err(|err| format!("the build could not be started: {err}"))?
}

/// Build the runtime image for a project's tool selection.
///
/// The tag and the build arguments both come from `deepsand_core::tools`, so the
/// image that is produced is the one the plan will ask for. Building a different tag
/// than the plan expects is the kind of mismatch that only shows up as "it says the
/// image is missing" much later.
pub fn build_runtime_image_impl(
    app: &AppHandle,
    state: &AppState,
    project_id: Option<String>,
    build_tools: Option<bool>,
    // Build with no tools selected at all. This is the image a sandbox can start on immediately:
    // the runtime and the DeepCode CLI, but none of the tools being compiled. `Some(&[])` is a
    // meaningful selection rather than a missing one, and it hashes to its own tag, so this is a
    // different image from the one the project will end up with.
    no_tools: bool,
    // The DeepCode CLI version this build should install. Normally `Some` from the release pin.
    // `None` means "use the pin"; there is no `latest` fallback, because a build that silently
    // followed the registry is the incompatibility the pin exists to prevent. A missing pin is
    // an error, not a thinner image.
    cli_version: Option<String>,
) -> CmdResult<()> {

    let docker = state.docker().map_err(fail)?;
    // The packages are part of the image exactly as the tools are: they move the tag and they
    // join the image's one `apt-get install`. `no_tools` is the minimal runway image, so it
    // carries neither the tools nor the extra packages this project was granted.
    let (selection, packages) = if no_tools {
        (Some(Vec::new()), Vec::new())
    } else {
        match &project_id {
            Some(id) => {
                let guard = store(&state);
                let project = guard.project(id).map_err(fail)?.clone();
                (
                    Some(project.effective_tools(guard.settings())),
                    deepsand_core::packages::normalise(&project.packages),
                )
            }
            // No project named: build the defaults, which is what a first-run build is.
            None => (None, Vec::new()),
        }
    };
    let image = container_settings::settings_for_project(
        store(&state).settings(),
        selection.as_deref(),
        &packages,
    )
    .image;

    let plan = deepsand_core::tools::install_plan(selection.as_deref());

    // One `apt-get install` list, because that is where apt can run: as root, during the
    // build. A package the project asked for is not different from one a tool needs, except
    // that it is also recorded in the image's own `deepsand.packages` label. The merge lives
    // in the core so it is the same list wherever a plan is read.
    let apt_packages = deepsand_core::packages::with_tool_packages(&plan.apt, &packages);

    /// Join for the Dockerfile, which splits on commas.
    fn csv(values: &[String]) -> String {
        values.join(",")
    }

    // The pin is the cache key: the DeepCode layer is keyed by the version itself, so it is
    // reused when the build is for another reason (a tool change) and the CLI has not moved.
    // There is no timestamp fallback and no `latest`; a build without a version is a broken
    // checkout, and saying so here is cheaper than discovering it in a sandbox.
    let cli_arg = cli_version
        .or_else(deepsand_core::cli::pinned_version)
        .ok_or_else(|| {
            "no DeepCode CLI version is pinned: runtime/deepcode-version.txt is missing, empty \
             or names a channel. Run `npm run pin:deepcode` and commit the result."
                .to_string()
        })?;
    let cli_refresh = "pinned".to_string();

    let build_args: Vec<(&str, String)> = vec![
        ("INSTALL_TOOLS", deepsand_core::tools::build_argument(selection.as_deref())),
        ("APT_PACKAGES", csv(&apt_packages)),
        // The project's own packages, for the image's `deepsand.packages` label. Separate
        // from APT_PACKAGES because that list also carries what the tools need, and the
        // sandbox's answer to "did the operator grant me graphviz" should not be a list of
        // every package a selected tool dragged in.
        ("PROJECT_PACKAGES", csv(&packages)),
        ("NPM_GLOBALS", csv(&plan.npm)),
        ("CARGO_INSTALLS", csv(&plan.cargo)),
        ("WITH_NODE_REPO", u8::from(plan.node_repo).to_string()),
        ("WITH_RUSTUP", u8::from(plan.rustup).to_string()),
        ("WITH_GO", u8::from(plan.go).to_string()),
        ("WITH_BREW", u8::from(plan.brew).to_string()),
        ("WITH_NIX", u8::from(plan.nix).to_string()),
        (
            "INSTALL_BUILD_TOOLS",
            u8::from(build_tools.unwrap_or(false)).to_string(),
        ),
        // `pinned` when a version was resolved, so the layer is keyed by that version alone and
        // survives a build for another reason; a timestamp when it was not, because an
        // unpinned `@latest` install cannot otherwise be told from the cached one.
        ("DEEPCODE_REFRESH", cli_refresh),
        // The version the host resolved from npm, and the one the image records in its
        // `deepsand.deepcode.version` label. Pinning it is what lets the next start compare
        // label against registry instead of guessing, and it makes the install reproducible
        // from the build log. `latest` when nothing could be resolved, which the label
        // normalises to "unknown".
        ("DEEPCODE_CLI_VERSION", cli_arg),
    ];

    let context = runtime_context_dir().ok_or_else(|| {
        "the runtime/ directory (Dockerfile and entrypoint) could not be found. Set DEEPSAND_RUNTIME_DIR to its \
         location."
            .to_string()
    })?;

    // The log goes to a file as well as to the window. The window's copy dies with the
    // window, which is exactly when somebody wants to read it.
    let log_path = store(&state).data_dir().join("build.log");
    // Owned, because the build runs on a thread that cannot borrow the state.
    let data_dir = store(&state).data_dir().to_path_buf();

    // One build per image, enforced here because everything that builds goes through this
    // function: the Activity tab's button, and a Run whose image is missing. Two builds of
    // one image share a tag and one build log file, and the log from a real failure has two
    // copies of the same RPC error in it at different offsets -- the second copy is the
    // second writer, with a gap of NULs where it skipped ahead.
    //
    // A caller that arrives second *waits* rather than failing: it is usually a Run, and its
    // image is being built right now by the build the operator started a moment earlier.
    if !begin_build(state, &image) {
        let line = format!(
            "a build of {image} is already running; waiting for it instead of starting another"
        );
        let _ = app.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
        // Half an hour: a tooled image with a Rust CLI in it takes minutes, and a build that
        // has stopped making progress is what the timeout is for.
        if !wait_for_build(state, &image, std::time::Duration::from_secs(1800)) {
            return Err(format!(
                "a build of {image} is already running and has not finished; it may be stuck. \
                 Its output is in the Activity tab."
            ));
        }
        // The build that was running may have failed. Its image either exists now or the
        // caller is about to need one that does not.
        if !state.docker().map_err(fail)?.image_present(&image) {
            return Err(format!(
                "the build of {image} that was already running finished without producing the \
                 image. Its output is in the Activity tab."
            ));
        }
        return Ok(());
    }

    let app_handle = AppHandle::clone(app);
    std::thread::spawn(move || {
        let app_for_log = AppHandle::clone(&app_handle);
        let image_for_event = image.clone();

        // One build at a time, across every image, and taken *before* the log is opened: the
        // log is one file for every image, so a second build that opened it first would truncate
        // the output of the build still running. Two images' worth of apt/npm/cargo is also the
        // memory peak that takes a three-gigabyte Docker Desktop VM down with it, and an engine
        // that dies mid-build is indistinguishable from "Docker Desktop keeps crashing".
        //
        // The per-image claim above is a different rule: it stops two writers of one image, not
        // two images at once. A build that has to wait says so, in its own log, rather than
        // looking stuck.
        let (_build_gate, waited_for_other_build) =
            deepsand_core::docker::BUILD_GATE.acquire();

        // Truncated per build: the previous build's output is not context, it is noise. The
        // header names the build, so a log that was cut short is still identifiable, and
        // every line is flushed: the log's whole job is to survive the failure it describes.
        let log = std::sync::Mutex::new(open_build_log(&log_path, &image, &build_args));

        // `flush` on a `File` is a no-op -- the bytes are already with the OS -- so the only
        // thing that makes this durable is the sync before the outcome is announced, below.
        let write = |line: &str| {
            if let Ok(mut guard) = log.lock() {
                if let Some(file) = guard.as_mut() {
                    use std::io::Write as _;
                    let _ = writeln!(file, "{line}");
                }
            }
        };
        if waited_for_other_build {
            let line = "another image was building; this build waited for it to finish, so only \
                        one build runs at a time and the Docker Desktop VM carries one at once";
            write(line);
            let _ = app_for_log.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
        }
        if log.lock().map(|guard| guard.is_none()).unwrap_or(false) {
            let _ = app_for_log.emit(
                events::BUILD_LOG,
                serde_json::json!({
                    "line": format!(
                        "the build log could not be written to {}; output follows in this window only",
                        log_path.display()
                    )
                }),
            );
        }

        // Before anything is built: the files it is built from are read from disk, and this has
        // been a machine that lost the contents of writes while keeping their sizes. An
        // installed Dockerfile of 18,412 NULs is answered by Docker with `dockerfile parse
        // error on line 1: unknown instruction:`, which names nothing an operator can act on
        // and cannot be fixed by trying again. The bytes this build carries are the repair.
        match deepsand_core::runtime_files::repair(&context) {
            Ok(repaired) if !repaired.is_empty() => {
                let line = format!(
                    "the runtime files in {} were damaged -- the size of a write survived, its \
                     contents did not -- and have been repaired from this build's own copy: {}",
                    context.display(),
                    repaired.join(", ")
                );
                write(&line);
                tracing::warn!("{line}");
                let _ = app_for_log.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
            }
            Ok(_) => {}
            Err(err) => {
                let detail = format!(
                    "{err}\n\nThe files the image is built from are unreadable and could not be \
                     repaired from this build's own copy. Reinstalling Deepsand replaces them."
                );
                write(&detail);
                let state = tauri::Manager::state::<AppState>(&app_handle);
                end_build(&state, &image);
                let _ = app_handle.emit(
                    events::BUILD_DONE,
                    serde_json::json!({ "ok": false, "detail": detail }),
                );
                return;
            }
        }

        // A build that dies because the daemon went away is retried once, after the daemon
        // comes back. The layer cache survives it, so the second attempt resumes rather than
        // starting over -- and the alternative is an operator reading an RPC error and
        // clicking the button again, which is what this failure used to cost.
        let mut attempt = 0;
        // Filled by the loop below and read after it: the tools are copied into this directory
        // once the outcome is known.
        // Bound outside the retry loop below, which always assigns it before anything reads
        // it: the initial value exists only because it has to be bound out here.
        #[allow(unused_assignments)]
        let mut tool_cache = std::path::PathBuf::new();
        let result = loop {
            attempt += 1;
            // The tools cache for this build. The key covers the platform, the selection and a
    // fingerprint of the install steps; freshness covers the one thing a key cannot see, which
    // is time passing. An entry that is stale is emptied rather than deleted: the directory is
    // the build context, so it has to exist either way.
    tool_cache = {
        let arch = docker.server_platform().unwrap_or_default();
        let selection: Vec<String> = plan
            .apt
            .iter()
            .chain(plan.npm.iter())
            .chain(plan.cargo.iter())
            .cloned()
            .collect();
        let fingerprint = std::fs::read_to_string(context.join("Dockerfile"))
            .map(|dockerfile| deepsand_core::toolcache::tools_layer_fingerprint(&dockerfile))
            .unwrap_or_default();
        let key = deepsand_core::toolcache::cache_key(&arch, &selection, &fingerprint);
        // One call, because the age rule and the emptying are the same rule: the version in the
        // caller logged it and moved on, and the stale entry was copied in anyway.
        let dir = deepsand_core::toolcache::prepare_entry(&data_dir, &key, deepsand_core::now_ms());
        if !dir.join(deepsand_core::toolcache::FILLED_MARKER).exists() {
            tracing::debug!("no tools cache for this key yet; this build installs and fills one");
        }
        dir
    };

    let outcome = docker.build(&context, &image, &build_args, &tool_cache, |line| {
                write(&line);
                let _ = app_for_log.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
                // Emitted only when the line reports a step, so the bar moves on real
                // progress and an idle build does not look stalled at 0%.
                if let Some((step, total)) = deepsand_core::docker::parse_build_step(&line) {
                    let _ = app_for_log.emit(
                        events::BUILD_PROGRESS,
                        serde_json::json!({
                            "image": image_for_event,
                            "step": step,
                            "total": total,
                        }),
                    );
                }
            });
            match outcome {
                Err(err)
                    if attempt == 1
                        && !deepsand_core::docker::is_our_own_stop(&err.to_string())
                        && deepsand_core::docker::is_daemon_interruption(&err.to_string()) =>
                {
                    let line = "the Docker daemon stopped answering during the build. That is not \
                                the Dockerfile's doing and the layer cache survives it, so this is \
                                being retried once after the daemon comes back.";
                    write(line);
                    let _ = app_for_log.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
                    if wait_for_daemon(&docker, std::time::Duration::from_secs(180), &write) {
                        let line = "the daemon is answering again; retrying the build";
                        write(line);
                        let _ =
                            app_for_log.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
                        continue;
                    }
                    break Err(format!(
                        "{err}\n\nThe Docker daemon stopped answering mid-build and did not come \
                         back within three minutes. Nothing is wrong with the image or the \
                         project: start Docker again and build once more."
                    ));
                }
                other => break other.map_err(|err| err.to_string()),
            }
        };

        // The tools cache, decided by the outcome.
        //
        // Filled only from a build that actually produced the tools, and emptied only when a
        // build *used* it and failed for a reason that is about the build rather than about
        // Docker -- a daemon that went away is neither the cache's fault nor the build's, and
        // emptying on one of those would throw away minutes of compiling for nothing.
        match &result {
            Ok(()) => {
                // A Run waiting for this build resumes as soon as the image exists, while this
                // thread still has to fill the tools cache. Filling it starts another container
                // with a host bind mount; on Docker Desktop that raced the Run's mount probe
                // (`docker create` + `docker cp`) and wedged the file-sharing layer: the probe
                // timed out at 15s and the fill at 120s on the first Run after a build. Let the
                // in-flight start finish its probe and sandbox creation first. Bounded, and a
                // background build with no start waiting fills immediately.
                let state = tauri::Manager::state::<AppState>(&app_handle);
                if state.any_starting() {
                    let line = "deepsand: the tools cache will be filled after the sandbox finishes starting";
                    write(line);
                    let _ = app_handle.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(180);
                    while state.any_starting() && std::time::Instant::now() < deadline {
                        std::thread::sleep(std::time::Duration::from_millis(200));
                    }
                }
                let line = if fill_tool_cache(&docker, &image, &tool_cache) {
                    "deepsand: the tools cache was filled from this build"
                } else {
                    "deepsand: could not fill the tools cache; the next build installs again"
                };
                write(line);
                let _ = app_handle.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
            }
            Err(err) => {
                let used = tool_cache
                    .join(deepsand_core::toolcache::FILLED_MARKER)
                    .exists();
                if used
                    && !deepsand_core::docker::is_daemon_interruption(err)
                    && !deepsand_core::docker::is_our_own_stop(err)
                {
                    empty_tool_cache(&tool_cache);
                    let line = "deepsand: the build failed while using cached tools, so the cache \
                                was emptied and the next build installs them again";
                    write(line);
                    let _ =
                        app_handle.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
                }
            }
        }

        // Sandboxes that started before their tools existed: copy them in now. Only on success,
        // and only into a session that is still running -- a project stopped since gets the tools
        // from the image the next time it starts.
        if result.is_ok() {
            let waiting: Vec<String> = {
                let state = tauri::Manager::state::<AppState>(&app_handle);
                let mut queue = state.tools_arriving.lock().unwrap_or_else(|p| p.into_inner());
                queue.remove(&image).unwrap_or_default()
            };
            for project_id in waiting {
                let state = tauri::Manager::state::<AppState>(&app_handle);
                let container = state
                    .sessions
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .get(&project_id)
                    .map(|live| live.container_name.clone());
                let Some(container) = container else {
                    continue;
                };
                let copied = docker
                    .copy_into_container(&container, &tool_cache.join("bin"), "/usr/local/bin")
                    .and_then(|_| {
                        docker.copy_into_container(
                            &container,
                            &tool_cache.join("node_modules"),
                            "/usr/local/lib/node_modules",
                        )
                    })
                    .is_ok();
                let line = if copied {
                    "deepsand: the tools finished building and were copied into the running sandbox"
                } else {
                    "deepsand: the tools finished building but could not be copied in; restart the project to pick them up"
                };
                write(line);
                let _ = app_handle.emit(events::BUILD_LOG, serde_json::json!({ "line": line }));
                if copied {
                    let _ = app_handle.emit(
                        events::TOOLS_ARRIVED,
                        serde_json::json!({ "projectId": project_id, "image": image }),
                    );
                }
            }
        }

        // The image is no longer being built, whatever happened.
        let state = tauri::Manager::state::<AppState>(&app_handle);
        end_build(&state, &image);

        // A build that succeeded has just superseded the image for its tool selection. Sweeping
        // here, rather than waiting for the next launch, is what keeps a session that iterates
        // on `runtime/` from collecting a three-gigabyte image per edit: the startup sweep sees
        // nothing while the app stays open. Best effort -- the build's outcome is already
        // decided, and a Docker that will not answer is not the build's problem.
        if result.is_ok() {
            match prune_images_impl(&state) {
                Ok(report) if !report.removed.is_empty() => tracing::info!(
                    removed = report.removed.len(),
                    kept = report.kept(),
                    "removed runtime images no project would run"
                ),
                Ok(_) => {}
                Err(error) => {
                    tracing::debug!(%error, "could not check for unused runtime images after a build")
                }
            }
        }

        // Pushed to disk before the outcome is announced. The log's whole job is to be read
        // after a failure -- including a failure that takes the machine with it -- and up to
        // this point it has only reached the OS's cache.
        if let Ok(guard) = log.lock() {
            if let Some(file) = guard.as_ref() {
                let _ = file.sync_data();
            }
        }
        let _ = app_handle.emit(
            events::BUILD_DONE,
            match result {
                Ok(()) => serde_json::json!({ "ok": true, "image": image }),
                Err(err) => serde_json::json!({
                    "ok": false,
                    "detail": format!("{err}{}", log_note(&log_path, &log)),
                }),
            },
        );
    });

    let _ = build_tools;
    Ok(())
}

/// Copy the tools an image has just built into the cache for its key.
///
/// A container made from the image itself, with the cache directory mounted, so what lands in
/// the cache is exactly what that image has -- the property that keeps the cache honest. Filling
/// it from a parallel install would be faster and would eventually disagree with the image.
///
/// Returns whether it worked. A failure here costs the next build its speed; it never touches
/// the build that has just succeeded, which is why the caller only writes a line about it.
fn fill_tool_cache(
    docker: &deepsand_core::docker::Docker,
    image: &str,
    dir: &std::path::Path,
) -> bool {
    // The script lives in `toolcache` so its two load-bearing rules -- dereference every copy,
    // and leave the base Node runtime out -- are covered by a test that does not need Docker.
    let script = deepsand_core::toolcache::FILL_SCRIPT;
    let args: Vec<String> = [
        "run",
        "--rm",
        "-v",
        &format!("{}:/cache", dir.display()),
        "--entrypoint",
        "/bin/sh",
        image,
        "-c",
        script,
    ]
    .iter()
    .map(|part| part.to_string())
    .collect();
    if let Err(err) = docker.run(&args) {
        tracing::warn!(%err, "could not fill the tools cache");
        return false;
    }
    // The marker is written by the app, not the container: the rule that reads it runs on the
    // host's clock, and one clock is enough.
    deepsand_core::toolcache::mark_filled(dir, deepsand_core::now_ms()).is_ok()
}

/// Whether the operator wants Deepsand asking the registries about cached tools.
pub fn tool_updates_enabled(state: &AppState) -> bool {
    store(state).settings().check_tool_updates
}

/// Where cache entries live, for the check that reads them.
pub fn tool_cache_root(state: &AppState) -> std::path::PathBuf {
    store(state).data_dir().join("buildcache")
}

/// The app's data directory, owned.
///
/// For callers that need it across an `await`: a guard borrowed from a `State` cannot be held
/// there, and this is the cheapest way to say "this value, not that borrow".
pub fn data_dir_of(state: &AppState) -> std::path::PathBuf {
    store(state).data_dir().to_path_buf()
}

/// Empty a cache entry, keeping the directory the build context points at.
///
/// The rule itself lives in `toolcache::clear_entry`, next to the age limit that calls it; this
/// is the name the app's own paths use.
pub(crate) fn empty_tool_cache(dir: &std::path::Path) {
    deepsand_core::toolcache::clear_entry(dir);
}

/// Claim an image for building. False means somebody else has it.
fn begin_build(state: &AppState, image: &str) -> bool {
    state
        .building
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(image.to_string())
}

/// Release an image, whatever the build did.
fn end_build(state: &AppState, image: &str) {
    state
        .building
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .remove(image);
}

/// Wait for a build that is already running to release its image.
///
/// Returns false if it is still running when the budget runs out, which is the only honest
/// thing to say about a build that has stopped reporting progress.
fn wait_for_build(state: &AppState, image: &str, budget: std::time::Duration) -> bool {
    let started = std::time::Instant::now();
    loop {
        let busy = state
            .building
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains(image);
        if !busy {
            return true;
        }
        if started.elapsed() >= budget {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

/// Start a build log, with a header naming the build it belongs to.
///
/// The header is not decoration: without it, a log that was truncated by a crash or filled
/// by a second writer cannot be told from one that simply ends, and this file has been both.
fn open_build_log(
    path: &Path,
    image: &str,
    build_args: &[(&str, String)],
) -> Option<std::fs::File> {
    use std::io::Write as _;

    let mut file = std::fs::File::create(path).ok()?;
    let _ = writeln!(file, "Deepsand runtime image build");
    let _ = writeln!(file, "  started (epoch ms): {}", deepsand_core::now_ms());
    let _ = writeln!(file, "  image             : {image}");
    for (key, value) in build_args {
        let _ = writeln!(file, "  {key}={value}");
    }
    let _ = writeln!(file, "--- docker build output ---");
    let _ = file.flush();
    Some(file)
}

/// What to append to a failure about the log file: only promise a log that exists.
fn log_note(path: &Path, log: &std::sync::Mutex<Option<std::fs::File>>) -> String {
    match log.lock() {
        Ok(guard) if guard.is_some() => format!("\n\nThe full build log is {}.", path.display()),
        _ => format!(
            "\n\n(The build log at {} could not be written; the output is above.)",
            path.display()
        ),
    }
}

/// Wait for the Docker daemon to answer again, up to `budget`.
///
/// One `docker version` per attempt rather than a full probe: this is a liveness question,
/// and a probe is three CLI invocations.
fn wait_for_daemon(
    docker: &deepsand_core::docker::Docker,
    budget: std::time::Duration,
    note: &impl Fn(&str),
) -> bool {
    let started = std::time::Instant::now();
    let mut announced = false;
    loop {
        let args = vec![
            "version".to_string(),
            "--format".to_string(),
            "{{.Server.Version}}".to_string(),
        ];
        if docker.try_run(&args).is_some_and(|out| !out.is_empty()) {
            return true;
        }
        if started.elapsed() >= budget {
            return false;
        }
        if !announced {
            note("waiting for the Docker daemon to come back…");
            announced = true;
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}

/// Locate the `runtime/` directory (Dockerfile, entrypoint, MCP bridge).
///
/// The packaged installer ships it as a bundle resource, which lands next to the
/// executable; a `cargo run`/`tauri dev` session finds it in the source tree. The
/// `_up_` variants cover Tauri's escaping convention for resources sourced from
/// outside `src-tauri/`.
/// Locate the `runtime/` directory (Dockerfile, entrypoint, MCP bridge, seccomp profile).
///
/// Delegates to the core so this, the profile resolver and the headless CLI cannot
/// disagree about which tree the runtime lives in.
fn runtime_context_dir() -> Option<PathBuf> {
    deepsand_core::seccomp::runtime_dir()
}

/// Count Docker Desktop's configured host shares and the stale ones, for Settings.
///
/// `None` means this platform has no Docker Desktop share list (or it cannot be read), so the
/// Settings section hides itself rather than offering a button that cannot work.
#[tauri::command]
pub fn docker_share_report() -> CmdResult<Option<DockerShareReportView>> {
    match deepsand_core::docker_shares::read() {
        Ok(report) => Ok(Some(DockerShareReportView {
            configured: report.configured_count(),
            existing: report.existing_count(),
            missing: report.missing_count(),
        })),
        Err(err) => {
            tracing::warn!(%err, "Docker share report unavailable");
            Ok(None)
        }
    }
}

/// Remove stale Docker Desktop shares from Settings.
///
/// `confirmed` is the operator's second click, after the warning that this stops Docker Desktop
/// and ends every container. The orchestration is shared with `deepsandctl docker-shares
/// --prune`, and the settings file is backed up before it is rewritten. Desktop-only, and absent
/// from the remote command table for the same reason as the Docker restart.
#[tauri::command]
pub async fn prune_docker_shares(
    app: AppHandle,
    confirmed: bool,
) -> CmdResult<DockerSharePruneView> {
    if !confirmed {
        return Err(
            "pruning Docker Desktop shares stops Docker Desktop and ends every container, so it has to be confirmed by the operator"
                .to_string(),
        );
    }

    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        prune_docker_shares_impl(&state)
    })
    .await
    .map_err(|err| format!("the Docker share prune could not be completed: {err}"))?
}

pub fn prune_docker_shares_impl(state: &AppState) -> CmdResult<DockerSharePruneView> {
    let report = deepsand_core::docker_shares::read().map_err(fail)?;
    if report.missing_count() == 0 {
        return Ok(DockerSharePruneView {
            removed: 0,
            kept: report.existing_count(),
            backup: String::new(),
        });
    }

    let docker = state.docker().map_err(fail)?;
    match deepsand_core::docker_shares::prune_with_desktop(&docker) {
        Ok(Some(outcome)) => {
            state
                .runtime_wedged
                .store(false, std::sync::atomic::Ordering::SeqCst);
            Ok(DockerSharePruneView {
                removed: outcome.removed.len(),
                kept: outcome.kept,
                backup: outcome.backup.display().to_string(),
            })
        }
        Ok(None) => Ok(DockerSharePruneView {
            removed: 0,
            kept: report.existing_count(),
            backup: String::new(),
        }),
        Err(err) => Err(fail(err)),
    }
}

/// Restart Docker's engine, including the WSL2 distro it runs in on Windows, and wait
/// until a container can actually start again.
///
/// This is the operator's explicit action, never automatic: it stops every container on the
/// machine, including every other project's sandbox. `confirmed` is their click, passed as a
/// parameter rather than assumed, so a stray call cannot do it. Like the updater it is absent
/// from `remote.rs`, because a remote client must not be able to end containers on the host
/// it reached.
#[tauri::command]
pub async fn restart_docker_runtime(
    app: AppHandle,
    confirmed: bool,
) -> CmdResult<()> {
    if !confirmed {
        return Err(
            "restarting Docker Desktop ends every container on this machine, so it has to be \
             confirmed by the operator"
                .to_string(),
        );
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        restart_docker_runtime_impl(&state)
    })
    .await
    .map_err(|err| format!("the restart could not be completed: {err}"))?
}

pub fn restart_docker_runtime_impl(state: &AppState) -> CmdResult<()> {
    let docker = state.docker().map_err(fail)?;
    let image = store(&state).settings().image.clone();
    // The operator is asking for this now; the stage two timer must not stop the desktop
    // again while they are still using what it started.
    state.note_user_activity();

    tracing::warn!("restarting Docker Desktop and its engine at the operator's request");
    // Best effort: a step that fails is often one that was already true, so what decides is
    // not the steps but whether a container starts afterwards. Each line is logged either way.
    for line in docker.restart_engine() {
        tracing::info!(step = %line, "engine restart");
    }

    docker
        .await_runtime(&image, deepsand_core::docker::ENGINE_RECOVERY_DEADLINE)
        .map_err(|err| {
            // A restart that still cannot start a container is the definition of a wedge. Keep
            // the verdict so the window's restart control stays in front of the operator and a
            // plain Run does not spend the whole deadline trying to start a daemon that a start
            // cannot reach.
            state
                .runtime_wedged
                .store(true, std::sync::atomic::Ordering::SeqCst);
            format!(
                "Docker's container runtime did not answer after the restart: {err}. Docker Desktop \
                 can take a minute to come up; if it is still starting, try again in a moment."
            )
        })?;

    state
        .runtime_wedged
        .store(false, std::sync::atomic::Ordering::SeqCst);
    state.clear_idle_docker_stopped();
    state.note_docker_available(true);
    tracing::info!("Docker's container runtime answered again after the restart");
    Ok(())
}

/// Start Docker Desktop when it is not running.
///
/// The sibling of [`restart_docker_runtime`], and deliberately a different plan: a start runs
/// `docker desktop start` and nothing else. It does not stop Docker Desktop or end its WSL
/// distro, because there is nothing to end and an operator who asked to start a machine did
/// not ask for it to be interrupted. `confirmed` is the operator's click, passed rather than
/// assumed; like the restart this is desktop-only and absent from the remote command table.
#[tauri::command]
pub async fn start_docker_runtime(app: AppHandle, confirmed: bool) -> CmdResult<()> {
    if !confirmed {
        return Err(
            "starting Docker Desktop has to be confirmed by the operator".to_string(),
        );
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        start_docker_runtime_impl(&state)
    })
    .await
    .map_err(|err| format!("the start could not be completed: {err}"))?
}

pub fn start_docker_runtime_impl(state: &AppState) -> CmdResult<()> {
    let docker = state.docker().map_err(fail)?;
    let image = store(&state).settings().image.clone();
    // Same rule as a restart: starting is activity, not a reason to stop again.
    state.note_user_activity();

    tracing::warn!("starting Docker Desktop");
    // One bounded step. What decides is not the command's exit status -- `docker desktop
    // start` can be a no-op that reports an already-running Desktop -- but whether a container
    // starts afterwards, so the wait below is the real verification.
    for line in docker.start_engine() {
        tracing::info!(step = %line, "engine start");
    }

    docker
        .await_runtime(&image, deepsand_core::docker::ENGINE_RECOVERY_DEADLINE)
        .map_err(|err| {
            // A start that leaves the engine silent is not the neutral stopped state any more:
            // it is a daemon that was found unwell. Remembering that is what makes the status
            // strip say "the runtime is not answering" and put the restart control in front of
            // the operator, instead of offering another Run that would wait the same deadline.
            state
                .runtime_wedged
                .store(true, std::sync::atomic::Ordering::SeqCst);
            format!(
                "Docker Desktop did not answer after it was started: {err}. Docker Desktop can \
                 take a minute to come up; if it is still starting, try again in a moment."
            )
        })?;

    state
        .runtime_wedged
        .store(false, std::sync::atomic::Ordering::SeqCst);
    state.clear_idle_docker_stopped();
    state.note_docker_available(true);
    tracing::info!("Docker's container runtime answered after the start");
    Ok(())
}

/// Remove managed containers, volumes and networks that no live project owns.
#[tauri::command]
pub async fn cleanup_orphans(app: AppHandle) -> CmdResult<Vec<String>> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        cleanup_orphans_impl(&state)
    })
    .await
    .map_err(|err| format!("orphans could not be cleaned up: {err}"))?
}

/// Everything to do before the process goes away.
///
/// Called from both the window-destroyed handler and `RunEvent::Exit`, so it has to be
/// safe to run twice: every step is idempotent, and every step is best-effort. Failing
/// to clean up must never be the reason the app will not close.
pub fn shutdown_cleanup(state: &AppState) {
    // Set before anything else: a restart that is already sleeping must not wake up and start
    // a container while the app is on its way out.
    state.shutting_down.store(true, Ordering::SeqCst);
    // Anything the polite shutdown could not finish is ended here, before this function
    // returns: the app is about to exit, and on Windows nothing else will. This is what stops a
    // `docker build` that has stopped answering from outliving the app that started it and
    // holding the image tag the next build waits on -- one was found still running an hour and
    // a half later.
    let stopped = deepsand_core::docker::terminate_our_clients();
    if !stopped.is_empty() {
        tracing::warn!(?stopped, "ended docker clients that were still running");
    }

    let project_ids: Vec<String> = {
        let store = store(state);
        store.projects().iter().map(|project| project.id.clone()).collect()
    };
    // Which projects were running, recorded before anything is stopped: this is what the
    // per-project "resume on application start" setting acts on, and this is the last moment that
    // knows. Written for every project, changed or not, because a project stopped by hand this
    // session has to be remembered as stopped.
    {
        let mut store = store(state);
        let mut changed = false;
        for project_id in &project_ids {
            let running = state
                .sessions
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .contains_key(project_id);
            if let Ok(project) = store.project_mut(project_id) {
                if project.was_running != running {
                    project.was_running = running;
                    changed = true;
                }
            }
        }
        if changed {
            if let Err(err) = store.save() {
                tracing::warn!(%err, "could not record which projects were running");
            }
        }
    }

    for project_id in project_ids {
        // Stops the PTY and removes the container by name.
        state.stop_session_internal(&project_id);
    }

    // Never leave an HTTP port open once the window is gone: the window is the only
    // place the operator can see or stop it.
    stop_all_remote_servers(state);

    // Anything still carrying Deepsand's label and this process's owner pid belongs to a
    // session that was lost -- a panic, or a start that failed after the container was created.
    // A container belonging to a live `deepsandctl`, or to an instance whose data directory is
    // elsewhere, is not ours to end here; `cleanup_orphans_impl` asks who owns it.
    if let Ok(removed) = cleanup_orphans_impl(state) {
        if !removed.is_empty() {
            tracing::info!(count = removed.len(), "removed sandbox containers on exit");
        }
    }

    // The explicit quit actions asked for this, and only they set the flag, so an update restart
    // and a close to the tray never reach it. It runs last on purpose: every sandbox is already
    // stopped, so nothing of ours is lost with the Desktop, and the inventory check inside can
    // ask whether anything else is still using it.
    if state.take_quit_docker_request() {
        crate::idle::stop_docker_desktop_for_quit(state);
    }
}

pub fn cleanup_orphans_impl(state: &AppState) -> CmdResult<Vec<String>> {
    // Take the cleanup gate before checking `any_starting`: a start waiting to probe waits
    // for a cleanup already in progress, and a start that already holds the gate makes this
    // check true so nothing is deleted underneath its probe. On exit there is no probe to
    // protect and the shutdown budget is short, so cleanup proceeds without waiting.
    let _gate = if state.is_shutting_down() {
        None
    } else {
        Some(state.cleanup_gate())
    };
    // A start knows which containers it is creating and is running the sharing probe; removing
    // containers underneath it is how Docker Desktop's bind-mount layer wedged here.
    if !state.is_shutting_down() && state.any_starting() {
        tracing::debug!("orphan cleanup skipped: a sandbox start is in flight");
        return Ok(Vec::new());
    }
    let docker = state.docker().map_err(fail)?;
    let live = state.live_container_names();
    let running = crate::owners::running_deepsand_pids();
    let this_pid = std::process::id();
    let image = store(state).settings().image.clone();
    // "Keep" is a name a live session owns, or a container whose owner is still running, or
    // one that predates the owner label and cannot be judged. Passing every known project's
    // container name -- as this once did -- meant a stale container from a project that still
    // exists was never an orphan, however long it had been dead. But treating everything else
    // as residue is what would have deleted a `deepsandctl` sandbox on the next launch.
    Ok(docker.prune_orphans(&image, |container| {
        live.iter().any(|name| name == &container.name)
            || !matches!(
                crate::owners::state_of(container.owner_pid, this_pid, running.as_ref()),
                deepsand_core::docker::OwnerState::ThisProcess
                    | deepsand_core::docker::OwnerState::Gone
            )
    }))
}

/// Say which runtime tree this window resolved, and whether an image built from it is patched.
///
/// An installed Deepsand carries its own `runtime/` beside the executable, so a window that is
/// older than the TUI patches resolves an older tree, hashes it into the image tag, builds an
/// image from stock scripts and starts it. The terminal then scrolls -- that is upstream Ink's
/// fullscreen fallback, the exact thing `patch-deepcode-ink.mjs` replaces -- while every other
/// log line reads normally, and the image tag looks like any other. That happened here: the
/// installed build from before the patches was launched instead of the one from the repository,
/// and nothing said so for fifteen minutes of a scrolling terminal.
///
/// No Docker call: the answer is two files in `bin/` and the two lines of the Dockerfile that
/// run them. The revision is printed beside them because the tag is derived from it, which is
/// how the two runs were told apart.
fn log_runtime_tree() {
    let Some(dir) = deepsand_core::seccomp::runtime_dir() else {
        tracing::warn!(
            "no runtime tree was found, so no image can be built; run from the repository, or \
             reinstall Deepsand"
        );
        return;
    };
    let revision = deepsand_core::seccomp::runtime_revision(&dir);
    let missing = deepsand_core::runtime_files::missing_tui_patches(&dir);
    if missing.is_empty() {
        tracing::info!(
            runtime = %dir.display(),
            %revision,
            "start: the runtime tree carries the TUI patches"
        );
        return;
    }
    tracing::warn!(
        runtime = %dir.display(),
        %revision,
        missing = %missing.join(", "),
        "this window's runtime tree does not apply {}: an image built from it rewrites its whole \
         conversation on every repaint, so the terminal scrolls, and its @-index delays the first \
         frame. This is an installed build older than the patches -- install a current one, or run \
         Deepsand from the repository",
        if missing.len() == 1 { "one TUI patch" } else { "the TUI patches" }
    );
}

/// Remove the runtime images nothing would run and no container uses.
///
/// Every edit under `runtime/` changes the revision in the tag, so each build leaves the
/// previous image behind with nothing able to use it: the app derives a different tag now. The
/// rule for what may go is `deepsand_core::image_gc::plan`; this supplies the two things Docker
/// cannot know -- which tag each project resolves to, and which tags a build is producing right
/// now, because a build's image must never be swept out from under it.
///
/// The store guard is dropped before any Docker call: holding it across the CLI would block
/// every refresh in the window for the seconds this takes, and `store()` is not re-entrant.
pub fn prune_images_impl(state: &AppState) -> CmdResult<deepsand_core::image_gc::Report> {
    let docker = state.docker().map_err(fail)?;
    let (stem, mut wanted) = {
        let store = store(state);
        (
            store.settings().image.clone(),
            deepsand_core::image_gc::tags_in_use(store.settings(), store.projects()),
        )
    };
    for tag in state.building.lock().unwrap_or_else(|p| p.into_inner()).iter() {
        if !wanted.iter().any(|known| known == tag) {
            wanted.push(tag.clone());
        }
    }
    docker
        .prune_images(&stem, &wanted, deepsand_core::image_gc::IMAGE_GRACE_MS)
        .map_err(fail)
}

/// How often the running app asks Docker what Deepsand owns and removes what nothing owns.
///
/// One `docker ps` costs 180-600 ms here, on a blocking thread, so a minute is frequent enough
/// to be invisible to the operator and cheap enough to run for the life of the app.
pub const CONTAINER_SWEEP_PERIOD: Duration = Duration::from_secs(60);

/// Every container Deepsand created, each flagged with why it is abandoned.
///
/// The flag comes from [`deepsand_core::docker::abandonment_reason`], which is where the four
/// protections live: a live session by name, a start in flight for the project, the grace
/// period that covers a container which simply has not registered yet, and an owner that is
/// either this process or provably gone.
fn container_views(state: &AppState) -> CmdResult<Vec<ContainerView>> {
    let docker = state.docker().map_err(fail)?;
    let (image, known, names) = {
        let store = store(state);
        let projects = store.projects();
        (
            store.settings().image.clone(),
            projects.iter().map(|project| project.id.clone()).collect::<Vec<_>>(),
            projects
                .iter()
                .map(|project| (project.id.clone(), project.name.clone()))
                .collect::<HashMap<_, _>>(),
        )
    };
    let live = state.live_container_names();
    let starting = state.starting_projects();
    let running = crate::owners::running_deepsand_pids();
    let this_pid = std::process::id();
    let now = deepsand_core::now_ms();
    let containers = docker.container_inventory(&image).map_err(fail)?;
    Ok(containers
        .into_iter()
        .map(|container| {
            let owner = crate::owners::state_of(container.owner_pid, this_pid, running.as_ref());
            let reason = deepsand_core::docker::abandonment_reason(
                &container,
                owner,
                &live,
                &starting,
                &known,
                now,
                deepsand_core::docker::CONTAINER_GRACE_MS,
            );
            ContainerView {
                project_name: container
                    .project_id
                    .as_ref()
                    .and_then(|id| names.get(id).cloned()),
                // Owned by this process with a session, or owned by another Deepsand
                // process that is still running. Either way it is not one to remove.
                in_use: live.iter().any(|name| name == &container.name)
                    || owner == OwnerState::AliveElsewhere,
                project_id: container.project_id,
                name: container.name,
                image: container.image,
                state: container.state,
                status: container.status,
                created_at_ms: container.created_ms,
                abandoned_reason: reason.map(str::to_string),
            }
        })
        .collect())
}

pub fn list_containers_impl(state: &AppState) -> CmdResult<Vec<ContainerView>> {
    container_views(state)
}

/// Remove the containers the inventory flagged as abandoned.
///
/// This never removes a container a live session owns or one inside the grace period, because
/// the decision is [`container_views`]' and it has already been made there.
pub fn remove_abandoned_containers_impl(state: &AppState) -> CmdResult<Vec<String>> {
    // Serialised against the start path's sharing probe: wait for a cleanup already running,
    // then re-check whether a start owns the gate.
    let _gate = state.cleanup_gate();
    // An in-flight start is using the sharing probe (create + cp + rm through Docker Desktop's
    // bind-mount layer); deleting bind-mounted containers at the same time can wedge it.
    if state.any_starting() {
        tracing::debug!("abandoned-container cleanup skipped: a sandbox start is in flight");
        return Ok(Vec::new());
    }
    let docker = state.docker().map_err(fail)?;
    let mut removed = Vec::new();
    for view in container_views(state)? {
        let Some(reason) = view.abandoned_reason.clone() else {
            continue;
        };
        if !docker.remove_container(&view.name) {
            // A failed removal means the daemon did not answer; trying the next container would
            // just spend another leash. Report nothing removed rather than claiming cleanup.
            tracing::warn!(
                container = %view.name,
                reason = %reason,
                "could not remove an abandoned sandbox container; leaving it for a later sweep"
            );
            break;
        }
        tracing::info!(container = %view.name, reason = %reason, "removed an abandoned sandbox container");
        removed.push(view.name);
    }
    Ok(removed)
}

#[tauri::command]
pub async fn list_containers(app: AppHandle) -> CmdResult<Vec<ContainerView>> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        list_containers_impl(&state)
    })
    .await
    .map_err(|err| format!("the container list could not be read: {err}"))?
}

#[tauri::command]
pub async fn remove_abandoned_containers(app: AppHandle) -> CmdResult<Vec<String>> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = tauri::Manager::state::<AppState>(&handle);
        remove_abandoned_containers_impl(&state)
    })
    .await
    .map_err(|err| format!("abandoned containers could not be removed: {err}"))?
}

#[tauri::command]
pub fn reveal_data_dir(state: State<'_, AppState>) -> CmdResult<String> {
    reveal_data_dir_impl(&state)
}

pub fn reveal_data_dir_impl(state: &AppState) -> CmdResult<String> {

    Ok(store(&state).data_dir().display().to_string())
}

/// Open a project's working directory in the machine's file manager.
///
/// The path is resolved here from the project id, never accepted as an arbitrary string from
/// the window: every path worth opening is already a project's or a grant's, and a view should
/// not be handed a general "open this path on the host" primitive. Desktop-only, like
/// `reveal_data_dir`: a folder window means nothing to a remote client and would open on the
/// wrong machine.
#[tauri::command]
pub fn reveal_project_dir(app: AppHandle, state: State<'_, AppState>, project_id: String) -> CmdResult<()> {
    let path = store(&state).project(&project_id).map_err(fail)?.root_dir.clone();
    open_in_file_manager(&app, &path)
}

/// Whether VS Code's `code` command is on PATH.
///
/// The window asks this before offering the menu item, and asks again whenever the menu opens, so
/// installing VS Code does not require an app restart. Windows installs `code.cmd`, so `where` is
/// the honest check: `Command::new("code")` would not resolve a `.cmd` through CreateProcess.
#[tauri::command]
pub fn code_command_available() -> bool {
    code_command_available_impl()
}

fn code_command_available_impl() -> bool {
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        use std::os::windows::process::CommandExt as _;
        std::process::Command::new("cmd")
            .args(["/C", "where", "code"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("sh")
            .args(["-c", "command -v code"])
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }
}

/// Open a project's working directory in VS Code.
///
/// Like `reveal_project_dir`, the path is resolved from the project id and never accepted from
/// the window: a view is not handed a general "run a host command against this path" primitive.
/// The menu only offers this when `code_command_available` is true, but the command checks again
/// because PATH can change between opening the menu and clicking it. Desktop-only, and absent
/// from the remote command table.
#[tauri::command]
pub fn open_project_in_code(state: State<'_, AppState>, project_id: String) -> CmdResult<()> {
    let path = store(&state).project(&project_id).map_err(fail)?.root_dir.clone();
    open_in_code(&path)
}

fn open_in_code(path: &str) -> CmdResult<()> {
    if !code_command_available_impl() {
        return Err("the `code` command is not on PATH".to_string());
    }

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        use std::os::windows::process::CommandExt as _;
        std::process::Command::new("cmd")
            .args(["/C", "code"])
            .arg(path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|err| format!("could not open {path} in VS Code: {err}"))
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("code")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|err| format!("could not open {path} in VS Code: {err}"))
    }
}

/// Open one shared directory in the machine's file manager.
#[tauri::command]
pub fn reveal_grant_dir(app: AppHandle, state: State<'_, AppState>, project_id: String, grant_id: String) -> CmdResult<()> {
    let grant = store(&state)
        .grants(&project_id)
        .into_iter()
        .find(|grant| grant.id == grant_id)
        .ok_or_else(|| "that shared directory is no longer listed".to_string())?;
    open_in_file_manager(&app, &grant.host_path)
}

/// Open a host directory with whatever the desktop opens folders in.
fn open_in_file_manager(app: &AppHandle, path: &str) -> CmdResult<()> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|err| format!("could not open {} in the file manager: {err}", path))
}

/// Open a catalogue tool's project page in the machine's browser.
///
/// The window passes an id, never a URL. The catalogue is the list of destinations, and a view
/// should not be handed a general "open any URL on the host" primitive -- the same reason
/// `reveal_project_dir` resolves a path from a project id. Desktop-only: a browser window on the
/// host is meaningless to a remote client, so this is absent from the remote command table.
#[tauri::command]
pub fn open_tool_homepage(app: AppHandle, tool_id: String) -> CmdResult<()> {
    let tool = deepsand_core::tools::find(&tool_id)
        .ok_or_else(|| format!("'{tool_id}' is not a tool Deepsand knows about."))?;
    let url = tool
        .homepage()
        .ok_or_else(|| format!("{} does not have a project page.", tool.label))?;
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(format!(
            "{}'s project page is not an http(s) URL.",
            tool.label
        ));
    }
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|err| format!("could not open {url} in the browser: {err}"))
}

#[tauri::command]
pub fn log_ui_event(level: String, message: String) -> CmdResult<()> {
    log_ui_event_impl(&level, &message)
}

/// Write something the window showed the operator into the app's log.
///
/// Error boxes are the app's own account of what went wrong, and they existed only as a toast
/// in the webview: dismissed by a click, gone when the window closed, and impossible to paste
/// into a bug report. This is the one place they become durable, and it takes the text the
/// operator actually saw rather than a re-derivation of it.
///
/// The message is filtered the same way build output is: a log whose purpose is to be read
/// should not be filled by a read that did not happen.
pub fn log_ui_event_impl(level: &str, message: &str) -> CmdResult<()> {
    let message = deepsand_core::docker::sanitize_output_line(message).unwrap_or_default();
    if message.trim().is_empty() {
        return Ok(());
    }
    match level {
        "error" => tracing::error!("[window] {message}"),
        "warn" => tracing::warn!("[window] {message}"),
        _ => tracing::info!("[window] {message}"),
    }
    Ok(())
}

/// Where the app writes what it says about itself, so the window can offer it.
#[tauri::command]
pub fn log_file_path(state: State<'_, AppState>) -> CmdResult<String> {
    log_file_path_impl(&state)
}

pub fn log_file_path_impl(state: &AppState) -> CmdResult<String> {
    Ok(store(&state).data_dir().join("deepsand.log").display().to_string())
}

#[tauri::command]
pub fn startup_error(state: State<'_, AppState>) -> CmdResult<Option<String>> {
    startup_error_impl(&state)
}

pub fn startup_error_impl(state: &AppState) -> CmdResult<Option<String>> {

    Ok(state.startup_error.lock().unwrap().clone())
}

/// Load the store, falling back to a store that has read nothing so the app can still
/// open and explain itself when the saved configuration is unusable.
///
/// The fallback must come from `Store::fallback` and not from a second `Store::load`.
/// A second load finds the damaged file already moved aside, mistakes that for a first
/// run, and writes an empty state over a situation that was still recoverable -- which
/// is exactly how an operator lost five projects while the app showed a notice telling
/// them to re-add those projects.
pub fn load_store() -> (Store, Option<String>) {
    // A developer-facing override, so the window can be driven against a throw-away state
    // directory -- a screenshot run, a UI reproduction -- without reading or writing the
    // operator's real projects. `AppSettings.data_dir` is the operator's own switch and lives
    // *inside* this file, so it cannot bootstrap itself; this can. Deliberately an environment
    // variable rather than a setting: nothing in the UI can reach it.
    let data_dir = std::env::var_os("DEEPSAND_DATA_DIR")
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(Store::default_data_dir);
    match Store::load(data_dir.clone()) {
        Ok(store) if store.recovered_from_salvage().is_some() => {
            let from = store
                .recovered_from_salvage()
                .map(|path| path.display().to_string())
                .unwrap_or_default();
            let notice = format!(
                "Deepsand's saved configuration could not be read, so it was recovered from {from}, \
                 an earlier complete copy of your configuration. Your projects and permissions are \
                 there. Check anything you changed most recently: the recovered copy may predate it."
            );
            (store, Some(notice))
        }
        Ok(store) if store.recovered_from_backup() => {
            let notice = "Deepsand's saved configuration could not be read, so the previous copy was \
                          restored from state.json.bak. Your projects and permissions are there; any \
                          change made after that copy was saved is not. The unreadable file was kept \
                          beside it as state.corrupt-*.json."
                .to_string();
            (store, Some(notice))
        }
        Ok(store) => (store, None),
        // Malformed beyond recovery, or present but not openable. The app still has to
        // open, but it must not write a fresh empty state over the last good copy.
        // `Store::fallback` is what stops that: it refuses to rotate the backup.
        Err(err) => {
            let notice = format!(
                "Deepsand could not read its saved configuration: {err}\n\nNothing has been deleted. \
                 The live file and every copy set aside earlier are still in {}:\n{}\n\nDeepsand has \
                 started with an empty configuration so you can look around, and it will not \
                 overwrite those files or the rolling backup while you do. Report this with the list \
                 above before re-adding anything by hand.",
                data_dir.display(),
                set_aside_list(&data_dir)
            );
            (Store::fallback(data_dir), Some(notice))
        }
    }
}


/// Every state file kept beside the live one, newest first.
///
/// For a notice that has to tell an operator where their data went. Naming the files is
/// the difference between "your projects are gone" and "your projects are in this list";
/// the second one is usually true.
fn set_aside_list(data_dir: &std::path::Path) -> String {
    let mut found: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(data_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    name.starts_with("state.") && name.ends_with(".json")
                })
                .filter_map(|entry| {
                    let modified = entry.metadata().ok()?.modified().ok()?;
                    Some((modified, entry.file_name().to_string_lossy().to_string()))
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    if found.is_empty() {
        return "  (no state files found)".to_string();
    }
    found
        .into_iter()
        .map(|(modified, name)| {
            let stamp = modified
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.as_secs())
                .unwrap_or_default();
            format!("  {name}  (mtime {stamp})")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod wedge_status_tests {
    use super::*;
    use deepsand_core::model::DockerStatus;

    /// The chain the restart button hangs on, from the end that can be tested without a daemon.
    ///
    /// A start that finds the runtime (or the file-sharing layer) unwell records that in
    /// `runtime_wedged` instead of restarting Docker Desktop itself, so the only way the operator
    /// gets a button is if the remembered verdict reaches the window as `available: false` -- with
    /// the sentence that says what to do, and with `desktop` intact, because the window offers
    /// Docker Desktop's restart and nothing else.
    #[test]
    fn a_remembered_wedge_is_what_makes_the_window_offer_the_restart() {
        let healthy = DockerStatus {
            available: true,
            desktop: true,
            server_version: "29.8.2".to_string(),
            ..DockerStatus::default()
        };

        let verdict = status_with_verdict(healthy.clone(), true);
        assert!(!verdict.available, "this is the condition the callout keys on");
        assert!(verdict.desktop, "the button restarts Docker Desktop, and only it");
        assert!(
            !verdict.stopped,
            "a wedge is an unexpected failure, not the neutral stopped state"
        );
        assert_eq!(verdict.detail, WEDGED_DETAIL);
        assert!(
            verdict.detail.contains("Restart Docker Desktop"),
            "and the sentence has to name the action: {}",
            verdict.detail
        );
        assert_eq!(
            verdict.server_version, "29.8.2",
            "the daemon's version is still true, and the status strip shows it"
        );

        // A wedge is an explicit daemon-unwell verdict: it outranks a probe that merely finds
        // no server answer, so the operator gets the restart control rather than the neutral
        // state. With no wedge, the same probe stays neutral and a Run may try to start it.
        let stopped = DockerStatus {
            available: false,
            stopped: true,
            ..DockerStatus::default()
        };
        let stopped_verdict = status_with_verdict(stopped.clone(), true);
        assert!(!stopped_verdict.stopped);
        assert!(stopped_verdict.desktop);
        assert_eq!(stopped_verdict.detail, WEDGED_DETAIL);
        assert!(status_with_verdict(stopped, false).stopped);

        // With no wedge remembered, the daemon's own answer stands: a status function that always
        // said "not answering" would leave the button up for ever.
        let plain = status_with_verdict(healthy, false);
        assert!(plain.available);
        assert_ne!(plain.detail, WEDGED_DETAIL);
    }
}

#[cfg(test)]
mod auto_restart_tests {
    use super::*;

    /// The bound that keeps a sandbox which cannot stay up from being rebuilt for ever.
    ///
    /// One early exit is worth another try -- that is the whole feature -- and a few in a row
    /// are worth riding out. Past the budget, starting again is a loop, not a recovery.
    #[test]
    fn automatic_restart_gives_up_after_a_few_short_lived_sessions() {
        assert!(
            should_auto_restart(0),
            "a first failure is always worth a retry"
        );
        assert!(should_auto_restart(1));
        assert!(
            should_auto_restart(AUTO_RESTART_MAX_EARLY_EXITS),
            "the last retry in the budget is still allowed"
        );
        assert!(
            !should_auto_restart(AUTO_RESTART_MAX_EARLY_EXITS + 1),
            "one past the budget must leave the sandbox stopped"
        );
    }

    /// The budget counts a run of failures, and a session that did real work breaks the run.
    ///
    /// Without the reset, a sandbox that crashed twice last month and once today would be one
    /// failure from being abandoned; with it, only consecutive crashes count.
    #[test]
    fn a_healthy_session_and_an_explicit_start_both_reset_the_budget() {
        let state = AppState::new(
            Store::fallback(std::env::temp_dir().join("deepsand-auto-restart-test")),
            None,
        );

        assert_eq!(state.note_early_exit("project", false), 1);
        assert_eq!(state.note_early_exit("project", false), 2);
        assert_eq!(
            state.note_early_exit("project", true),
            0,
            "a session that stayed up is not part of a crash loop"
        );

        assert_eq!(state.note_early_exit("project", false), 1);
        state.clear_early_exits("project");
        assert_eq!(
            state.note_early_exit("project", false),
            1,
            "an explicit start wipes the verdict"
        );
    }

    /// The skip button and a second Run are answered by the newest start, not by whichever
    /// build happens to finish last.
    ///
    /// A Run that is waiting for a tools build compares this clock before it starts a
    /// container. If it did not, the sandbox the operator skipped would appear minutes later
    /// on top of the one they asked for.
    #[test]
    fn a_newer_start_clock_supersedes_the_older_one() {
        let state = AppState::new(
            Store::fallback(std::env::temp_dir().join("deepsand-start-clock-test")),
            None,
        );

        let first = state.bump_start_epoch("project");
        assert_eq!(state.start_epoch("project"), first);
        let second = state.bump_start_epoch("project");
        assert_ne!(first, second);
        assert_eq!(
            state.start_epoch("project"),
            second,
            "the newest start owns the project"
        );
    }

    /// The wipe command may only name a volume this app created. The host project directory
    /// is a bind mount and must never be mistaken for one.
    #[test]
    fn the_wipe_only_accepts_a_deepsand_state_volume() {
        assert!(is_deepsand_state_volume(
            "deepsand-state-deepsand-development"
        ));
        assert!(!is_deepsand_state_volume("deepsand-state-"));
        assert!(!is_deepsand_state_volume(
            "C:\\Users\\me\\Projects\\Deepsand"
        ));
        assert!(!is_deepsand_state_volume("some-other-volume"));
    }
}

/// The host half of "Don't ask again": a blocked request never reaches the dialog, and the
/// block is part of the list the egress layer enforces.
#[cfg(test)]
mod blocked_request_tests {
    use super::*;
    use deepsand_core::model::{PermissionRequest, Project, RequestKind};

    fn project(blocked_paths: Vec<String>, blocked_hosts: Vec<String>) -> Project {
        let mut project: Project = serde_json::from_str(
            r#"{"id":"p1","name":"n","slug":"s","root_dir":"/w","created_at_ms":0}"#,
        )
        .expect("a minimal project");
        project.blocked_paths = blocked_paths;
        project.blocked_hosts = blocked_hosts;
        project
    }

    fn request(kind: RequestKind, args: serde_json::Value) -> PermissionRequest {
        PermissionRequest {
            id: "req_aaa_1111".to_string(),
            kind,
            project: "p1".to_string(),
            workspace: "/workspace".to_string(),
            args,
            created_at: String::new(),
            pid: None,
            deferred: false,
        }
    }

    #[test]
    fn a_request_inside_a_blocked_path_is_refused_before_the_operator_sees_it() {
        let dir = std::env::temp_dir()
            .join(format!("deepsand-blocked-refusal-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("deploy")).expect("dirs");
        let project = project(vec![dir.to_string_lossy().to_string()], vec![]);

        let nested = request(
            RequestKind::DirectoryAccess,
            serde_json::json!({ "host_path": dir.join("deploy").to_string_lossy() }),
        );
        let (message, tag) = blocked_refusal(&project, &nested).expect("a subpath is covered");
        assert_eq!(tag, "blocked by the operator");
        assert!(
            message.contains("Do not ask again"),
            "the model has to be told the answer will not change: {message}"
        );

        // A sibling whose name merely starts the same is a different directory.
        let sibling = request(
            RequestKind::DirectoryAccess,
            serde_json::json!({ "host_path": format!("{}-old", dir.display()) }),
        );
        assert!(blocked_refusal(&project, &sibling).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_request_for_a_blocked_host_or_subdomain_is_refused() {
        let project = project(vec![], vec!["example.com".to_string()]);
        for host in ["example.com", "api.example.com"] {
            let req = request(
                RequestKind::NetworkAccess,
                serde_json::json!({ "patterns": [host] }),
            );
            assert!(
                blocked_refusal(&project, &req).is_some(),
                "{host} is covered by the block"
            );
        }
        let other = request(
            RequestKind::NetworkAccess,
            serde_json::json!({ "patterns": ["example.org"] }),
        );
        assert!(
            blocked_refusal(&project, &other).is_none(),
            "a different registrable domain is not covered"
        );
    }

    /// A host block is only enforceable where the mode has a proxy, but the list the plan
    /// and the proxy both read has to carry it there -- otherwise the block is stored and
    /// silently does nothing.
    #[test]
    fn a_blocked_host_survives_the_merge_into_the_effective_allowlist() {
        let mut project = project(vec![], vec!["example.com".to_string()]);
        project.network = NetworkPolicy::Allowlisted {
            allow: vec!["api.example.org".to_string()],
        };
        let effective = with_effective_allowlist(&project, &AppSettings::default());
        let entries = effective.network.allowlist();
        assert!(
            entries.contains(&"!example.com".to_string()),
            "the host block has to reach the merged list: {entries:?}"
        );
        assert!(
            entries.contains(&"!*.example.com".to_string()),
            "and so does its subdomain rule: {entries:?}"
        );
        assert!(
            entries.contains(&"api.example.org".to_string()),
            "the ordinary entry must survive the merge: {entries:?}"
        );
    }
}

/// The secret arm of `answer_request`.
///
/// Both claims come from the same failure: pressing "Grant access" for a secret froze the
/// window, so nothing was stored, answered or cleared, and the request file re-announced the
/// dialog after every restart. The re-entrant store lock that caused the freeze is gone; these
/// tests pin the two properties a later edit could silently lose -- the answer carries the
/// operator's value, and no outcome leaves the request file behind.
#[cfg(test)]
mod secret_answer_tests {
    use super::*;
    use deepsand_core::broker::request_file_name;

    fn broker() -> (Broker, PathBuf) {
        let dir = std::env::temp_dir()
            .join(format!("deepsand-secret-answer-{}", uuid::Uuid::new_v4()));
        let broker = Broker::new(&dir, "p1");
        broker.ensure().unwrap();
        (broker, dir)
    }

    fn pending(broker: &Broker, id: &str) {
        std::fs::write(broker.dirs().requests.join(request_file_name(id)), "{}").unwrap();
    }

    fn answer(broker: &Broker, id: &str) -> serde_json::Value {
        let path = broker.dirs().responses.join(request_file_name(id));
        serde_json::from_str(&std::fs::read_to_string(path).expect("an answer was written"))
            .unwrap()
    }

    #[test]
    fn a_granted_secret_carries_the_operators_value_and_leaves_no_request_behind() {
        let (broker, dir) = broker();
        let id = "req_secret_0001";
        pending(&broker, id);

        answer_secret_request(&broker, id, "API_KEY", "s3cret", || Ok(())).unwrap();

        let written = answer(&broker, id);
        assert_eq!(written["decision"], "allow");
        assert_eq!(written["secret"]["name"], "API_KEY");
        assert_eq!(
            written["secret"]["value"], "s3cret",
            "the model has to receive the value the operator typed, not the one the sandbox suggested"
        );
        assert!(
            !broker.dirs().requests.join(request_file_name(id)).exists(),
            "a request file left behind is announced again on the next launch"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_secret_that_cannot_be_stored_is_still_answered_and_cleared() {
        let (broker, dir) = broker();
        let id = "req_secret_0002";
        pending(&broker, id);

        let outcome = answer_secret_request(&broker, id, "API_KEY", "s3cret", || {
            Err("the keystore is unavailable".to_string())
        });

        assert!(outcome.is_err(), "the caller has to know nothing was stored");
        let written = answer(&broker, id);
        assert_eq!(written["decision"], "deny", "no value means no approval");
        assert!(
            written["message"]
                .as_str()
                .unwrap_or_default()
                .contains("keystore"),
            "the model is told why instead of waiting for an answer that never comes: {written}"
        );
        assert!(
            !broker.dirs().requests.join(request_file_name(id)).exists(),
            "a refusal has to clear the request too, or the dialog comes back"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A popup closed by the app or by a crash is not a decision.
///
/// `stop_broker` forgets the in-memory pending set, but the request file has to survive so the
/// next start's broker can announce it again. Only `answer_*` removes the file. This is the
/// whole feature: a request that was never answered reappears on the next run, while one the
/// operator closed stays closed.
#[cfg(test)]
mod request_reopen_tests {
    use super::*;
    use deepsand_core::broker::request_file_name;

    #[test]
    fn an_unanswered_request_survives_the_session_for_the_next_run() {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-request-reopen-{}",
            uuid::Uuid::new_v4()
        ));
        let state = AppState::new(Store::fallback(dir.clone()), None);
        let data_dir = state.store.lock().unwrap().data_dir().to_path_buf();
        let broker = Broker::new(&data_dir, "p1");
        broker.ensure().unwrap();

        let id = "req_reopen_0001";
        let request = PermissionRequest {
            id: id.to_string(),
            kind: RequestKind::NetworkAccess,
            project: "p1".to_string(),
            workspace: "/workspace".to_string(),
            args: serde_json::json!({ "patterns": ["example.org"] }),
            created_at: deepsand_core::now_ms().to_string(),
            pid: None,
            deferred: false,
        };
        std::fs::write(
            broker.dirs().requests.join(request_file_name(id)),
            serde_json::to_string(&request).unwrap(),
        )
        .unwrap();
        state.register_request(request);

        // The session goes away without an answer: an app close, a crash or the idle sleep.
        state.cleanup_session("p1");

        assert!(
            state.pending_requests().is_empty(),
            "the in-memory dialog is gone with the session"
        );
        assert!(
            broker.dirs().requests.join(request_file_name(id)).is_file(),
            "the unanswered request file has to survive for the next run"
        );
        assert!(
            broker.deferred_ids().contains(id),
            "the next run has to know this one needs its answer replayed"
        );
        let reopened = broker.scan();
        assert_eq!(reopened.len(), 1);
        assert_eq!(reopened[0].id, id);
        assert!(
            reopened[0].deferred,
            "the re-announced request is marked for replay, not as a fresh popup"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A popup uses its own timestamp, not the agent's busy report. The bridge writes RFC 3339,
    /// so a parser that assumed epoch milliseconds would silently never mark a popup idle.
    #[test]
    fn a_pending_popup_is_idle_by_its_own_age() {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-pending-age-{}",
            uuid::Uuid::new_v4()
        ));
        let state = AppState::new(Store::fallback(dir.clone()), None);
        let old = PermissionRequest {
            id: "req_old_0001".to_string(),
            kind: RequestKind::NetworkAccess,
            project: "p1".to_string(),
            workspace: "/workspace".to_string(),
            args: serde_json::json!({ "patterns": ["example.org"] }),
            created_at: deepsand_core::iso_from_ms(
                deepsand_core::now_ms() - 10 * 60 * 1000,
            ),
            pid: None,
            deferred: false,
        };
        let fresh = PermissionRequest {
            id: "req_fresh_0002".to_string(),
            kind: RequestKind::NetworkAccess,
            project: "p2".to_string(),
            workspace: "/workspace".to_string(),
            args: serde_json::json!({ "patterns": ["example.org"] }),
            created_at: deepsand_core::iso_from_ms(deepsand_core::now_ms()),
            pid: None,
            deferred: false,
        };
        state.register_request(old);
        state.register_request(fresh);

        assert!(
            state
                .pending_idle_for("p1")
                .is_some_and(|age| age >= deepsand_core::idle::PAUSE_AFTER),
            "the ten-minute-old popup is eligible"
        );
        assert!(
            state
                .pending_idle_for("p2")
                .is_some_and(|age| age < deepsand_core::idle::PAUSE_AFTER),
            "a popup that just opened is not"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod terminal_size_tests {
    use super::*;

    fn state(name: &str) -> AppState {
        AppState::new(
            Store::fallback(std::env::temp_dir().join(name)),
            None,
        )
    }

    /// The pane asks for its size before a Run, when there is no session to resize. Dropping
    /// that answer is what left the sandbox drawing for 40x120 inside a different box -- and
    /// a TUI one row too tall scrolls on every spinner tick instead of overwriting, which is
    /// the status line stacking up the screen.
    #[test]
    fn a_size_asked_for_before_the_sandbox_exists_is_used_by_the_next_start() {
        let state = state("deepsand-terminal-size-test");
        assert_eq!(state.terminal_size("p"), None);

        resize_session_impl(&state, "p".to_string(), 33, 142).expect("no session is not an error");

        assert_eq!(
            state.terminal_size("p"),
            Some((33, 142)),
            "a request made with no session is the size the next start has to use"
        );
    }

    /// A hidden pane reports 0x0. That is not a size, and a PTY born at nothing is worse than
    /// the default.
    #[test]
    fn a_zero_size_is_not_remembered() {
        let state = state("deepsand-terminal-zero-test");
        state.remember_terminal_size("p", 0, 142);
        state.remember_terminal_size("p", 33, 0);
        assert_eq!(state.terminal_size("p"), None);

        state.remember_terminal_size("p", 33, 142);
        state.remember_terminal_size("p", 0, 0);
        assert_eq!(
            state.terminal_size("p"),
            Some((33, 142)),
            "a good size survives a zero the hidden pane reports later"
        );
    }

    /// A restart creates a new PTY, so the size has to outlive the session that was using it.
    #[test]
    fn the_last_size_wins_and_survives_a_stop() {
        let state = state("deepsand-terminal-last-test");
        state.remember_terminal_size("p", 40, 120);
        state.remember_terminal_size("p", 33, 142);
        assert_eq!(state.terminal_size("p"), Some((33, 142)));
        assert_eq!(state.terminal_size("other"), None, "sizes are per project");
    }

    /// A project whose pane has never been on screen still lives in the same window as one
    /// that has, so the last size any project reported is a better next start than 40x120.
    /// Without it, starting a new project from a tab that is not the terminal gives its TUI
    /// a box the pane does not have -- the wrong-sized frame that scrolls on every repaint.
    #[test]
    fn a_project_that_has_never_laid_out_inherits_the_last_size_any_project_reported() {
        let state = state("deepsand-terminal-fallback-test");
        assert_eq!(state.fallback_terminal_size(), None);

        state.remember_terminal_size("used-before", 33, 142);

        assert_eq!(state.fallback_terminal_size(), Some((33, 142)));
        assert_eq!(
            state.terminal_size("never-shown"),
            None,
            "the fallback is not a per-project answer"
        );
        assert_eq!(
            state
                .terminal_size("never-shown")
                .or_else(|| state.fallback_terminal_size()),
            Some((33, 142)),
            "a new project starts at the window's size rather than the guess"
        );
    }
}

#[cfg(test)]
mod early_input_tests {
    use super::*;

    fn state(name: &str) -> AppState {
        AppState::new(Store::fallback(std::env::temp_dir().join(name)), None)
    }

    /// `docker run -t` asks the terminal for its cursor position as soon as the PTY exists.
    /// The answer arrives before the session is registered, and refusing it made Docker wait
    /// for a reply that never came -- the container then came up with a TTY of its own
    /// choosing, which is the wrong-sized frame that scrolls on every spinner tick.
    #[test]
    fn input_arriving_before_the_session_registers_is_held_not_refused() {
        let state = state("deepsand-early-input-test");
        let guard = state.begin_start("p").expect("a start");

        write_to_session_impl(&state, "p".to_string(), "\u{1b}[1;1R".to_string())
            .expect("the handshake answer is not an error");

        assert_eq!(state.take_early_input("p"), b"\x1b[1;1R".to_vec());
        assert!(
            state.take_early_input("p").is_empty(),
            "taking the hold has to leave nothing behind"
        );
        drop(guard);
    }

    /// The window shows `ProjectView.starting` from this flag, and the automatic restart holds
    /// it without ever setting the frontend's `sessionBusy`. That is why a background start used
    /// to look like an idle project: these two buttons and the start lock disagreed.
    #[test]
    fn the_start_state_is_visible_for_as_long_as_the_backend_holds_it() {
        let state = state("deepsand-start-state-test");
        assert!(!state.is_starting("p"));
        assert!(!state.any_starting());
        let guard = state.begin_start("p").expect("a start");
        assert!(state.is_starting("p"));
        assert!(
            state.any_starting(),
            "a build filling the tools cache has to see that a start is in flight"
        );
        drop(guard);
        assert!(
            !state.is_starting("p"),
            "the guard drop has to clear the state the buttons read"
        );
        assert!(!state.any_starting());
    }

    /// Holding is only for a start. A write with no session and no start still has nowhere to
    /// go, and saying so is what keeps the window from pretending it delivered a keystroke.
    #[test]
    fn input_with_no_session_and_no_start_is_still_an_error() {
        let state = state("deepsand-early-refused-test");
        assert!(write_to_session_impl(&state, "p".to_string(), "x".to_string()).is_err());
        assert!(state.take_early_input("p").is_empty());
    }

    /// A hold that outlived its start belongs to a session that no longer exists; typing it
    /// into the next one would send the old terminal's answers to a new container.
    #[test]
    fn a_stale_hold_is_dropped_when_a_new_start_begins() {
        let state = state("deepsand-early-stale-test");
        state.hold_early_input("p", b"old");
        let guard = state.begin_start("p").expect("a start");
        assert!(state.take_early_input("p").is_empty());
        drop(guard);
    }

    #[test]
    fn the_hold_is_bounded() {
        let state = state("deepsand-early-cap-test");
        state.hold_early_input("p", &vec![b'x'; 100 * 1024]);
        assert_eq!(
            state.take_early_input("p").len(),
            64 * 1024,
            "the hold is for a handshake and the first keystrokes, not a transcript"
        );
    }

    /// The replay prompt is submitted as text and Enter separately; anything typed while that
    /// is happening belongs after it, not inside it.
    #[test]
    fn input_typed_during_a_replay_waits_until_it_finishes() {
        let state = state("deepsand-replay-input-test");
        state.begin_replay_input("p");

        write_to_session_impl(&state, "p".to_string(), "hello".to_string())
            .expect("held input is not an error");
        write_to_session_impl(&state, "p".to_string(), " world\n".to_string())
            .expect("held input is not an error");

        assert_eq!(
            state.take_replay_input("p"),
            vec!["hello".to_string(), " world\n".to_string()],
            "chunk order survives the hold, including the separate Enter"
        );
        assert!(
            state.take_replay_input("p").is_empty(),
            "draining the hold does not end it"
        );
        assert!(state.finish_replay_input("p").is_empty());
        assert!(
            write_to_session_impl(&state, "p".to_string(), "x".to_string()).is_err(),
            "once the replay ends, input goes back to the normal path"
        );
    }

    #[test]
    fn replay_input_is_bounded() {
        let state = state("deepsand-replay-input-cap-test");
        state.begin_replay_input("p");
        write_to_session_impl(&state, "p".to_string(), "x".repeat(100 * 1024))
            .expect("held input is not an error");
        let held = state.finish_replay_input("p");
        assert_eq!(
            held.iter().map(String::len).sum::<usize>(),
            64 * 1024,
            "the replay hold is for a moment's typing, not an unbounded transcript"
        );
    }
}

#[cfg(test)]
mod auto_continue_tests {
    use super::*;
    use deepsand_core::model::{AppSettings, AutoContinueMode};

    /// The project override is a stored tri-state, not a copy of the current global answer:
    /// disabled beats a global on, enabled beats a global off, and default follows the global.
    #[test]
    fn a_projects_auto_continue_override_is_stored_and_resolved_against_the_global_default() {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-auto-continue-{}",
            uuid::Uuid::new_v4()
        ));
        let workspace = dir.parent().unwrap().join(format!(
            "deepsand-auto-continue-ws-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&workspace).unwrap();
        let state = AppState::new(Store::fallback(dir.clone()), None);
        let project = state
            .store
            .lock()
            .unwrap()
            .create_project("P", &workspace.to_string_lossy())
            .expect("a project");

        let disabled = update_project_settings_impl(
            &state,
            project.id.clone(),
            None,
            None,
            None,
            None,
            None,
            None,
            Some(AutoContinueMode::Disabled),
            None,
            None,
        )
        .expect("project settings update");
        assert_eq!(disabled.auto_continue_on_start, AutoContinueMode::Disabled);
        assert!(AppSettings::default().auto_continue_on_start);
        assert!(!state
            .store
            .lock()
            .unwrap()
            .project(&project.id)
            .unwrap()
            .auto_continues_on_start(true));

        let enabled = update_project_settings_impl(
            &state,
            project.id.clone(),
            None,
            None,
            None,
            None,
            None,
            None,
            Some(AutoContinueMode::Enabled),
            None,
            None,
        )
        .expect("project settings update");
        assert_eq!(enabled.auto_continue_on_start, AutoContinueMode::Enabled);
        assert!(state
            .store
            .lock()
            .unwrap()
            .project(&project.id)
            .unwrap()
            .auto_continues_on_start(false));

        let inherited = update_project_settings_impl(
            &state,
            project.id.clone(),
            None,
            None,
            None,
            None,
            None,
            None,
            Some(AutoContinueMode::Default),
            None,
            None,
        )
        .expect("project settings update");
        assert_eq!(inherited.auto_continue_on_start, AutoContinueMode::Default);
        assert!(state
            .store
            .lock()
            .unwrap()
            .project(&project.id)
            .unwrap()
            .auto_continues_on_start(true));

        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(workspace);
    }

    /// Ctrl+T and a bare Escape are the two manual interrupt bytes the terminal sends. Arrow
    /// and function keys are longer escape sequences and must not suppress auto-continue.
    #[test]
    fn manual_interrupt_bytes_are_recognised_without_mistaking_escape_sequences() {
        assert!(is_manual_interrupt_input("\u{3}"));
        assert!(is_manual_interrupt_input("\u{1b}"));
        assert!(!is_manual_interrupt_input("\u{1b}[A"), "an arrow key is not an interrupt");
        assert!(!is_manual_interrupt_input("plain text"));
        assert!(is_submission_enter("\r"));
        assert!(
            !is_submission_enter("\n"),
            "Shift+Enter inserts a newline; it does not submit the draft"
        );
        assert!(!is_submission_enter("text\r"));
    }

    /// A restored popup's answer is the continuation. If an automatic `/continue` ever shares
    /// the same queued batch, it must be dropped rather than racing the answer's turn.
    #[test]
    fn replay_batches_drop_continue_when_an_answer_is_queued() {
        let mixed = vec![
            "/continue".to_string(),
            "[Deepsand] answer".to_string(),
            "/continue".to_string(),
        ];
        assert_eq!(
            prune_replay_prompts(mixed, false),
            vec!["[Deepsand] answer".to_string()]
        );
        assert_eq!(
            prune_replay_prompts(vec!["/continue".to_string()], false),
            vec!["/continue".to_string()],
            "a lone automatic continue is still allowed when nothing else queued"
        );
        assert!(
            prune_replay_prompts(vec!["/continue".to_string()], true).is_empty(),
            "a prompt still being answered drops a stale automatic continue from an older run"
        );
    }

    /// The in-memory pending set is populated asynchronously by the broker thread, so the
    /// request spool itself is the truth for "we left off on a GUI prompt". Checking only
    /// memory is how `/continue` was queued beside an unanswered restored popup.
    #[test]
    fn an_open_request_in_the_spool_counts_as_a_gui_prompt_before_the_broker_scans() {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-gui-prompt-spool-{}",
            uuid::Uuid::new_v4()
        ));
        let state = AppState::new(Store::fallback(dir.clone()), None);
        let broker = state.broker("p");
        broker.ensure().expect("broker dirs");
        let id = "req_open_prompt_1";
        let payload = serde_json::json!({
            "v": 1,
            "id": id,
            "kind": "directory_access",
            "project": "p",
            "workspace": "/workspace",
            "args": { "purpose": "to finish the task" },
            "created_at": deepsand_core::iso_from_ms(now_ms()),
        });
        std::fs::write(
            broker.dirs().requests.join(format!("{id}.json")),
            serde_json::to_string(&payload).unwrap(),
        )
        .unwrap();

        assert!(state.pending_requests().is_empty());
        assert!(
            left_on_gui_prompt(&state, &broker, "p"),
            "the spool file proves the conversation was left on a prompt"
        );

        let _ = std::fs::remove_file(broker.dirs().requests.join(format!("{id}.json")));
        assert!(
            !left_on_gui_prompt(&state, &broker, "p"),
            "answering or closing the prompt clears the blocker"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A paused container stops refreshing its activity report; `promptReady` must therefore
    /// remain authoritative instead of being rejected as stale, while a busy report is never
    /// accepted even with fresh timestamps.
    #[test]
    fn replay_readiness_prefers_prompt_ready_over_report_age() {
        let ready = deepsand_core::broker::AgentActivity {
            v: 1,
            busy: false,
            turn_busy: Some(false),
            prompt_ready: Some(true),
            active_status: None,
            subagents_active: None,
            context_tokens: None,
            since_ms: 1,
            at_ms: 1_000,
            pid: None,
        };
        assert!(ready.ready_for_replay(10_000_000, 30_000));

        let busy = deepsand_core::broker::AgentActivity {
            busy: true,
            turn_busy: Some(true),
            ..ready.clone()
        };
        assert!(!busy.ready_for_replay(2_000, 30_000));

        let loading = deepsand_core::broker::AgentActivity {
            busy: false,
            turn_busy: Some(false),
            prompt_ready: Some(false),
            ..ready.clone()
        };
        assert!(
            !loading.ready_for_replay(2_000, 30_000),
            "a resumed session that has not loaded is not ready"
        );
    }
}

#[cfg(test)]
mod start_error_reporting_tests {
    use super::*;

    /// A build failure is announced by BUILD_DONE with the build's own detail; the start's
    /// trailing "image was not built" is the same failure and must not become a second box.
    /// A timeout that is still building, or a mount failure, is a different failure.
    #[test]
    fn a_build_failure_is_not_announced_twice_as_a_start_failure() {
        assert!(start_failure_is_build_failure(
            "the runtime image for this project could not be built, so the sandbox cannot start: no pin"
        ));
        assert!(start_failure_is_build_failure(
            "the runtime image for this project was not built, so the sandbox cannot start: image is not built and nothing is building it"
        ));
        assert!(!start_failure_is_build_failure(
            "the runtime image for this project was not built, so the sandbox cannot start: image was still being built after thirty minutes"
        ));
        assert!(!start_failure_is_build_failure(
            "The Workspace directory C:/x cannot be read by a container."
        ));
    }
}

#[cfg(test)]
mod cleanup_guard_tests {
    use super::*;

    fn state(name: &str) -> AppState {
        AppState::new(Store::fallback(std::env::temp_dir().join(name)), None)
    }

    /// Deleting bind-mounted containers while a start's sharing probe is running wedged
    /// Docker Desktop's file sharing layer here and left another stale probe behind. Both
    /// cleanup entry points must stand down while any start holds `begin_start`.
    #[test]
    fn cleanup_never_removes_containers_while_a_start_is_in_flight() {
        let state = state("deepsand-cleanup-guard-test");
        let guard = state.begin_start("p").expect("a start");
        assert!(
            cleanup_orphans_impl(&state).unwrap().is_empty(),
            "startup/exit orphan cleanup must skip an active start"
        );
        assert!(
            remove_abandoned_containers_impl(&state).unwrap().is_empty(),
            "the periodic sweep must skip an active start"
        );
        drop(guard);
    }
}

#[cfg(test)]
mod deepseek_pricing_tests {
    use super::*;
    use deepsand_core::model::CredentialSource;

    /// The header badge must appear for DeepSeek's own API only. A project override decides
    /// through the same credential resolution a sandbox start uses.
    #[test]
    fn only_a_project_whose_resolved_api_is_deepseek_gets_the_schedule() {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-pricing-{}",
            uuid::Uuid::new_v4()
        ));
        let workspace = dir.parent().unwrap().join(format!(
            "deepsand-pricing-ws-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&workspace).unwrap();
        let state = AppState::new(Store::fallback(dir.clone()), None);
        let project = state
            .store
            .lock()
            .unwrap()
            .create_project("P", &workspace.to_string_lossy())
            .expect("a project");
        {
            let mut store = state.store.lock().unwrap();
            let stored = store.project_mut(&project.id).unwrap();
            stored.credentials.source = CredentialSource::Project;
            stored.credentials.base_url = Some("https://api.deepseek.com/v1".into());
        }
        let view = get_deepseek_pricing_impl(&state, &project.id).unwrap();
        assert!(view.is_deepseek);
        // The window reads this exact key; serde's camelCase alone would give `isDeepseek`.
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["isDeepSeek"], serde_json::json!(true));
        assert_eq!(json["peakWindowsUtc"][0]["startMinuteUtc"], serde_json::json!(60));
        assert_eq!(view.peak_windows_utc.len(), 2);
        assert_eq!(view.peak_windows_utc[0].start_minute_utc, 60);
        assert_eq!(view.peak_windows_utc[0].end_minute_utc, 240);
        assert_eq!(view.peak_windows_utc[1].start_minute_utc, 360);
        assert_eq!(view.peak_windows_utc[1].end_minute_utc, 600);

        {
            let mut store = state.store.lock().unwrap();
            let stored = store.project_mut(&project.id).unwrap();
            stored.credentials.base_url = Some("https://openrouter.ai/api/v1".into());
        }
        let other = get_deepseek_pricing_impl(&state, &project.id).unwrap();
        assert!(
            !other.is_deepseek,
            "a DeepSeek model served through another provider is not billed on DeepSeek's schedule"
        );
        assert!(other.peak_windows_utc.is_empty());

        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(workspace);
    }
}
