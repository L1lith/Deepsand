//! The idleness rules: when a sandbox may be paused, and when Docker Desktop may be stopped.
//!
//! Both are resource decisions, not security decisions. They are pure functions with the
//! thresholds exposed so the app can log the same numbers it acts on, and so a test can ask
//! the question without a daemon.
//!
//! The important asymmetry is the direction of failure. A sandbox that is not paused costs
//! CPU; a sandbox that is paused while a turn is running costs the turn. So every missing or
//! unreadable input answers "do not pause": no report, a busy report, a stale report, or a
//! report whose idle state has not lasted long enough all mean the container stays awake.

use crate::broker::AgentActivity;
use std::time::Duration;

/// Five quiet minutes, the period the operator asked for.
pub const PAUSE_AFTER: Duration = Duration::from_secs(5 * 60);

/// How old an activity report may be and still be believed. The patched CLI refreshes it every
/// 15 seconds; three missed heartbeats is the point where the process may have stopped
/// reporting rather than merely being quiet.
pub const ACTIVITY_MAX_AGE: Duration = Duration::from_secs(60);

/// The second stage: Docker Desktop is stopped only after this much quiet, and only when every
/// live sandbox is already idle-paused. It frees the VM's memory; a sandbox running a turn is
/// never eligible. An idle sandbox is stopped first, and its pending popups stay on disk so a
/// later Run can announce them again.
pub const DESKTOP_STOP_AFTER: Duration = Duration::from_secs(30 * 60);

/// Whether an idle sandbox should be paused now.
///
/// * `now_ms` and the report's timestamps are the same wall clock (`Date.now()` in the CLI,
///   `now_ms()` on the host).
/// * `user_quiet` is time since the last time the operator touched this project's terminal.
/// * The report must say the prompt is waiting, must be fresh, and must have said so for the
///   full quiet period. The last part is what stops a long turn from becoming eligible the
///   instant it ends.
pub fn pause_due(now_ms: i64, user_quiet: Duration, report: Option<&AgentActivity>) -> bool {
    let Some(report) = report else {
        return false;
    };
    if report.busy || report.since_ms <= 0 || report.at_ms <= 0 {
        return false;
    }
    let report_age = Duration::from_millis(now_ms.saturating_sub(report.at_ms).max(0) as u64);
    let idle_for = Duration::from_millis(now_ms.saturating_sub(report.since_ms).max(0) as u64);
    user_quiet >= PAUSE_AFTER && report_age <= ACTIVITY_MAX_AGE && idle_for >= PAUSE_AFTER
}

/// Whether Docker Desktop may be stopped for idleness.
///
/// `has_active_sessions` is false when there is no live sandbox or every live one is already
/// idle-paused. An active sandbox -- one running a turn, or one the operator is interacting
/// with -- is the absolute guard. Idle sandboxes are stopped by the caller before the desktop,
/// because ending the desktop would end them anyway and a deliberate stop lets the waiter treat
/// it as expected rather than as a crash to restart.
///
/// A pending popup is deliberately **not** a guard. The caller records the request ids as
/// deferred before stopping, and the next Run re-announces the popups and feeds an answer back
/// into the resumed conversation. That trades the original tool result for the freed VM: the
/// agent continues from a new prompt carrying the decision, not from the suspended MCP call.
pub fn desktop_stop_due(
    user_quiet: Duration,
    has_active_sessions: bool,
    start_in_flight: bool,
    build_in_flight: bool,
) -> bool {
    !has_active_sessions
        && !start_in_flight
        && !build_in_flight
        && user_quiet >= DESKTOP_STOP_AFTER
}

/// Why an explicit quit may not stop Docker Desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitDockerBlock {
    /// One of our own sandboxes is still running, so the stop would lose work.
    SandboxRunning,
    /// The engine that answered is not Docker Desktop; `docker desktop stop` is not ours to run.
    NotDockerDesktop,
    /// Docker did not answer the inventory, which is not the same as "no containers".
    InventoryUnknown,
    /// Something else is running. Stopping Docker Desktop would end it too.
    OtherContainersRunning,
}

