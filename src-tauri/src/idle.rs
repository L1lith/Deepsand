//! The second idle stage: stop Docker Desktop when nothing has run for a long time.
//!
//! The first stage lives in the broker watcher, because that is where a live sandbox is
//! observed. This stage is global. It is deliberately conservative:
//!
//! * every live session is already idle-paused; a start or build in flight is never eligible;
//! * every running container is one of those idle sessions -- anything unaccounted for, ours or
//!   anyone else's, keeps the VM alive;
//! * Docker Desktop is what is running, not a bare engine;
//! * a long operator-quiet period, and a full tick to notice a Desktop the operator has just
//!   started by hand.
//!
//! Stopping Docker Desktop ends every container on the machine, so an idle sandbox is stopped
//! first, deliberately: its waiter then treats the exit as expected instead of as a crash to
//! restart. Pending request files are left in the spool, so the next Run announces those popups
//! again. Starting Docker Desktop is the Run path's job (`start_session_impl` wakes it before it
//! plans anything), or the power menu's.

use crate::state::AppState;
use deepsand_core::idle;
use std::collections::HashSet;
use std::time::Duration;
use tauri::{Emitter as _, Manager as _};

/// How often the stage looks. A minute of delay at the end of a thirty-minute quiet period is
/// not a resource problem; asking Docker for three CLI calls more often would be.
const TICK: Duration = Duration::from_secs(30);

pub fn watch(app: tauri::AppHandle) {
    loop {
        std::thread::sleep(TICK);
        {
            let state = app.state::<AppState>();
            if state.is_shutting_down() {
                break;
            }
            tick(&app, &state);
        }
    }
}

fn tick(app: &tauri::AppHandle, state: &AppState) {
    if state.idle_docker_stopped() {
        return;
    }
    // Re-asked after every Docker call below: a prompt, a popup interaction or a Run can
    // arrive while one is in flight, and the answer that was true at the top is not a
    // licence to end a turn that has just started.
    let due = || {
        idle::desktop_stop_due(
            state.user_quiet_for(),
            !state.all_sessions_idle(),
            state.any_start_in_flight(),
            state.any_build_in_flight() || state.any_tools_arriving(),
        )
    };
    if !due() {
        return;
    }

    let Ok(docker) = state.docker() else {
        return;
    };
    let image = {
        let store = state.store.lock().unwrap_or_else(|p| p.into_inner());
        store.settings().image.clone()
    };
    let status = docker.probe(&image);

    if !status.available || !status.desktop {
        // A daemon that answered and said it is not Docker Desktop is not ours to stop.
        // Record the observation so a hand-started Desktop is noticed as a change.
        if status.available && !state.note_docker_available(true) {
            state.note_user_activity();
        } else if !status.available {
            state.note_docker_available(false);
        }
        return;
    }

    // Docker was *not* seen answering last time. That is a start, not a period of idleness:
    // give it a fresh quiet window instead of stopping what the operator just brought up.
    if !state.docker_seen_available() {
        state.note_docker_available(true);
        state.note_user_activity();
        return;
    }

    // The probe took a few hundred milliseconds. A Run or an interaction can arrive while it
    // ran, so the idle verdict is re-read here rather than trusted from the top of the tick.
    if !due() {
        return;
    }

    let sessions = state.session_projects();
    // The one fact the probe cannot supply: is anything else running? Our own idle sessions are
    // about to be stopped deliberately; anything unaccounted for -- another app's container, a
    // second Deepsand instance, an orphan -- is a reason to leave Docker Desktop alone. `None`
    // means Docker did not answer, which is never zero.
    let expected: HashSet<String> = {
        let store = state.store.lock().unwrap_or_else(|p| p.into_inner());
        sessions
            .iter()
            .filter_map(|project_id| {
                store
                    .project(project_id)
                    .ok()
                    .map(|project| project.container_name())
            })
            .collect()
    };
    let Some(running) = docker.running_container_names_within(deepsand_core::docker::INVENTORY_LEASH)
    else {
        tracing::debug!("Docker did not answer the container inventory; not stopping it");
        return;
    };
    if let Some(unexpected) = running.iter().find(|name| !expected.contains(*name)) {
        tracing::info!(
            container = %unexpected,
            "a container this app is not about to stop is running; leaving Docker Desktop alone"
        );
        return;
    }
    // The inventory was another Docker call. An answer or a Run during it still wins.
    if !due() {
        return;
    }

    tracing::warn!(
        quiet_secs = state.user_quiet_for().as_secs(),
        idle_sessions = sessions.len(),
        "nothing has run for a long time; stopping idle sandboxes and Docker Desktop"
    );
    // Stop our own idle sandboxes first, and deliberately. Their waiters mark the exit expected
    // (so the automatic restart does not fight the sleep), and cleanup leaves the request files
    // in place for the next Run to announce again.
    for project_id in &sessions {
        state.stop_session_internal(project_id);
        let _ = app.emit(
            crate::state::events::SESSION_STATUS,
            serde_json::json!({ "projectId": project_id, "status": "stopped" }),
        );
    }
    if state.has_sessions() {
        tracing::warn!("an idle sandbox did not stop; leaving Docker Desktop running");
        return;
    }

    // Record the intent before the command: a crash in the middle of the stop must not leave
    // the next launch believing an unreachable daemon is a fault when it is this app's nap.
    state.note_docker_available(false);
    state.mark_idle_docker_stopped();
    for line in docker.stop_engine() {
        tracing::info!(step = %line, "idle stop");
    }
    let _ = app.emit(
        crate::state::events::STATE_CHANGED,
        serde_json::json!({ "reason": "docker-idle-sleep" }),
    );
}

