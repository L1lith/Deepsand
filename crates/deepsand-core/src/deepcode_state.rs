//! What DeepCode's own session index says about the conversation `--last` will resume.
//!
//! DeepCode keeps `sessions-index.json` in its project directory inside the state volume. One
//! field on each entry is the session's status: `completed` means the last turn finished with
//! no tool calls, while `processing`, `pending`, `interrupted` and `failed` mean work was still
//! outstanding when the CLI stopped. Automatic `/continue` should resume unfinished work and
//! leave a completed task alone -- continuing a finished conversation spends a model turn to
//! say "nothing left to do".
//!
//! The parser is deliberately forgiving about unknown fields (DeepCode adds fields over time)
//! and strict about the one decision it makes: an unreadable or unrecognised state is not
//! treated as unfinished.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SessionsIndex {
    #[serde(default)]
    entries: Vec<SessionIndexEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionIndexEntry {
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    update_time: Option<String>,
}

/// The status of the entry `deepcode --last` would resume: the one with the greatest
/// `updateTime`, matched by the same string comparison DeepCode itself uses.
pub fn latest_session_status(index_json: &str) -> Result<Option<String>, String> {
    let index: SessionsIndex =
        serde_json::from_str(index_json).map_err(|err| format!("invalid sessions-index.json: {err}"))?;
    let mut latest: Option<(String, String)> = None;
    for entry in index.entries {
        let Some(status) = entry.status else {
            continue;
        };
        let updated = entry.update_time.unwrap_or_default();
        let newer = match &latest {
            None => true,
            Some((time, _)) => updated > *time,
        };
        if newer {
            latest = Some((updated, status));
        }
    }
    Ok(latest.map(|(_, status)| status))
}

/// Whether a DeepCode session status is unfinished work worth resuming automatically.
///
/// `completed` means the task finished; the waiting states require an operator answer (and
/// have their own popups/replay path); an unknown status is not evidence that work is
/// outstanding. `interrupted` is what DeepCode writes when the operator manually interrupts
/// the turn (Ctrl+T, Esc, or terminating a GUI prompt), so it is a deliberate stop and never
/// gets a synthetic `/continue`. Only a turn the CLI was in the middle of -- `processing`,
/// or one that stopped before it could finish (`pending`/`failed`) -- is continued.
pub fn status_allows_auto_continue(status: &str) -> bool {
    matches!(status, "processing" | "pending" | "failed")
}

/// Why automatic `/continue` is skipped for a start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoContinueSkip {
    /// A Deepsand popup (or a request file left in the spool) owns the conversation; answering
    /// it queues the replay that continues the task, so a second `/continue` would race it.
    LeftOnGuiPrompt,
    /// A replay prompt is already queued for this start.
    ReplayQueued,
    /// The operator stopped the last run by hand; resuming it must not auto-continue.
    ManualStop,
    /// The session index has no status for the conversation `--last` will resume.
    MissingStatus,
    /// The latest status is complete or waiting on the operator.
    StatusNotContinuable,
}

/// Decide whether a start that resumed a conversation should queue `/continue`.
///
/// Order matters only for the reason reported; every blocker is a skip. A GUI prompt is
/// checked first because its answer is itself the continuation, and a queued replay is the
/// same continuation already in flight.
pub fn auto_continue_skip(
    status: Option<&str>,
    left_on_gui_prompt: bool,
    replay_queued: bool,
    manual_stop: bool,
) -> Option<AutoContinueSkip> {
    if left_on_gui_prompt {
        return Some(AutoContinueSkip::LeftOnGuiPrompt);
    }
    if replay_queued {
        return Some(AutoContinueSkip::ReplayQueued);
    }
    if manual_stop {
        return Some(AutoContinueSkip::ManualStop);
    }
    match status {
        None => Some(AutoContinueSkip::MissingStatus),
        Some(status) if !status_allows_auto_continue(status) => {
            Some(AutoContinueSkip::StatusNotContinuable)
        }
        Some(_) => None,
    }
}

/// Whether starting the project should send `/continue` for this session index.
pub fn should_auto_continue(index_json: &str) -> Result<bool, String> {
    let status = latest_session_status(index_json)?;
    Ok(status
        .as_deref()
        .is_some_and(status_allows_auto_continue))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(entries: &[(&str, &str)]) -> String {
        let entries: Vec<serde_json::Value> = entries
            .iter()
            .map(|(update_time, status)| {
                serde_json::json!({
                    "id": format!("session-{status}-{update_time}"),
                    "status": status,
                    "updateTime": update_time,
                })
            })
            .collect();
        serde_json::json!({ "version": 1, "entries": entries }).to_string()
    }

    #[test]
    fn the_entry_last_would_resume_is_the_most_recently_updated_one() {
        let json = index(&[
            ("2026-12-14T09:20:01.429Z", "completed"),
            ("2026-12-15T23:56:32.366Z", "interrupted"),
            ("2026-12-13T04:55:06.933Z", "processing"),
        ]);
        assert_eq!(
            latest_session_status(&json).unwrap().as_deref(),
            Some("interrupted")
        );
    }

    #[test]
    fn a_completed_task_is_not_continued_but_unfinished_work_is() {
        for status in ["processing", "pending", "failed"] {
            let json = index(&[("2026-12-15T23:56:32.366Z", status)]);
            assert!(
                should_auto_continue(&json).unwrap(),
                "{status} still has work to continue"
            );
        }
        for status in [
            "completed",
            "interrupted",
            "waiting_for_user",
            "ask_permission",
            "permission_denied",
            "some-future-status",
        ] {
            let json = index(&[("2026-12-15T23:56:32.366Z", status)]);
            assert!(
                !should_auto_continue(&json).unwrap(),
                "{status} must not receive a synthetic /continue"
            );
        }
    }

    #[test]
    fn a_manual_stop_gui_prompt_or_queued_replay_blocks_auto_continue() {
        assert_eq!(
            auto_continue_skip(Some("processing"), false, false, false),
            None
        );
        assert_eq!(
            auto_continue_skip(Some("processing"), true, false, false),
            Some(AutoContinueSkip::LeftOnGuiPrompt),
            "a restored popup's answer is the continuation"
        );
        assert_eq!(
            auto_continue_skip(Some("processing"), false, true, false),
            Some(AutoContinueSkip::ReplayQueued)
        );
        assert_eq!(
            auto_continue_skip(Some("processing"), false, false, true),
            Some(AutoContinueSkip::ManualStop),
            "a hand-stopped turn is not resumed automatically even if status says processing"
        );
        assert_eq!(
            auto_continue_skip(Some("interrupted"), false, false, false),
            Some(AutoContinueSkip::StatusNotContinuable)
        );
        assert_eq!(
            auto_continue_skip(None, false, false, false),
            Some(AutoContinueSkip::MissingStatus)
        );
        assert_eq!(
            auto_continue_skip(Some("completed"), false, false, false),
            Some(AutoContinueSkip::StatusNotContinuable)
        );
    }

    #[test]
    fn an_empty_index_does_not_continue_and_damage_is_an_error() {
        assert_eq!(
            latest_session_status(r#"{"version":1,"entries":[]}"#).unwrap(),
            None
        );
        assert!(!should_auto_continue(r#"{"version":1,"entries":[]}"#).unwrap());
        assert!(latest_session_status("not json").is_err());
    }
}