/// Whether a quit-time Docker Desktop stop may proceed.
///
/// The operator's setting already decided to try. This is the machine's side, and every false
/// answer is deliberate: a sandbox that has not stopped is work that would be lost; an engine
/// that is not Docker Desktop is not ours to stop; an unreadable inventory is not zero
/// containers; and a container still running after ours are gone belongs to something else.
/// Only an answered inventory that is empty leaves `None`, which means "go ahead".
pub fn quit_docker_block(
    sandbox_still_running: bool,
    docker_available: bool,
    docker_desktop: bool,
    running_containers: Option<&[String]>,
) -> Option<QuitDockerBlock> {
    if sandbox_still_running {
        return Some(QuitDockerBlock::SandboxRunning);
    }
    if !docker_available || !docker_desktop {
        return Some(QuitDockerBlock::NotDockerDesktop);
    }
    match running_containers {
        None => Some(QuitDockerBlock::InventoryUnknown),
        Some(names) if !names.is_empty() => Some(QuitDockerBlock::OtherContainersRunning),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(busy: bool, since_ms: i64, at_ms: i64) -> AgentActivity {
        AgentActivity {
            v: 1,
            busy,
            turn_busy: None,
            prompt_ready: None,
            active_status: None,
            subagents_active: None,
            context_tokens: None,
            since_ms,
            at_ms,
            pid: None,
        }
    }

    #[test]
    fn a_quiet_prompt_is_eligible_only_after_the_full_period_in_both_clocks() {
        let now = 1_000_000_000;
        let five = PAUSE_AFTER.as_millis() as i64;
        let idle = report(false, now - five, now - 10_000);
        assert!(pause_due(now, PAUSE_AFTER, Some(&idle)));

        assert!(
            !pause_due(now, PAUSE_AFTER - Duration::from_secs(1), Some(&idle)),
            "the operator's own quiet period is part of the rule"
        );
        assert!(
            !pause_due(
                now,
                PAUSE_AFTER,
                Some(&report(false, now - five + 1, now - 10_000))
            ),
            "a turn that ended a moment ago has not been idle for five minutes"
        );
    }

    #[test]
    fn a_busy_stale_or_missing_report_keeps_the_sandbox_awake() {
        let now = 1_000_000_000;
        let five = PAUSE_AFTER.as_millis() as i64;

        assert!(
            !pause_due(now, PAUSE_AFTER, Some(&report(true, now - five, now - 10_000))),
            "a running turn is not idle"
        );
        assert!(
            !pause_due(
                now,
                PAUSE_AFTER,
                Some(&report(false, now - five, now - ACTIVITY_MAX_AGE.as_millis() as i64 - 1))
            ),
            "a report nobody refreshed is not evidence of anything"
        );
        assert!(!pause_due(now, PAUSE_AFTER, None));
        assert!(
            !pause_due(
                now,
                PAUSE_AFTER,
                Some(&AgentActivity::default())
            ),
            "a report without timestamps cannot make a sandbox eligible"
        );
    }

    #[test]
    fn idle_sandboxes_do_not_keep_the_vm_awake_but_a_running_one_does() {
        let long = DESKTOP_STOP_AFTER;
        // The second `false` means no live sandbox or every live one is idle-paused.
        assert!(desktop_stop_due(long, false, false, false));
        assert!(
            !desktop_stop_due(long, true, false, false),
            "a sandbox running a turn is never a resource decision"
        );
        assert!(!desktop_stop_due(long, false, true, false));
        assert!(!desktop_stop_due(long, false, false, true));
        assert!(!desktop_stop_due(
            DESKTOP_STOP_AFTER - Duration::from_secs(1),
            false,
            false,
            false
        ));
    }

    /// A quit may stop Docker Desktop only when every question about the machine has a safe
    /// answer. Each of these is a way the stop would take something with it that is not ours.
    #[test]
    fn a_quit_stops_docker_only_when_nothing_else_is_running() {
        let nobody: Vec<String> = Vec::new();
        let someone = vec!["another-app".to_string()];

        assert_eq!(quit_docker_block(false, true, true, Some(&nobody)), None);

        assert_eq!(
            quit_docker_block(true, true, true, Some(&nobody)),
            Some(QuitDockerBlock::SandboxRunning),
            "our own sandbox still running is work that would be lost"
        );
        assert_eq!(
            quit_docker_block(false, false, true, Some(&nobody)),
            Some(QuitDockerBlock::NotDockerDesktop),
            "a daemon that did not answer is not a Desktop to stop"
        );
        assert_eq!(
            quit_docker_block(false, true, false, Some(&nobody)),
            Some(QuitDockerBlock::NotDockerDesktop),
            "Docker Engine is not Docker Desktop"
        );
        assert_eq!(
            quit_docker_block(false, true, true, None),
            Some(QuitDockerBlock::InventoryUnknown),
            "cannot ask is not zero containers"
        );
        assert_eq!(
            quit_docker_block(false, true, true, Some(&someone)),
            Some(QuitDockerBlock::OtherContainersRunning),
            "stopping the Desktop would end another app's container"
        );
    }
}
