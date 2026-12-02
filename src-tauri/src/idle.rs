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