/// Stop Docker Desktop as Deepsand quits, when the operator asked for it.
///
/// Called from `shutdown_cleanup` after every session and orphan has been stopped. The setting
/// already decided whether this runs; what is left is the machine's side of the question:
///
/// * a daemon that is not Docker Desktop is not ours to stop (`docker desktop stop` would be a
///   failure that explains nothing);
/// * a container still running after our own are gone belongs to something else, and stopping
///   Docker Desktop ends every container on the machine. The idle stage refuses on the same
///   evidence; a quit is not a broader licence;
/// * Docker not answering the inventory is not "zero containers". It is "cannot ask", and the
///   answer to that is to leave it alone.
///
/// The marker written here is the same one the idle stage writes, so the next launch reports
/// Docker Desktop as deliberately stopped and the first Run starts it again.
pub fn stop_docker_desktop_for_quit(state: &AppState) {
    let sandbox_running = state.has_sessions();
    let Ok(docker) = state.docker() else {
        tracing::debug!("Docker could not be located; nothing to stop on quit");
        return;
    };
    let image = {
        let store = state.store.lock().unwrap_or_else(|p| p.into_inner());
        store.settings().image.clone()
    };
    // Five seconds: a healthy probe answers in under one, and silence here means the daemon is
    // gone, not that the answer is worth holding a closed window's process for two minutes.
    let status = docker.probe_within(&image, Duration::from_secs(5));
    // Ask the inventory only when the earlier answers leave a reason to. `None` means "not asked
    // or not answered", and the pure decision treats both as "cannot say" and refuses.
    let running = if sandbox_running || !status.available || !status.desktop {
        None
    } else {
        docker.running_container_names_within(deepsand_core::docker::INVENTORY_LEASH)
    };
    match idle::quit_docker_block(
        sandbox_running,
        status.available,
        status.desktop,
        running.as_deref(),
    ) {
        None => {}
        Some(block) => {
            match block {
                idle::QuitDockerBlock::SandboxRunning => tracing::warn!(
                    "a sandbox is still running; leaving Docker Desktop alone on quit"
                ),
                idle::QuitDockerBlock::NotDockerDesktop => tracing::debug!(
                    "Docker Desktop is not the running engine; nothing to stop on quit"
                ),
                idle::QuitDockerBlock::InventoryUnknown => tracing::warn!(
                    "Docker did not answer the container inventory; leaving Docker Desktop alone on quit"
                ),
                idle::QuitDockerBlock::OtherContainersRunning => {
                    let names = running.as_deref().unwrap_or_default();
                    tracing::warn!(
                        container = %names.first().map(String::as_str).unwrap_or("unknown"),
                        count = names.len(),
                        "another container is still running; leaving Docker Desktop alone on quit"
                    );
                }
            }
            return;
        }
    }

    // Record the intent before the command, exactly as the idle stage does: a crash in the
    // middle of the stop must not look like an unreachable daemon on the next launch.
    state.note_docker_available(false);
    state.mark_idle_docker_stopped();
    // The quit path must not hold the process open behind a stop that has stopped answering.
    // `stop_engine` is bounded for a recovery that someone is watching, not for a person
    // closing the window, so the wait here is shorter and the command is left to finish on its
    // own if it needs longer.
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = done_tx.send(docker.stop_engine());
    });
    match done_rx.recv_timeout(Duration::from_secs(15)) {
        Ok(lines) => {
            for line in lines {
                tracing::info!(step = %line, "quit stop");
            }
        }
        Err(_) => tracing::warn!(
            "Docker Desktop did not confirm the stop within 15s; the command continues in the background"
        ),
    }
}
