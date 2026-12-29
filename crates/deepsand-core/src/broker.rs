//! The permission broker.
//!
//! The sandbox talks to Deepsand through two directories:
//!
//! ```text
//!   host: <data>/projects/<id>/ipc/requests   ->  container: /deepsand/ipc/requests    (rw)
//!   host: <data>/projects/<id>/ipc/responses  ->  container: /deepsand/ipc/responses   (ro)
//! ```
//!
//! The container can write requests and read answers. It cannot write answers,
//! because that directory is mounted read-only — which is the entire security
//! model of the permission system, in one mount flag.
//!
//! Everything arriving on the request side is treated as hostile input: it is
//! produced by a process inside the sandbox. Requests are therefore validated
//! hard (name shape, size, identifier agreement, payload sanity) and are never
//! treated as authorisation for anything. They only describe what the operator
//! is about to be asked.

use crate::error::{Result, SandboxError};
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Generous for a request, tiny for an attacker trying to fill the host disk.
pub const MAX_REQUEST_BYTES: u64 = 64 * 1024;
/// Distinct outstanding requests before the broker stops surfacing new ones.
pub const MAX_PENDING_REQUESTS: usize = 25;
/// Longest identifier we will accept in a file name.
pub const MAX_REQUEST_ID_LEN: usize = 80;
/// A tiny, fixed shape. The activity report is a hint about idleness, not a document.
pub const MAX_ACTIVITY_BYTES: u64 = 4 * 1024;
/// Request ids that survived a session stop and await re-announcement.
const DEFERRED_FILE: &str = "deferred-requests.json";
/// Prompts queued after a restored popup was answered; flushed when the CLI is ready.
const REPLAY_FILE: &str = "replay-prompts.json";
/// The operator stopped a turn by hand (Ctrl+T, Esc, terminating a prompt, or Stop). Kept in
/// the host-only state directory so a restart does not turn that deliberate stop into an
/// automatic `/continue`. Cleared when the operator submits new input or a replay is delivered.
const MANUAL_STOP_FILE: &str = "manual-stop.json";
/// A few answers at most; this is not a log.
const MAX_REPLAY_PROMPTS: usize = 8;
const MAX_REPLAY_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub struct BrokerDirs {
    pub requests: PathBuf,
    pub responses: PathBuf,
    pub state: PathBuf,
}

#[derive(Debug)]
pub struct Broker {
    dirs: BrokerDirs,
}

/// A request that failed validation, kept so the UI can explain what happened.
#[derive(Debug, Clone)]
pub struct RejectedRequest {
    pub file: String,
    pub reason: String,
}

/// What the patched DeepCode CLI says about its own prompt.
///
/// This is a **hint for resource management, never an authorisation**. The sandbox can write
/// it, so the host must not let it decide a permission, a mount or anything else the sandbox
/// could want; its only effect is whether an otherwise quiet container is paused. A hostile
/// agent can therefore keep itself awake (a resource cost) or get itself paused (self-harm),
/// and neither widens the boundary.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentActivity {
    /// The report's own shape version. Unused today, kept so a future change can be seen.
    pub v: u32,
    /// True while a prompt is being handled, compacting is running, or a background process
    /// the CLI knows about is alive. False means the prompt is waiting for the operator.
    pub busy: bool,
    /// True only while a turn is being handled or compaction is running. Background processes
    /// are excluded: the prompt is still usable while a dev server runs, and a replay waiting
    /// for `busy` to clear would otherwise never arrive. Optional so an activity report from
    /// an image built before this field existed still parses; those fall back to `busy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_busy: Option<bool>,
    /// Whether the CLI has finished loading (including a resumed session) and is showing its
    /// prompt input, ready to accept a submitted prompt. Optional so an image built before
    /// this field existed still parses; the host falls back to the legacy idle heuristic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_ready: Option<bool>,
    /// The CLI's active session status, when it knows one. `waiting_for_agent` means the
    /// main session finished its own turn but background subagents are still running or their
    /// results have not been consumed yet. Optional for older images.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_status: Option<String>,
    /// Number of active background subagents in the active session's tree, when the CLI
    /// reports them. Non-zero keeps the sandbox awake and holds back a new task-queue prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagents_active: Option<u32>,
    /// Active main-session context tokens, when the CLI reports them. Used for diagnostics
    /// and to measure whether task delegation is keeping the main context small; it decides
    /// no policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
    /// When this busy/idle state began. The host requires a full quiet period in this state,
    /// so a turn that just finished does not become eligible the instant it ends.
    pub since_ms: i64,
    /// When this report was written. The CLI refreshes it, so a stale report is not trusted.
    pub at_ms: i64,
    pub pid: Option<u32>,
}

impl AgentActivity {
    /// Whether a turn is actually being handled. Older images do not report `turn_busy`, so
    /// their answer can only be the broader `busy` flag.
    pub fn turn_is_busy(&self) -> bool {
        self.turn_busy.unwrap_or(self.busy)
    }

    /// A fresh report that says no turn is running: the prompt is free for a replay.
    pub fn turn_idle_and_fresh(&self, now_ms: i64, max_age_ms: i64) -> bool {
        !self.turn_is_busy() && now_ms.saturating_sub(self.at_ms) <= max_age_ms
    }

    /// Whether a queued prompt may be submitted now.
    ///
    /// The current CLI reports `promptReady`, which is authoritative: it is false until a
    /// resumed session has finished loading and while a native prompt owns the screen, and it
    /// remains valid across a decision freeze (the process is paused, not repainting, and its
    /// prompt is still the same prompt when thawed). An image that predates the field only has
    /// the idle-and-fresh heuristic, which is kept for compatibility.
    pub fn ready_for_replay(&self, now_ms: i64, legacy_max_age_ms: i64) -> bool {
        match self.prompt_ready {
            Some(true) => !self.turn_is_busy(),
            Some(false) => false,
            None => self.turn_idle_and_fresh(now_ms, legacy_max_age_ms),
        }
    }

    /// Whether this report comes from an image that reports prompt readiness explicitly.
    pub fn reports_prompt_readiness(&self) -> bool {
        self.prompt_ready.is_some()
    }

    /// True while background subagents are running or the main session is waiting on their
    /// results. The main prompt may look ready in that state, but the work tree is not idle.
    pub fn agents_are_active(&self) -> bool {
        self.subagents_active.unwrap_or(0) > 0
            || self.active_status.as_deref() == Some("waiting_for_agent")
    }

    /// Whether a task-queue prompt may be submitted.
    ///
    /// Stricter than [`Self::ready_for_replay`]: a queue prompt starts a new batch of work, so
    /// it waits for the whole agent tree (main turn and any subagents) to be idle. A restored
    /// popup answer may still use `ready_for_replay` because it belongs to the turn that was
    /// waiting on the operator.
    pub fn ready_for_task_dispatch(&self, now_ms: i64, legacy_max_age_ms: i64) -> bool {
        self.ready_for_replay(now_ms, legacy_max_age_ms) && !self.agents_are_active()
    }
}

impl Broker {
    pub fn new(data_dir: &Path, project_id: &str) -> Self {
        let base = data_dir.join("projects").join(project_id);
        Self {
            dirs: BrokerDirs {
                requests: base.join("ipc").join("requests"),
                responses: base.join("ipc").join("responses"),
                state: base.join("state"),
            },
        }
    }

    pub fn from_dirs(dirs: BrokerDirs) -> Self {
        Self { dirs }
    }

    pub fn dirs(&self) -> &BrokerDirs {
        &self.dirs
    }

    pub fn ensure(&self) -> Result<()> {
        for dir in [&self.dirs.requests, &self.dirs.responses, &self.dirs.state] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    /// Where the patched CLI reports whether its prompt is waiting.
    ///
    /// It lives *inside* the request mount, under a directory rather than as a `*.json`
    /// file, so the request scanner ignores it: that scanner is looking for requests, and a
    /// report is not one. Keeping it in the existing writable channel means no second mount
    /// and no change to the "only requests are writable" rule.
    fn activity_dir(&self) -> PathBuf {
        self.dirs.requests.join("activity")
    }

    fn activity_path(&self) -> PathBuf {
        self.activity_dir().join("agent.json")
    }

    /// Read one bounded text file the sandbox controls. A symlink, directory, oversized file,
    /// non-UTF-8 content or NUL byte is "no report", never content.
    fn read_bounded_text(path: &Path, max_bytes: u64) -> Option<String> {
        let metadata = std::fs::symlink_metadata(path).ok()?;
        if !metadata.file_type().is_file() || metadata.len() > max_bytes {
            return None;
        }
        let raw = std::fs::read_to_string(path).ok()?;
        if raw.contains('\u{0}') {
            return None;
        }
        Some(raw)
    }

    /// Read the CLI's activity report, if it wrote a usable one.
    ///
    /// The sandbox controls this file, so the read is deliberately literal: a symlink, a
    /// directory, an oversized file or text that is not the expected object is "no report".
    /// The caller treats that as "do not pause", which is the safe direction -- an agent
    /// that cannot report cannot get its own container frozen by accident.
    pub fn read_activity(&self) -> Option<AgentActivity> {
        let raw = Self::read_bounded_text(&self.activity_path(), MAX_ACTIVITY_BYTES)?;
        serde_json::from_str(&raw).ok()
    }

    /// Remove the report at the start and end of a session, so a stale idle state from a
    /// previous CLI process cannot make a fresh sandbox look quiet before it has painted.
    pub fn clear_activity(&self) {
        let _ = std::fs::remove_file(self.activity_path());
    }

    /// Read the bounded agent-tree snapshot published by the patched CLI, together with a
    /// digest of the raw bytes so the watcher can tell when it changed.
    pub fn read_agents_snapshot(&self) -> Option<(u64, crate::agents::AgentsSnapshot)> {
        let raw = Self::read_bounded_text(
            &self.activity_dir().join("agents.json"),
            crate::agents::MAX_AGENTS_SNAPSHOT_BYTES,
        )?;
        let parsed: crate::agents::AgentsSnapshot = serde_json::from_str(&raw).ok()?;
        Some((
            crate::agents::digest_bytes(raw.as_bytes()),
            parsed.sanitized(),
        ))
    }

    /// Drop the previous CLI's agent snapshot before a fresh one starts.
    pub fn clear_agents_snapshot(&self) {
        let _ = std::fs::remove_file(self.activity_dir().join("agents.json"));
    }

    /// Read one session's bounded transcript feed. The requested id is validated before it is
    /// joined into a path and must match the id inside the snapshot.
    pub fn read_agent_feed(
        &self,
        session_id: &str,
    ) -> Option<crate::agents::AgentFeedSnapshot> {
        if !crate::agents::safe_session_id(session_id) {
            return None;
        }
        let path = self
            .activity_dir()
            .join("feeds")
            .join(format!("{session_id}.json"));
        let raw = Self::read_bounded_text(&path, crate::agents::MAX_AGENT_FEED_BYTES)?;
        let parsed: crate::agents::AgentFeedSnapshot = serde_json::from_str(&raw).ok()?;
        parsed.sanitized(session_id)
    }

    fn state_file(&self, name: &str) -> PathBuf {
        self.dirs.state.join(name)
    }

    fn read_state_list(path: &Path, max_bytes: u64) -> Vec<String> {
        let Ok(metadata) = std::fs::symlink_metadata(path) else {
            return Vec::new();
        };
        if !metadata.file_type().is_file() || metadata.len() > max_bytes {
            return Vec::new();
        }
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Vec::new();
        };
        if raw.contains('\u{0}') {
            return Vec::new();
        }
        serde_json::from_str::<Vec<String>>(&raw).unwrap_or_default()
    }

    /// Write a small host-side list durably. These files live in the project's `state`
    /// directory, which the sandbox sees read-only; they are not a request/answer channel.
    fn write_state_list(path: &Path, values: &[String]) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if values.is_empty() {
            let _ = std::fs::remove_file(path);
            return Ok(());
        }
        let tmp = path.with_extension("part");
        let text = serde_json::to_string_pretty(values)?;
        {
            let mut file = std::fs::File::create(&tmp)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
        }
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Ids of requests that were left unanswered when a session stopped.
    ///
    /// The request files themselves are the cache: this sidecar only says "this one was not
    /// answered, it was interrupted". It survives an app restart because it is written before
    /// the session's pending set is forgotten.
    pub fn deferred_ids(&self) -> HashSet<String> {
        Self::read_state_list(&self.state_file(DEFERRED_FILE), MAX_REQUEST_BYTES)
            .into_iter()
            .collect()
    }

    pub fn mark_deferred(&self, id: &str) -> Result<()> {
        if !is_safe_request_id(id) {
            return Ok(());
        }
        let mut ids = self.deferred_ids();
        if !ids.insert(id.to_string()) {
            return Ok(());
        }
        let mut sorted: Vec<String> = ids.into_iter().collect();
        sorted.sort();
        Self::write_state_list(&self.state_file(DEFERRED_FILE), &sorted)
    }

    /// Mark every request already in the spool as deferred.
    ///
    /// Called before a new CLI process starts. Any request file present at that moment belongs
    /// to an earlier process whose MCP call is gone. A clean stop writes the sidecar itself,
    /// but a crash or a killed app does not; without this mark the restored popup would be
    /// answered with no replay turn, and the conversation would silently stop. Answered
    /// requests are dropped by `scan` rather than marked.
    pub fn mark_open_deferred(&self) -> Result<usize> {
        let requests = self.scan();
        if requests.is_empty() {
            return Ok(0);
        }
        let mut ids = self.deferred_ids();
        let before = ids.len();
        for request in requests {
            ids.insert(request.id);
        }
        let added = ids.len() - before;
        if added == 0 {
            return Ok(0);
        }
        let mut sorted: Vec<String> = ids.into_iter().collect();
        sorted.sort();
        Self::write_state_list(&self.state_file(DEFERRED_FILE), &sorted)?;
        Ok(added)
    }

    pub fn clear_deferred(&self, id: &str) -> Result<()> {
        if !is_safe_request_id(id) {
            return Ok(());
        }
        let mut ids = self.deferred_ids();
        if !ids.remove(id) {
            return Ok(());
        }
        let mut sorted: Vec<String> = ids.into_iter().collect();
        sorted.sort();
        Self::write_state_list(&self.state_file(DEFERRED_FILE), &sorted)
    }

    /// Drop deferred marks whose request file is no longer in the spool.
    ///
    /// Best effort: an id without a request can no longer be re-announced, and keeping it
    /// would only grow the sidecar. A write failure leaves the old list in place.
    pub fn prune_deferred(&self, open: &HashSet<String>) {
        let ids = self.deferred_ids();
        if ids.iter().all(|id| open.contains(id)) {
            return;
        }
        let mut sorted: Vec<String> = ids
            .into_iter()
            .filter(|id| open.contains(id))
            .collect();
        sorted.sort();
        let _ = Self::write_state_list(&self.state_file(DEFERRED_FILE), &sorted);
    }

    /// Queue a prompt that will tell the resumed conversation how a restored popup was
    /// answered. It is flushed by the app once the CLI is running and at its prompt.
    pub fn queue_replay(&self, prompt: &str) -> Result<()> {
        let mut prompts = Self::read_state_list(&self.state_file(REPLAY_FILE), MAX_REPLAY_BYTES);
        prompts.push(prompt.to_string());
        if prompts.len() > MAX_REPLAY_PROMPTS {
            let excess = prompts.len() - MAX_REPLAY_PROMPTS;
            prompts.drain(0..excess);
        }
        Self::write_state_list(&self.state_file(REPLAY_FILE), &prompts)
    }

    pub fn has_replays(&self) -> bool {
        !Self::read_state_list(&self.state_file(REPLAY_FILE), MAX_REPLAY_BYTES).is_empty()
    }

    /// Take the queued prompts. Removing the file is what makes a flush at-most-once;
    /// a failed write requeues, and a crash before the write leaves them for the next Run.
    pub fn take_replays(&self) -> Vec<String> {
        let path = self.state_file(REPLAY_FILE);
        let prompts = Self::read_state_list(&path, MAX_REPLAY_BYTES);
        let _ = std::fs::remove_file(path);
        prompts
    }

    /// Whether the operator deliberately stopped the last agent run by hand.
    ///
    /// Stored on the host, outside the sandbox's writable spool: a manual stop must survive an
    /// app restart so the next launch does not turn it into an automatic `/continue`.
    pub fn manual_stop_set(&self) -> bool {
        !Self::read_state_list(&self.state_file(MANUAL_STOP_FILE), 128).is_empty()
    }

    /// Record a manual stop so the next start skips automatic continuation.
    pub fn mark_manual_stop(&self) -> Result<()> {
        Self::write_state_list(&self.state_file(MANUAL_STOP_FILE), &["1".to_string()])
    }

    /// Forget a manual stop once the operator submits new input or a replay is delivered.
    pub fn clear_manual_stop(&self) {
        let _ = std::fs::remove_file(self.state_file(MANUAL_STOP_FILE));
    }

    /// Ids of requests currently sitting in the spool.
    pub fn open_request_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .scan()
            .into_iter()
            .map(|request| request.id)
            .collect();
        ids.sort();
        ids
    }

    /// Read and validate everything in the request spool.
    pub fn scan(&self) -> Vec<PermissionRequest> {
        self.scan_detailed().0
    }

    /// Like [`Self::scan`], but also reports the files that were thrown away.
    pub fn scan_detailed(&self) -> (Vec<PermissionRequest>, Vec<RejectedRequest>) {
        let mut accepted = Vec::new();
        let mut rejected = Vec::new();
        let deferred = self.deferred_ids();

        let entries = match std::fs::read_dir(&self.dirs.requests) {
            Ok(entries) => entries,
            Err(_) => return (accepted, rejected),
        };

        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !is_request_file(&name) {
                // `.part` temporaries and anything else are not ours.
                continue;
            }
            match self.read_request(&entry.path(), &name) {
                Ok(mut request) => {
                    // A request that already has an answer is not open. That state is
                    // reachable without any bug in this build: `answer` writes the response
                    // and `clear_request` removes the request as a second step, so a crash
                    // between the two leaves a decided request on disk. Re-announcing it asks
                    // the operator to decide something they already decided -- and for a
                    // secret it meant the same dialog after every launch, which is exactly
                    // the loop a missing clear produced once. The answer is the truth; drop
                    // the file and do not surface it.
                    if self.has_answer(&request.id) {
                        self.clear_request(&request.id);
                        continue;
                    }
                    request.deferred = deferred.contains(&request.id);
                    accepted.push(request)
                }
                Err(reason) => rejected.push(RejectedRequest { file: name, reason: reason.to_string() }),
            }
        }

        // Every valid request file is "open" for the deferred sidecar, including the ones
        // beyond the display cap; pruning against the capped list would forget a real request.
        let open: HashSet<String> = accepted.iter().map(|request| request.id.clone()).collect();
        self.prune_deferred(&open);

        accepted.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        // Surface the oldest MAX_PENDING and report the rest as rejected so a
        // flood never buries the operator under dialogs.
        if accepted.len() > MAX_PENDING_REQUESTS {
            let overflow = accepted.split_off(MAX_PENDING_REQUESTS);
            for request in overflow {
                rejected.push(RejectedRequest {
                    file: request_file_name(&request.id),
                    reason: format!(
                        "more than {MAX_PENDING_REQUESTS} requests are already waiting for a decision"
                    ),
                });
            }
        }
        (accepted, rejected)
    }

    fn read_request(&self, path: &Path, name: &str) -> Result<PermissionRequest> {
        let metadata = std::fs::metadata(path)?;
        if metadata.len() > MAX_REQUEST_BYTES {
            return Err(SandboxError::Broker(format!(
                "request is {} bytes, which is larger than the {MAX_REQUEST_BYTES} byte limit",
                metadata.len()
            )));
        }
        if !metadata.is_file() {
            return Err(SandboxError::Broker("not a regular file".to_string()));
        }

        let raw = std::fs::read_to_string(path)?;
        let mut parsed: PermissionRequest = serde_json::from_str(&raw)
            .map_err(|err| SandboxError::Broker(format!("payload is not a valid request: {err}")))?;

        let stem = name.trim_end_matches(".json");
        if parsed.id != stem {
            return Err(SandboxError::Broker(format!(
                "the file is named '{stem}' but declares id '{}'; refusing a request whose identity disagrees with its name",
                parsed.id
            )));
        }
        if !is_safe_request_id(&parsed.id) {
            return Err(SandboxError::Broker(format!("unsafe request id '{}'", parsed.id)));
        }

        // The claimed path is only ever used to prefill a dialog, but a bogus
        // one would make the operator approve the wrong thing, so it is dropped
        // rather than shown when it is obviously not a host path.
        parsed.args = sanitize_args(parsed.args);
        // `deferred` is host state, set from the host-only sidecar after this parse. A
        // request file is writable by the sandbox and must not be able to claim it.
        parsed.deferred = false;

        Ok(parsed)
    }

    /// Whether this request already has an answer written.
    ///
    /// The answer and the removal of the request are two writes, so a request that has been
    /// decided can still be on disk. A reader that surfaces it would show a dialog for a
    /// decision that was already taken -- which is why [`Self::scan_detailed`] consults this
    /// and drops such a request instead of announcing it again.
    pub fn has_answer(&self, id: &str) -> bool {
        is_safe_request_id(id)
            && self.dirs.responses.join(response_file_name(id)).is_file()
    }

    /// Write the operator's decision. This is the *only* thing the sandbox is
    /// allowed to read from Deepsand, and it is always written here, on the
    /// host, after a human decision.
    pub fn answer(&self, response: &PermissionResponse) -> Result<()> {
        if !is_safe_request_id(&response.id) {
            return Err(SandboxError::Broker(format!(
                "refusing to answer a request with unsafe id '{}'",
                response.id
            )));
        }
        std::fs::create_dir_all(&self.dirs.responses)?;
        let target = self.dirs.responses.join(response_file_name(&response.id));
        let tmp = self
            .dirs
            .responses
            .join(format!(".{}.part", response.id.trim_start_matches("req_")));
        std::fs::write(&tmp, serde_json::to_string_pretty(response)?)?;
        std::fs::rename(&tmp, &target)?;
        Ok(())
    }

    /// Remove a request file once it has been answered, so the spool reflects
    /// reality and the sandbox's own `deepsand_check_request` polls correctly.
    pub fn clear_request(&self, id: &str) {
        if !is_safe_request_id(id) {
            return;
        }
        let _ = std::fs::remove_file(self.dirs.requests.join(request_file_name(id)));
    }

    pub fn clear_all_requests(&self) {
        if let Ok(entries) = std::fs::read_dir(&self.dirs.requests) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if is_request_file(&name) || name.ends_with(".part") {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
    }

    /// Delete answer files older than the newest `keep`, so the reply channel
    /// does not grow without bound across a long session.
    pub fn prune_responses(&self, keep: usize) {
        let Ok(entries) = std::fs::read_dir(&self.dirs.responses) else {
            return;
        };
        let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.ends_with(".json") {
                    return None;
                }
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, entry.path()))
            })
            .collect();
        if files.len() <= keep {
            return;
        }
        files.sort_by_key(|(modified, _)| *modified);
        let excess = files.len() - keep;
        for (_, path) in files.into_iter().take(excess) {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Write the task snapshot the bridge reads from the read-only state mount.
    ///
    /// Written whenever the operator or the agent changes the queue and at session start, so
    /// `deepsand_tasks_list` sees the live list rather than the list at container start.
    pub fn write_tasks_snapshot(
        &self,
        tasks: &[crate::tasks::TaskItem],
        default_completion_policy: crate::tasks::TaskCompletionPolicy,
    ) -> Result<()> {
        std::fs::create_dir_all(&self.dirs.state)?;
        write_json(
            &self.dirs.state.join("tasks.json"),
            &crate::tasks::TaskSnapshot::for_sandbox(tasks, default_completion_policy),
        )
    }

    /// Ask the patched CLI to switch the terminal's active session.
    ///
    /// The request lives in the host-writable, sandbox-read-only state mount, so the sandbox
    /// cannot drive the operator's view. The CLI validates the session against the live agent
    /// tree before switching; this is view-only and decides no permission.
    pub fn write_agent_focus(&self, seq: u64, session_id: &str) -> Result<()> {
        if !crate::agents::safe_session_id(session_id) {
            return Err(SandboxError::policy("a valid session id is required"));
        }
        let dir = self.dirs.state.join("agents");
        std::fs::create_dir_all(&dir)?;
        write_json(
            &dir.join("focus.json"),
            &serde_json::json!({ "v": 1, "seq": seq, "sessionId": session_id }),
        )
    }

    /// Forget a focus request when a session stops or a new CLI process starts.
    pub fn clear_agent_focus(&self) {
        let _ = std::fs::remove_file(self.dirs.state.join("agents").join("focus.json"));
    }

    fn task_action_dir(&self) -> PathBuf {
        self.dirs.requests.join("tasks")
    }

    fn task_result_dir(&self) -> PathBuf {
        self.dirs.responses.join("tasks")
    }

    /// Task action files the bridge has published, oldest-looking first by name.
    ///
    /// They live in a subdirectory of the writable request mount, just like the activity
    /// report, so the request scanner never mistakes one for a permission request.
    pub fn pending_task_actions(&self) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(self.task_action_dir()) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.ends_with(".json") || name.starts_with('.') {
                    return None;
                }
                if !entry.file_type().ok()?.is_file() {
                    return None;
                }
                Some(entry.path())
            })
            .collect();
        files.sort();
        files.truncate(64);
        files
    }

    /// Parse one task action file as hostile input. The identity has to match its file name,
    /// exactly as a permission request does, and the shape is small and strictly bounded.
    pub fn read_task_action(&self, path: &Path) -> Result<crate::tasks::TaskActionEnvelope> {
        let metadata = std::fs::symlink_metadata(path)?;
        if !metadata.file_type().is_file() {
            return Err(SandboxError::Broker(
                "task action is not a regular file".to_string(),
            ));
        }
        if metadata.len() > crate::tasks::MAX_TASK_ACTION_BYTES {
            return Err(SandboxError::Broker(format!(
                "task action is {} bytes, larger than the {} byte limit",
                metadata.len(),
                crate::tasks::MAX_TASK_ACTION_BYTES
            )));
        }
        let raw = std::fs::read_to_string(path)?;
        if raw.contains('\u{0}') {
            return Err(SandboxError::Broker(
                "task action contains NUL bytes".to_string(),
            ));
        }
        let action: crate::tasks::TaskActionEnvelope = serde_json::from_str(&raw)
            .map_err(|err| SandboxError::Broker(format!("task action is not valid JSON: {err}")))?;
        let stem = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.trim_end_matches(".json"))
            .unwrap_or_default();
        if action.id != stem {
            return Err(SandboxError::Broker(format!(
                "the file is named '{stem}' but declares id '{}'; refusing a task action whose identity disagrees with its name",
                action.id
            )));
        }
        if !crate::tasks::is_safe_action_id(&action.id) {
            return Err(SandboxError::Broker(format!(
                "unsafe task action id '{}'",
                action.id
            )));
        }
        if action.v > 1 {
            return Err(SandboxError::Broker(format!(
                "task action version {} is not supported",
                action.v
            )));
        }
        Ok(action)
    }

    pub fn clear_task_action(&self, path: &Path) {
        let _ = std::fs::remove_file(path);
    }

    /// Write the result of a task action into the read-only reply channel.
    ///
    /// Kept in a subdirectory so `prune_responses` and the bridge's request listing never
    /// mistake it for the answer to a permission request.
    pub fn write_task_action_result(
        &self,
        result: &crate::tasks::TaskActionResult,
    ) -> Result<()> {
        if !crate::tasks::is_safe_action_id(&result.id) {
            return Err(SandboxError::Broker(format!(
                "refusing to write a task result with unsafe id '{}'",
                result.id
            )));
        }
        std::fs::create_dir_all(self.task_result_dir())?;
        let target = self.task_result_dir().join(format!("{}.json", result.id));
        let tmp = self.task_result_dir().join(format!("{}.tmp", result.id));
        std::fs::write(&tmp, serde_json::to_string_pretty(result)?)?;
        std::fs::rename(&tmp, &target)?;
        Ok(())
    }

    fn task_suggestion_dir(&self) -> PathBuf {
        self.dirs.requests.join("suggestions")
    }

    /// One agent-suggested task set, validated as hostile input. Returns `None` for a missing,
    /// unsafe or malformed file so the window only ever receives bounded, parsed data.
    pub fn read_task_suggestion(&self, id: &str) -> Option<crate::tasks::TaskSuggestion> {
        if !crate::tasks::is_safe_suggestion_id(id) {
            return None;
        }
        let path = self.task_suggestion_dir().join(format!("{id}.json"));
        let metadata = std::fs::symlink_metadata(&path).ok()?;
        if !metadata.file_type().is_file()
            || metadata.len() > crate::tasks::MAX_TASK_SUGGESTION_BYTES
        {
            return None;
        }
        let raw = std::fs::read_to_string(&path).ok()?;
        crate::tasks::parse_suggestion(id, &raw).ok()
    }

    /// Every valid pending task suggestion, bounded and in a stable order.
    pub fn list_task_suggestions(&self) -> Vec<crate::tasks::TaskSuggestion> {
        let Ok(entries) = std::fs::read_dir(self.task_suggestion_dir()) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = entries
            .flatten()
            .filter_map(|entry| {
                if !entry.file_type().ok()?.is_file() {
                    return None;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let id = name.strip_suffix(".json")?.to_string();
                crate::tasks::is_safe_suggestion_id(&id).then_some(id)
            })
            .collect();
        ids.sort();
        ids.truncate(16);
        ids.into_iter()
            .filter_map(|id| self.read_task_suggestion(&id))
            .collect()
    }

    /// Remove a task suggestion file; returns whether a file was removed.
    pub fn clear_task_suggestion(&self, id: &str) -> bool {
        if !crate::tasks::is_safe_suggestion_id(id) {
            return false;
        }
        std::fs::remove_file(self.task_suggestion_dir().join(format!("{id}.json"))).is_ok()
    }

    /// A stable digest of the pending suggestions, so the watcher emits only on change.
    pub fn task_suggestions_digest(&self) -> Option<u64> {
        let list = self.list_task_suggestions();
        if list.is_empty() {
            return None;
        }
        let mut hash: u64 = 0xcbf29ce484222325;
        for suggestion in &list {
            if let Ok(bytes) = serde_json::to_vec(suggestion) {
                for byte in bytes {
                    hash ^= u64::from(byte);
                    hash = hash.wrapping_mul(0x100000001b3);
                }
            }
        }
        Some(hash)
    }

    /// Write what the sandbox is allowed to know about itself.
    pub fn write_snapshots(&self, sandbox: &SandboxSnapshot, grants: &GrantsSnapshot) -> Result<()> {
        std::fs::create_dir_all(&self.dirs.state)?;
        write_json(&self.dirs.state.join("sandbox.json"), sandbox)?;
        write_json(&self.dirs.state.join("grants.json"), grants)?;
        Ok(())
    }

    /// Tell a running sandbox whether it may ask for permissions.
    ///
    /// This patches the snapshot the bridge reads rather than rebuilding it, because the
    /// rest of that file describes the image that is actually running and the tools baked
    /// into it -- none of which the caller of this knows. Overwriting it with a
    /// freshly-built snapshot would replace those with guesses, so `deepsand_sandbox_info`
    /// would start lying about what is installed.
    ///
    /// Returns whether there was a snapshot to patch. A project that has never been
    /// planned has none, which is not an error: the flag is stored on the project and the
    /// next plan writes it.
    pub fn set_requests_enabled(&self, enabled: bool, message: &str) -> Result<bool> {
        let path = self.dirs.state.join("sandbox.json");
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Ok(false);
        };
        let Ok(mut snapshot) = serde_json::from_str::<SandboxSnapshot>(&raw) else {
            return Ok(false);
        };
        snapshot.requests_enabled = enabled;
        snapshot.requests_disabled_message = if enabled {
            String::new()
        } else {
            message.to_string()
        };
        write_json(&path, &snapshot)?;
        Ok(true)
    }

    /// Tell a running sandbox which presentation tools it may offer.
    ///
    /// Like [`Self::set_requests_enabled`], this patches only the flags: the rest of the
    /// snapshot describes the image that is actually running, and rebuilding it here would
    /// replace real tool and package lists with this process's guess. `None` leaves a flag
    /// alone, so turning one capability off cannot accidentally turn the other on.
    ///
    /// Returns whether there was a snapshot to patch. A project that has never been planned
    /// has none; the flag lives on the project and the next plan writes it.
    pub fn set_presentation_enabled(
        &self,
        present_html: Option<bool>,
        show_image: Option<bool>,
    ) -> Result<bool> {
        let path = self.dirs.state.join("sandbox.json");
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Ok(false);
        };
        let Ok(mut snapshot) = serde_json::from_str::<SandboxSnapshot>(&raw) else {
            return Ok(false);
        };
        if let Some(enabled) = present_html {
            snapshot.present_html_enabled = enabled;
        }
        if let Some(enabled) = show_image {
            snapshot.show_image_enabled = enabled;
        }
        write_json(&path, &snapshot)?;
        Ok(true)
    }

    /// Last `keep` audit lines for the diagnostics panel.
    pub fn tail_responses(&self, keep: usize) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(&self.dirs.responses) else {
            return Vec::new();
        };
        let mut lines: Vec<String> = entries
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
            .collect();
        if lines.len() > keep {
            lines = lines.split_off(lines.len() - keep);
        }
        lines
    }
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(value)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Prefixes that exist only *inside* the sandbox. A request naming one of these
/// as a host path is either confused or trying to prefill the dialog with
/// something the operator would misread.
const CONTAINER_PATH_PREFIXES: &[&str] = &[
    "/workspace",
    "/grants",
    "/deepsand",
    "/etc/deepsand",
    "/home/deepcode",
    "/usr/local/lib/deepsand",
];

/// True when a claimed path is one of the sandbox's own paths rather than a
/// path on the operator's machine.
pub fn is_container_path(path: &str) -> bool {
    let normalised = path.trim().replace('\\', "/");
    let normalised = normalised.trim_end_matches('/');
    CONTAINER_PATH_PREFIXES
        .iter()
        .any(|prefix| normalised == *prefix || normalised.starts_with(&format!("{prefix}/")))
}

/// Strip anything from a request payload that could mislead the operator.
fn sanitize_args(args: serde_json::Value) -> serde_json::Value {
    let serde_json::Value::Object(mut map) = args else {
        return serde_json::Value::Object(serde_json::Map::new());
    };

    let truncate = |value: &mut serde_json::Value, limit: usize| {
        if let serde_json::Value::String(text) = value {
            if text.contains('\u{0}') {
                *text = text.replace('\u{0}', "");
            }
            // Count characters, not bytes: a multi-byte path could otherwise
            // blow past the limit, and slicing by byte index could split a
            // character and panic.
            let length = text.chars().count();
            if length > limit {
                // Keep the tail - the interesting part of a path is at the end.
                let keep = limit.saturating_sub(1);
                let tail: String = text
                    .chars()
                    .rev()
                    .take(keep)
                    .collect::<Vec<char>>()
                    .into_iter()
                    .rev()
                    .collect();
                *text = format!("…{tail}");
            }
            *text = text.trim().to_string();
        }
    };

    for (key, limit) in [
        ("host_path", 1024usize),
        ("description", 512),
        ("purpose", 1024),
        ("kind", 16),
        ("access", 8),
    ] {
        if let Some(value) = map.get_mut(key) {
            truncate(value, limit);
        }
    }

    // A sandbox that writes "/workspace" or "/grants/x" into `host_path` is
    // either confused or trying to make the dialog prefill a container path.
    // Drop it so the operator sees an empty field and has to choose.
    //
    // Note this matches the *known container prefixes* rather than "any
    // absolute path": on Linux and macOS every legitimate host path is
    // absolute, so a blanket test would break the whole flow there.
    let drop_container_path = map
        .get("host_path")
        .and_then(|v| v.as_str())
        .is_some_and(is_container_path);
    if drop_container_path {
        map.remove("host_path");
    }

    for key in ["access", "kind"] {
        if let Some(value) = map.get(key).and_then(|v| v.as_str()) {
            let ok = match key {
                "access" => matches!(value, "read" | "write"),
                _ => matches!(value, "file" | "directory"),
            };
            if !ok {
                map.remove(key);
            }
        }
    }

    // Package names reach an `apt-get install` argument list, so only names that are
    // actually Debian package names survive. This is the dialog's copy of the rule; the
    // store enforces it again when the operator approves, because this pass exists to
    // keep the window from showing a name that could never be installed, not to decide
    // what gets installed.
    if let Some(value) = map.get("packages").cloned() {
        let offered: Vec<String> = match value {
            serde_json::Value::Array(items) => items
                .iter()
                .filter_map(|item| item.as_str())
                .map(str::to_string)
                .collect(),
            serde_json::Value::String(one) => vec![one],
            _ => Vec::new(),
        };
        let kept = crate::packages::normalise(&offered);
        if kept.is_empty() {
            map.remove("packages");
        } else {
            map.insert(
                "packages".to_string(),
                serde_json::Value::Array(
                    kept.into_iter().map(serde_json::Value::String).collect(),
                ),
            );
        }
    }

    serde_json::Value::Object(map)
}

/// Request identifiers are generated by the bridge, but the file could have
/// been written by anything inside the sandbox, so the shape is enforced.
pub fn is_safe_request_id(id: &str) -> bool {
    let body = match id.strip_prefix("req_") {
        Some(body) => body,
        None => return false,
    };
    !body.is_empty()
        && id.len() <= MAX_REQUEST_ID_LEN
        && body.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub fn is_request_file(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".json") else {
        return false;
    };
    if name.starts_with('.') {
        return false;
    }
    is_safe_request_id(stem)
}

pub fn request_file_name(id: &str) -> String {
    format!("{id}.json")
}

pub fn response_file_name(id: &str) -> String {
    format!("{id}.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Access, PermissionResponse, RequestKind};

    struct Fixture {
        dir: PathBuf,
        broker: Broker,
    }

    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir()
                .join(format!("deepsand-broker-{}", uuid::Uuid::new_v4()));
            let broker = Broker::new(&dir, "p1");
            broker.ensure().unwrap();
            Self { dir, broker }
        }

        fn write_request(&self, id: &str, kind: &str, host_path: Option<&str>) -> PathBuf {
            let mut args = serde_json::json!({
                "purpose": "to finish the task",
            });
            if let Some(path) = host_path {
                args["host_path"] = serde_json::Value::String(path.into());
            }
            // No `token`: the protocol does not carry one any more, because nothing ever
            // checked it and a credential-shaped field implies a control that is not there.
            let payload = serde_json::json!({
                "v": 1,
                "id": id,
                "kind": kind,
                "project": "p1",
                "workspace": "/workspace",
                "args": args,
                "created_at": crate::iso_from_ms(crate::now_ms()),
            });
            let path = self.broker.dirs().requests.join(format!("{id}.json"));
            std::fs::write(&path, serde_json::to_string(&payload).unwrap()).unwrap();
            path
        }

        fn write_raw(&self, name: &str, contents: &str) -> PathBuf {
            let path = self.broker.dirs().requests.join(name);
            std::fs::write(&path, contents).unwrap();
            path
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn request_ids_must_be_well_formed() {
        assert!(is_safe_request_id("req_mv42fxlf_8f4ca4d6ca7e"));
        assert!(!is_safe_request_id("req_"));
        assert!(!is_safe_request_id("mv42fxlf"));
        assert!(!is_safe_request_id("req_../../etc/passwd"));
        assert!(!is_safe_request_id("req_../evil"));
        assert!(!is_safe_request_id("req_UPPER"));
        assert!(!is_safe_request_id("req_a/b"));
        assert!(!is_safe_request_id("req_a\\b"));
        assert!(!is_safe_request_id(&format!("req_{}", "a".repeat(200))));
    }

    #[test]
    fn request_files_are_recognised_by_name_only() {
        assert!(is_request_file("req_abc_123.json"));
        assert!(!is_request_file("req_abc_123.json.part"));
        assert!(!is_request_file(".req_abc.part"));
        assert!(!is_request_file("sandbox.json"));
        assert!(!is_request_file("req_bad!.json"));
        assert!(!is_request_file("../../../etc/passwd"));
        assert!(!is_request_file("req_ok.txt"));
    }

    #[test]
    fn a_well_formed_request_is_accepted() {
        let fixture = Fixture::new();
        fixture.write_request("req_aaa_1111", "directory_access", Some("/home/me/notes"));

        let requests = fixture.broker.scan();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert_eq!(request.kind, RequestKind::DirectoryAccess);
        assert_eq!(request.claimed_host_path(), Some("/home/me/notes"));
        assert_eq!(request.requested_access(), Access::ReadOnly, "read is the safe default");
        assert_eq!(request.purpose().as_deref(), Some("to finish the task"));
    }

    #[test]
    fn an_id_that_disagrees_with_the_file_name_is_rejected() {
        let fixture = Fixture::new();
        fixture.write_raw(
            "req_bbb_2222.json",
            &serde_json::json!({
                "id": "req_someone_else",
                "kind": "directory_access",
                "args": {}
            })
            .to_string(),
        );
        let (accepted, rejected) = fixture.broker.scan_detailed();
        assert!(accepted.is_empty());
        assert_eq!(rejected.len(), 1);
        assert!(rejected[0].reason.contains("disagrees with its name"), "{}", rejected[0].reason);
    }

    #[test]
    fn hostile_file_names_never_reach_the_filesystem() {
        let fixture = Fixture::new();
        // A file literally named with traversal characters cannot be created on
        // a sane filesystem, so the interesting case is the *id* inside a
        // legitimately named file.
        fixture.write_raw(
            "req_ccc_3333.json",
            &serde_json::json!({
                "id": "req_ccc_3333",
                "kind": "directory_access",
                "args": { "host_path": "../../../../etc/shadow" }
            })
            .to_string(),
        );
        // That parses (the traversal is data, not a path operation) but the
        // broker never uses it as a path: it is only ever shown to a human.
        let requests = fixture.broker.scan();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].claimed_host_path(), Some("../../../../etc/shadow"));

        // Answering must still resolve to a file inside the responses dir.
        fixture.broker.answer(&PermissionResponse::deny("req_ccc_3333", "no")).unwrap();
        let written = fixture.broker.dirs().responses.join("req_ccc_3333.json");
        assert!(written.exists());
        let canonical = std::fs::canonicalize(&written).unwrap();
        let responses_root = std::fs::canonicalize(fixture.broker.dirs().responses.clone()).unwrap();
        assert!(canonical.starts_with(&responses_root));
    }

    #[test]
    fn an_unsafe_id_cannot_be_answered() {
        let fixture = Fixture::new();
        let err = fixture
            .broker
            .answer(&PermissionResponse::deny("req_../escape", "no"))
            .unwrap_err();
        assert!(err.to_string().contains("unsafe id"), "{err}");
        assert!(!fixture.broker.dirs().responses.join("..").join("escape.json").exists());
    }

    /// A request that survived a session stop is only "restored" when the host-side sidecar
    /// says so; the request file itself is sandbox-writable and cannot claim it.
    #[test]
    fn a_deferred_request_is_marked_by_the_host_and_pruned_when_it_disappears() {
        let fixture = Fixture::new();
        let id = "req_deferred_1";
        let path = fixture.write_request(id, "network_access", None);
        fixture.broker.mark_deferred(id).unwrap();

        let requests = fixture.broker.scan();
        assert_eq!(requests.len(), 1);
        assert!(requests[0].deferred, "the host mark is what marks it restored");

        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        value["deferred"] = serde_json::json!(true);
        std::fs::write(&path, value.to_string()).unwrap();
        fixture.broker.clear_deferred(id).unwrap();
        let requests = fixture.broker.scan();
        assert!(
            !requests[0].deferred,
            "a request file writable by the sandbox must not be able to claim it was deferred"
        );

        fixture.broker.mark_deferred(id).unwrap();
        std::fs::remove_file(&path).unwrap();
        let _ = fixture.broker.scan();
        assert!(
            fixture.broker.deferred_ids().is_empty(),
            "a mark whose request file is gone cannot announce anything and is pruned"
        );
    }

    #[test]
    fn every_request_already_in_the_spool_is_deferred_when_a_new_cli_starts() {
        let fixture = Fixture::new();
        let id = "req_restored_1";
        fixture.write_request(id, "network_access", None);

        assert_eq!(
            fixture.broker.mark_open_deferred().unwrap(),
            1,
            "a request without a sidecar mark is still from an earlier CLI process"
        );
        assert!(
            fixture.broker.scan()[0].deferred,
            "the next CLI's restored popup has to queue a replay when answered"
        );
        assert_eq!(
            fixture.broker.mark_open_deferred().unwrap(),
            0,
            "marking the same restored request twice is a no-op"
        );

        // An answered request is not kept alive by the broad mark: scan drops it.
        fixture
            .broker
            .answer(&PermissionResponse::deny(id, "no"))
            .unwrap();
        assert!(fixture.broker.scan().is_empty());
        assert!(fixture.broker.deferred_ids().is_empty());
    }

    #[test]
    fn an_activity_report_that_predates_turn_busy_falls_back_to_busy() {
        let older: AgentActivity =
            serde_json::from_str(r#"{"v":1,"busy":true,"sinceMs":1,"atMs":1000}"#).unwrap();
        assert!(older.turn_is_busy());
        assert!(!older.turn_idle_and_fresh(2000, 30_000));

        // Background processes set busy, but not turnBusy: a replay prompt may still run.
        let with_background: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":true,"turnBusy":false,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(with_background.busy);
        assert!(!with_background.turn_is_busy());
        assert!(with_background.turn_idle_and_fresh(2000, 30_000));
        assert!(
            !with_background.turn_idle_and_fresh(40_000, 30_000),
            "a stale report is not readiness"
        );

        let handling: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":true,"turnBusy":true,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(handling.turn_is_busy());
    }

    /// `promptReady` is authoritative for a queued replay: a loaded prompt stays ready across
    /// a decision freeze (the report is simply not refreshed while the container is paused),
    /// while a busy turn or a native prompt form is not ready even if the report looks fresh.
    #[test]
    fn a_prompt_readiness_report_is_authoritative_for_replays() {
        let ready: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":false,"turnBusy":false,"promptReady":true,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(ready.reports_prompt_readiness());
        assert!(
            ready.ready_for_replay(10_000_000, 30_000),
            "a paused, loaded prompt is still ready when thawed"
        );

        let busy: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":true,"turnBusy":true,"promptReady":true,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(
            !busy.ready_for_replay(2000, 30_000),
            "a running turn is never ready for another prompt"
        );

        let modal: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":false,"turnBusy":false,"promptReady":false,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(
            !modal.ready_for_replay(2000, 30_000),
            "a native question or permission prompt owns the screen"
        );

        let legacy: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":false,"turnBusy":false,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(!legacy.reports_prompt_readiness());
        assert!(legacy.ready_for_replay(2000, 30_000));
        assert!(
            !legacy.ready_for_replay(40_000, 30_000),
            "an old image still needs its idle report to be fresh"
        );
    }

    /// A main prompt that looks ready while background subagents are still running is not
    /// idle for a new task-queue batch. The stricter task-dispatch readiness holds until the
    /// whole agent tree is idle; older reports without the fields keep their old answer.
    #[test]
    fn active_subagents_hold_back_a_task_queue_prompt() {
        let waiting: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":true,"turnBusy":true,"promptReady":false,"activeStatus":"waiting_for_agent","subagentsActive":2,"contextTokens":3400,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert_eq!(waiting.active_status.as_deref(), Some("waiting_for_agent"));
        assert_eq!(waiting.subagents_active, Some(2));
        assert_eq!(waiting.context_tokens, Some(3400));
        assert!(waiting.agents_are_active());
        assert!(!waiting.ready_for_task_dispatch(2000, 30_000));

        let done: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":false,"turnBusy":false,"promptReady":true,"activeStatus":"completed","subagentsActive":0,"contextTokens":1200,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(!done.agents_are_active());
        assert!(done.ready_for_task_dispatch(2000, 30_000));

        let legacy: AgentActivity = serde_json::from_str(
            r#"{"v":1,"busy":false,"turnBusy":false,"promptReady":true,"sinceMs":1,"atMs":1000}"#,
        )
        .unwrap();
        assert!(!legacy.agents_are_active());
        assert!(legacy.ready_for_task_dispatch(2000, 30_000));
    }

    #[test]
    fn a_manual_stop_marker_survives_a_restart_and_is_cleared_explicitly() {
        let fixture = Fixture::new();
        assert!(!fixture.broker.manual_stop_set());
        fixture.broker.mark_manual_stop().unwrap();
        assert!(fixture.broker.manual_stop_set());

        let reopened = Broker::from_dirs(fixture.broker.dirs().clone());
        assert!(
            reopened.manual_stop_set(),
            "the marker lives on the host so a new app process still knows about the stop"
        );
        reopened.clear_manual_stop();
        assert!(!fixture.broker.manual_stop_set());
    }

    #[test]
    fn replay_prompts_are_queued_and_taken_once() {
        let fixture = Fixture::new();
        assert!(!fixture.broker.has_replays());
        fixture.broker.queue_replay("one").unwrap();
        fixture.broker.queue_replay("two").unwrap();
        assert!(fixture.broker.has_replays());
        assert_eq!(
            fixture.broker.take_replays(),
            vec!["one".to_string(), "two".to_string()]
        );
        assert!(
            !fixture.broker.has_replays(),
            "taking the prompts is what makes the flush at-most-once"
        );
    }

    #[test]
    fn an_oversized_request_is_rejected() {
        let fixture = Fixture::new();
        let huge = "x".repeat((MAX_REQUEST_BYTES as usize) + 16);
        fixture.write_raw(
            "req_big_1.json",
            &serde_json::json!({ "id": "req_big_1", "kind": "directory_access", "args": { "purpose": huge } })
                .to_string(),
        );
        let (accepted, rejected) = fixture.broker.scan_detailed();
        assert!(accepted.is_empty());
        assert!(rejected[0].reason.contains("larger than"), "{}", rejected[0].reason);
    }

    #[test]
    fn unparseable_and_unknown_kinds_are_rejected_without_crashing() {
        let fixture = Fixture::new();
        fixture.write_raw("req_bad_1.json", "{ not json");
        fixture.write_raw(
            "req_bad_2.json",
            &serde_json::json!({ "id": "req_bad_2", "kind": "give_me_root", "args": {} }).to_string(),
        );
        let (accepted, rejected) = fixture.broker.scan_detailed();
        assert!(accepted.is_empty());
        assert_eq!(rejected.len(), 2);
    }

    #[test]
    fn a_claimed_container_path_is_dropped_so_it_cannot_prefill_the_dialog() {
        let fixture = Fixture::new();
        for evil in ["/workspace/../etc", "/grants/other", "/deepsand/state"] {
            let id = format!("req_p_{}", evil.replace(['/', '.'], ""));
            fixture.write_request(&id, "directory_access", Some(evil));
            let requests = fixture.broker.scan();
            let request = requests.iter().find(|r| r.id == id).unwrap();
            assert_eq!(request.claimed_host_path(), None, "{evil} should have been dropped");
        }
    }

    #[test]
    fn a_claimed_host_path_keeps_its_tail_when_absurdly_long() {
        let fixture = Fixture::new();
        let long = format!("C:\\{}", "a".repeat(5000));
        fixture.write_request("req_long_1", "directory_access", Some(&long));
        let request = fixture.broker.scan().into_iter().next().unwrap();
        let claimed = request.claimed_host_path().unwrap();
        assert!(claimed.chars().count() <= 1024, "length was {}", claimed.chars().count());
        assert!(claimed.starts_with('…'));
    }

    #[test]
    fn a_path_that_only_looks_like_a_container_path_is_kept() {
        // Regression guard: on Linux and macOS every legitimate host path is
        // absolute, so a naive "starts with /" rule would discard all of them.
        for fine in [
            "/srv/data/brand",
            "/home/me/notes",
            "/workspace-notes",
            "/deepsandy",
            "C:\\Users\\me\\Documents\\brand",
            "D:/work/brand",
        ] {
            let fixture = Fixture::new();
            fixture.write_request("req_ok_1", "directory_access", Some(fine));
            let request = fixture.broker.scan().into_iter().next().unwrap();
            assert_eq!(request.claimed_host_path(), Some(fine), "{fine} should have been kept");
        }
    }

    #[test]
    fn a_phone_book_of_requests_cannot_bury_the_operator() {
        let fixture = Fixture::new();
        for index in 0..(MAX_PENDING_REQUESTS + 10) {
            fixture.write_request(
                &format!("req_flood_{index:03}"),
                "directory_access",
                Some("/home/me/x"),
            );
        }
        let (accepted, rejected) = fixture.broker.scan_detailed();
        assert_eq!(accepted.len(), MAX_PENDING_REQUESTS);
        assert_eq!(rejected.len(), 10);
        assert!(rejected[0].reason.contains("already waiting"), "{}", rejected[0].reason);
    }

    #[test]
    fn answering_writes_a_response_the_sandbox_can_read() {
        let fixture = Fixture::new();
        fixture.write_request("req_ddd_4444", "directory_access", Some("/home/me/brand"));

        fixture
            .broker
            .answer(&PermissionResponse::allow(
                "req_ddd_4444",
                "granted, be careful",
                Some(GrantSpec {
                    host_path: "/home/me/brand".into(),
                    container_path: "/grants/brand".into(),
                    access: Access::ReadWrite,
                }),
                true,
            ))
            .unwrap();

        let text = std::fs::read_to_string(fixture.broker.dirs().responses.join("req_ddd_4444.json")).unwrap();
        let parsed: PermissionResponse = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.decision, "allow");
        assert!(parsed.restart_required);
        assert_eq!(parsed.grant.as_ref().unwrap().container_path, "/grants/brand");

        // A partial write must never be observable.
        assert!(!fixture.broker.dirs().responses.join(".ddd_4444.part").exists());
    }

    /// A request with an answer is not open, and reading the spool is what enforces it.
    ///
    /// Answering is two writes -- the response, then the removal -- so a crash between them,
    /// or a caller that only does the first, leaves a decided request on disk. Surfacing it
    /// asks the operator to decide something they already decided; for a secret that was the
    /// same dialog after every launch. The answer is the truth, so the scan drops the file.
    #[test]
    fn a_request_that_already_has_an_answer_is_not_announced_again() {
        let fixture = Fixture::new();
        let path = fixture.write_request("req_ddd_5555", "secret", None);
        fixture
            .broker
            .answer(&PermissionResponse::deny(
                "req_ddd_5555",
                "FIREBASE_SERVICE_ACCOUNT_JSON was approved without a value",
            ))
            .unwrap();

        assert!(
            fixture.broker.has_answer("req_ddd_5555"),
            "the response is on disk, so this request is decided"
        );
        assert!(
            fixture.broker.scan().is_empty(),
            "a decided request must not reach the operator's screen again"
        );
        assert!(
            !path.exists(),
            "and the leftover request file is removed rather than ignored for ever"
        );
    }

    /// The spool cannot tell a request the bridge wrote from one the agent wrote, so the
    /// operator's decision is the whole control. That makes "a decision is required" an
    /// invariant rather than a UI detail: surfacing a request must never answer it, or a
    /// forged request becomes a silent grant.
    #[test]
    fn a_request_is_never_answered_without_an_explicit_decision() {
        let fixture = Fixture::new();
        fixture.write_request("req_fff_6666", "directory_access", Some("/home/me/secrets"));
        let response = fixture.broker.dirs().responses.join("req_fff_6666.json");

        // Reading the queue is what the dialog does. It is not a decision.
        let pending = fixture.broker.scan();
        assert_eq!(pending.len(), 1);
        assert!(
            !response.exists(),
            "showing a request to the operator must not answer it"
        );

        // Writing snapshots, clearing and answering other ids are also not decisions.
        fixture.broker.clear_request("req_nothing_0000");
        fixture.broker.prune_responses(1);
        assert!(!response.exists(), "nothing short of an answer may grant anything");

        // Only an explicit answer produces a response the sandbox can read.
        fixture
            .broker
            .answer(&PermissionResponse::deny("req_fff_6666", "not this one"))
            .unwrap();
        let parsed: PermissionResponse =
            serde_json::from_str(&std::fs::read_to_string(&response).unwrap()).unwrap();
        assert_eq!(parsed.decision, "deny");
        assert!(parsed.grant.is_none());
    }

    #[test]
    fn clearing_a_request_makes_the_sandbox_see_it_as_answered() {
        let fixture = Fixture::new();
        fixture.write_request("req_eee_5555", "locate_resource", None);
        assert_eq!(fixture.broker.open_request_ids(), vec!["req_eee_5555".to_string()]);

        fixture.broker.answer(&PermissionResponse::deny("req_eee_5555", "no")).unwrap();
        fixture.broker.clear_request("req_eee_5555");

        assert!(fixture.broker.open_request_ids().is_empty());
        assert!(!fixture.broker.dirs().requests.join("req_eee_5555.json").exists());
        assert!(fixture.broker.dirs().responses.join("req_eee_5555.json").exists());
    }

    #[test]
    fn clearing_is_safe_for_ids_that_could_escape_the_spool() {
        let fixture = Fixture::new();
        let outside = fixture.dir.join("outside.json");
        std::fs::write(&outside, "keep me").unwrap();
        fixture.broker.clear_request("req_../../outside");
        assert!(outside.exists(), "a traversal id must not delete anything");
    }

    #[test]
    fn responses_are_pruned_to_a_bounded_number() {
        let fixture = Fixture::new();
        for index in 0..12 {
            let id = format!("req_prune_{index:03}");
            fixture.broker.answer(&PermissionResponse::deny(&id, "no")).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        fixture.broker.prune_responses(5);
        let remaining: Vec<String> = std::fs::read_dir(&fixture.broker.dirs().responses)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(remaining.len(), 5, "{remaining:?}");
        // The newest survive.
        assert!(remaining.contains(&"req_prune_011.json".to_string()));
    }

    #[test]
    fn snapshots_describe_the_sandbox_to_itself() {
        let fixture = Fixture::new();
        let project = Project {
            disabled_secrets: Vec::new(),
            id: "p1".into(),
            name: "my-website".into(),
            slug: "my-website".into(),
            root_dir: "/tmp/ws".into(),
            created_at_ms: 0,
            network: NetworkPolicy::Internet,
            limits: Default::default(),
            credentials: Default::default(),
            deepcode_mode: Default::default(),
            allowed_roots: vec![],
            blocked_paths: vec![],
            blocked_hosts: vec![],
            requests_enabled: true,
            present_html: false,
            show_image: false,
            resume_on_launch: false,
            auto_continue_on_start: Default::default(),
            was_running: false,
            notes: String::new(),
            reasoning_effort: Default::default(),
            tools: None,
            tool_modes: Default::default(),
            tool_modes_initialized: false,
            packages: Vec::new(),
            user_prompt_mode: Default::default(),
            user_prompt: String::new(),
            tasks: Vec::new(),
        };
        let sandbox = crate::settings::build_sandbox_snapshot(
            &project,
            &[],
            &project.network,
            vec!["req_open_1".into()],
            vec!["note".into()],
            &Default::default(),
        );
        let grants = crate::settings::build_grants_snapshot(&project, &[]);
        fixture.broker.write_snapshots(&sandbox, &grants).unwrap();

        let text = std::fs::read_to_string(fixture.broker.dirs().state.join("sandbox.json")).unwrap();
        let parsed: SandboxSnapshot = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.network_mode, "internet");
        assert_eq!(parsed.workspace_mount, "/workspace");
        assert_eq!(parsed.open_requests, vec!["req_open_1".to_string()]);
        assert!(fixture.broker.dirs().state.join("grants.json").exists());
    }

    /// Turning requests off has to reach a sandbox that is already running, and it has to
    /// do it without rewriting the parts of the snapshot that describe the running image:
    /// a rebuilt snapshot would replace the real tool list with this process's guess.
    #[test]
    fn turning_requests_off_patches_the_running_sandbox_and_leaves_the_rest_alone() {
        let fixture = Fixture::new();
        let project = Project {
            disabled_secrets: Vec::new(),
            id: "p1".into(),
            name: "my-website".into(),
            slug: "my-website".into(),
            root_dir: "/tmp/ws".into(),
            created_at_ms: 0,
            network: NetworkPolicy::Internet,
            limits: Default::default(),
            credentials: Default::default(),
            deepcode_mode: Default::default(),
            allowed_roots: vec![],
            blocked_paths: vec![],
            blocked_hosts: vec![],
            requests_enabled: true,
            present_html: false,
            show_image: false,
            resume_on_launch: false,
            auto_continue_on_start: Default::default(),
            was_running: false,
            notes: String::new(),
            reasoning_effort: Default::default(),
            tools: None,
            tool_modes: Default::default(),
            tool_modes_initialized: false,
            packages: Vec::new(),
            user_prompt_mode: Default::default(),
            user_prompt: String::new(),
            tasks: Vec::new(),
        };
        let mut sandbox = crate::settings::build_sandbox_snapshot(
            &project,
            &[],
            &project.network,
            vec!["req_open_1".into()],
            vec!["note".into()],
            &Default::default(),
        );
        // Something only the running image knows, which a rebuilt snapshot would lose.
        sandbox.image = "deepsand/runtime:0.1.0-tabc-rev".into();
        sandbox.tools = vec!["node".into(), "python".into()];
        let grants = crate::settings::build_grants_snapshot(&project, &[]);
        fixture.broker.write_snapshots(&sandbox, &grants).unwrap();

        let patched = fixture
            .broker
            .set_requests_enabled(false, "requests are off now")
            .unwrap();
        assert!(patched, "there was a snapshot to patch");

        let text = std::fs::read_to_string(fixture.broker.dirs().state.join("sandbox.json")).unwrap();
        let parsed: SandboxSnapshot = serde_json::from_str(&text).unwrap();
        assert!(!parsed.requests_enabled);
        assert_eq!(parsed.requests_disabled_message, "requests are off now");
        // Everything else survived.
        assert_eq!(parsed.image, "deepsand/runtime:0.1.0-tabc-rev");
        assert_eq!(parsed.tools, vec!["node".to_string(), "python".to_string()]);
        assert!(
            !parsed.tool_catalogue.is_empty(),
            "the catalogue has to survive a live settings patch, or deepsand_list_tools would go \
             blank until the next restart"
        );
        assert_eq!(parsed.open_requests, vec!["req_open_1".to_string()]);
        assert_eq!(parsed.notes, vec!["note".to_string()]);

        // ...and turning it back on clears the message rather than leaving a stale one.
        assert!(fixture.broker.set_requests_enabled(true, "ignored").unwrap());
        let text = std::fs::read_to_string(fixture.broker.dirs().state.join("sandbox.json")).unwrap();
        let parsed: SandboxSnapshot = serde_json::from_str(&text).unwrap();
        assert!(parsed.requests_enabled);
        assert!(parsed.requests_disabled_message.is_empty());
    }

    /// A project that has never been planned has no snapshot, and asking to patch one must
    /// not be an error: the flag lives on the project and the next plan writes it out.
    #[test]
    fn patching_a_snapshot_that_is_not_there_is_not_an_error() {
        let fixture = Fixture::new();
        assert!(!fixture.broker.set_requests_enabled(false, "off").unwrap());
    }

    #[test]
    fn a_spool_that_does_not_exist_scans_as_empty_rather_than_failing() {
        let dir = std::env::temp_dir()
            .join(format!("deepsand-broker-missing-{}", uuid::Uuid::new_v4()));
        let broker = Broker::new(&dir, "ghost");
        assert!(broker.scan().is_empty());
        assert!(broker.open_request_ids().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_passes_through_valid_choices() {
        let args = serde_json::json!({
            "host_path": "C:\\Users\\me\\brand",
            "purpose": "palette",
            "access": "write",
            "kind": "file",
        });
        let clean = sanitize_args(args);
        assert_eq!(clean["access"], "write");
        assert_eq!(clean["kind"], "file");
        assert_eq!(clean["host_path"], "C:\\Users\\me\\brand");

        // Invalid enumerations are removed rather than coerced.
        let dirty = sanitize_args(serde_json::json!({
            "access": "root",
            "kind": "everything",
        }));
        assert!(dirty.get("access").is_none());
        assert!(dirty.get("kind").is_none());
    }

    /// Package names end up in an `apt-get install` argument list, so whatever is not a
    /// Debian package name is dropped before the dialog exists. The operator sees what
    /// would be installed rather than what the sandbox typed, and an apt option can never
    /// be approved into the build.
    #[test]
    fn only_real_package_names_survive_sanitising() {
        let clean = sanitize_args(serde_json::json!({
            "packages": ["JQ", "graphviz", "--option", "jq=1.6", "-x", "libpq-dev"],
            "purpose": "graph",
        }));
        assert_eq!(
            clean["packages"],
            serde_json::json!(["graphviz", "jq", "libpq-dev"]),
            "valid names survive, lower-cased and ordered; options and version pins do not"
        );

        // A request left with nothing installable has no package list at all, so an empty
        // grant cannot be approved by accident.
        let empty = sanitize_args(serde_json::json!({ "packages": ["--help", " "] }));
        assert!(empty.get("packages").is_none());
    }

    /// The activity report is a hint, so it is read literally and anything odd is "no
    /// report". The host then does not pause, which is the safe direction.
    #[test]
    fn an_activity_report_is_read_and_a_useless_one_is_refused() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("activity");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("agent.json");
        std::fs::write(
            &path,
            serde_json::to_string(&serde_json::json!({
                "v": 1,
                "busy": false,
                "sinceMs": 100,
                "atMs": 200,
                "pid": 7
            }))
            .unwrap(),
        )
        .unwrap();

        let report = fixture.broker.read_activity().expect("a valid report is read");
        assert!(!report.busy);
        assert_eq!(report.since_ms, 100);
        assert_eq!(report.at_ms, 200);
        assert_eq!(report.pid, Some(7));

        // A directory where the file should be is not a report.
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir_all(&path).unwrap();
        assert!(fixture.broker.read_activity().is_none());
        std::fs::remove_dir_all(&path).unwrap();

        // Nor is a file larger than the fixed budget.
        std::fs::write(&path, "x".repeat((MAX_ACTIVITY_BYTES as usize) + 1)).unwrap();
        assert!(fixture.broker.read_activity().is_none());

        fixture.broker.clear_activity();
        assert!(!path.exists(), "clearing removes the report a new session must not inherit");
    }

    /// The activity directory lives inside the writable request mount, so the request scanner
    /// has to ignore it. Otherwise every heartbeat would surface as a malformed request.
    #[test]
    fn an_activity_directory_is_not_a_request() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("activity");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("agent.json"), "{}").unwrap();

        let (requests, rejected) = fixture.broker.scan_detailed();
        assert!(requests.is_empty());
        assert!(rejected.is_empty(), "the heartbeat is not a rejected request");
    }

    /// Task actions travel through a subdirectory of the same spool, with a result written
    /// to a matching subdirectory of the reply channel. They are data, never dialogs.
    #[test]
    fn a_task_action_round_trips_through_its_own_subdirectory() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("tasks");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("taskact_ok_1.json");
        std::fs::write(
            &path,
            r#"{"v":1,"id":"taskact_ok_1","action":"ask","task_id":"task_1","question":"Why?"}"#,
        )
        .unwrap();

        let listed = fixture.broker.pending_task_actions();
        assert_eq!(listed.len(), 1);
        let action = fixture.broker.read_task_action(&listed[0]).unwrap();
        assert_eq!(action.action, "ask");
        assert_eq!(action.task_id, "task_1");
        assert_eq!(action.question, "Why?");

        let result = crate::tasks::TaskActionResult::ok("taskact_ok_1", Some("task_1".into()));
        fixture.broker.write_task_action_result(&result).unwrap();
        assert!(fixture
            .broker
            .dirs()
            .responses
            .join("tasks")
            .join("taskact_ok_1.json")
            .is_file());

        fixture.broker.clear_task_action(&listed[0]);
        assert!(!path.exists());
        let (requests, rejected) = fixture.broker.scan_detailed();
        assert!(requests.is_empty());
        assert!(rejected.is_empty(), "a task action is not a permission request");
    }

    #[test]
    fn a_task_action_must_match_its_file_name_and_stay_small() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("tasks");
        std::fs::create_dir_all(&dir).unwrap();

        let mismatch = dir.join("taskact_one.json");
        std::fs::write(
            &mismatch,
            r#"{"v":1,"id":"taskact_two","action":"complete","task_id":"task_1"}"#,
        )
        .unwrap();
        let err = fixture.broker.read_task_action(&mismatch).unwrap_err();
        assert!(err.to_string().contains("disagrees with its name"), "{err}");

        let unsafe_id = dir.join("bad.json");
        std::fs::write(
            &unsafe_id,
            r#"{"v":1,"id":"bad","action":"complete","task_id":"task_1"}"#,
        )
        .unwrap();
        let err = fixture.broker.read_task_action(&unsafe_id).unwrap_err();
        assert!(err.to_string().contains("unsafe task action id"), "{err}");

        let oversized = dir.join("taskact_big.json");
        std::fs::write(&oversized, "x".repeat((crate::tasks::MAX_TASK_ACTION_BYTES as usize) + 1))
            .unwrap();
        let err = fixture.broker.read_task_action(&oversized).unwrap_err();
        assert!(err.to_string().contains("larger than"), "{err}");

        let as_dir = dir.join("taskact_dir.json");
        std::fs::create_dir_all(&as_dir).unwrap();
        let err = fixture.broker.read_task_action(&as_dir).unwrap_err();
        assert!(err.to_string().contains("not a regular file"), "{err}");
    }

    /// The bridge reads this snapshot live from the read-only state mount; its shape is the
    /// contract the task tools render.
    #[test]
    fn the_task_snapshot_carries_the_queue_the_bridge_reads() {
        let fixture = Fixture::new();
        let task = crate::tasks::TaskItem {
            id: "task_1".into(),
            text: "Do the thing".into(),
            auto_submit: true,
            completion_policy: None,
            status: crate::tasks::TaskStatus::Waiting,
            question: "Which branch?".into(),
            answer: String::new(),
            claimed_by: String::new(),
            result: String::new(),
            skipped: false,
            review_declined: false,
            attachments: Vec::new(),
            updated_at_ms: None,
            created_at_ms: 10,
            submitted_at_ms: Some(20),
            completed_at_ms: None,
        };
        fixture
            .broker
            .write_tasks_snapshot(
                &[task],
                crate::tasks::TaskCompletionPolicy::ImageApproval,
            )
            .unwrap();
        let raw = std::fs::read_to_string(
            fixture.broker.dirs().state.join("tasks.json"),
        )
        .unwrap();
        let snapshot: crate::tasks::TaskSnapshot = serde_json::from_str(&raw).unwrap();
        assert_eq!(snapshot.tasks.len(), 1);
        assert_eq!(snapshot.tasks[0].question, "Which branch?");
        assert_eq!(snapshot.tasks[0].status, crate::tasks::TaskStatus::Waiting);
        assert_eq!(
            snapshot.default_completion_policy,
            crate::tasks::TaskCompletionPolicy::ImageApproval,
            "the sandbox snapshot has to carry the global default"
        );
        assert_eq!(
            snapshot.tasks[0].completion_policy, None,
            "a task without an override has to show that it inherits the default"
        );
    }

    #[test]
    fn a_task_snapshot_never_carries_the_host_attachment_path() {
        let fixture = Fixture::new();
        let task = crate::tasks::TaskItem {
            id: "task_2".into(),
            text: "Inspect the file".into(),
            auto_submit: true,
            completion_policy: None,
            status: crate::tasks::TaskStatus::Pending,
            question: String::new(),
            answer: String::new(),
            claimed_by: String::new(),
            result: String::new(),
            skipped: false,
            review_declined: false,
            attachments: vec![
                crate::tasks::TaskAttachment {
                    path: "C:\\Users\\operator\\secret-notes.txt".into(),
                    name: "secret-notes.txt".into(),
                    is_dir: false,
                    sandbox_path: Some("/tmp/deepsand-incoming/secret-notes.txt".into()),
                },
                crate::tasks::TaskAttachment {
                    path: "C:\\Users\\operator\\pending.bin".into(),
                    name: "pending.bin".into(),
                    is_dir: false,
                    sandbox_path: None,
                },
            ],
            updated_at_ms: None,
            created_at_ms: 10,
            submitted_at_ms: None,
            completed_at_ms: None,
        };
        fixture
            .broker
            .write_tasks_snapshot(&[task], crate::tasks::TaskCompletionPolicy::Silent)
            .unwrap();
        let raw = std::fs::read_to_string(
            fixture.broker.dirs().state.join("tasks.json"),
        )
        .unwrap();
        assert!(!raw.contains("operator"), "host attachment path leaked: {raw}");
        assert!(
            !raw.contains("Users"),
            "no directory component of a host attachment path may reach the sandbox: {raw}"
        );
        let snapshot: crate::tasks::TaskSnapshot = serde_json::from_str(&raw).unwrap();
        assert_eq!(snapshot.tasks[0].attachments.len(), 1);
        assert_eq!(
            snapshot.tasks[0].attachments[0].sandbox_path.as_deref(),
            Some("/tmp/deepsand-incoming/secret-notes.txt")
        );
    }

    #[test]
    fn task_suggestions_are_read_bounded_and_cleared() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("suggestions");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("sug_ok_1.json"),
            serde_json::json!({
                "v": 1,
                "id": "sug_ok_1",
                "title": "Next steps",
                "purpose": "Cover the gaps",
                "tasks": [{ "text": "Add a test", "note": "for the crash" }]
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.join("sug_bad_2.json"),
            serde_json::json!({
                "v": 1,
                "id": "sug_other",
                "purpose": "wrong id",
                "tasks": [{ "text": "x" }]
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(dir.join("not-a-suggestion.json"), "{}").unwrap();

        let list = fixture.broker.list_task_suggestions();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "sug_ok_1");
        assert_eq!(list[0].tasks[0].note, "for the crash");
        assert!(fixture.broker.read_task_suggestion("sug_ok_1").is_some());
        assert!(fixture.broker.read_task_suggestion("../sug_ok_1").is_none());
        assert!(fixture.broker.task_suggestions_digest().is_some());
        assert!(fixture.broker.clear_task_suggestion("sug_ok_1"));
        assert!(fixture.broker.list_task_suggestions().is_empty());
        assert!(fixture.broker.task_suggestions_digest().is_none());
    }

    /// The agent snapshot is untrusted text written by the sandbox. It is bounded, sanitized,
    /// and its digest tells the watcher when the graph changed.
    #[test]
    fn the_agent_snapshot_is_read_bounded_and_digested() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("activity");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("agents.json");
        std::fs::write(
            &path,
            serde_json::json!({
                "v": 1,
                "rootSessionId": "11111111-1111-1111-1111-111111111111",
                "activeSessionId": "22222222-2222-2222-2222-222222222222",
                "activeStatus": "processing",
                "updatedAtMs": 100,
                "agents": [
                    {
                        "sessionId": "11111111-1111-1111-1111-111111111111",
                        "name": "lead",
                        "depth": 0,
                        "description": "Main agent",
                        "status": "waiting_for_agent"
                    },
                    {
                        "sessionId": "22222222-2222-2222-2222-222222222222",
                        "parentSessionId": "11111111-1111-1111-1111-111111111111",
                        "rootSessionId": "11111111-1111-1111-1111-111111111111",
                        "name": "agent-1",
                        "depth": 1,
                        "description": "Audit the renderer",
                        "status": "ask_permission",
                        "activeTokens": 42,
                        "attention": "permission"
                    },
                    {"sessionId": "../../escape", "name": "bad"}
                ]
            })
            .to_string(),
        )
        .unwrap();
        let (digest, snapshot) = fixture.broker.read_agents_snapshot().expect("snapshot");
        assert_eq!(snapshot.agents.len(), 2);
        assert_eq!(snapshot.agents[1].attention.as_deref(), Some("permission"));
        assert_eq!(snapshot.agents[1].active_tokens, Some(42));

        std::fs::write(&path, "{\"v\":1,\"activeStatus\":\"completed\",\"agents\":[]}").unwrap();
        let (next_digest, _) = fixture.broker.read_agents_snapshot().expect("snapshot");
        assert_ne!(digest, next_digest);

        std::fs::write(
            &path,
            "x".repeat((crate::agents::MAX_AGENTS_SNAPSHOT_BYTES as usize) + 1),
        )
        .unwrap();
        assert!(fixture.broker.read_agents_snapshot().is_none());
    }

    #[test]
    fn an_agent_feed_is_only_read_for_its_own_safe_session_id() {
        let fixture = Fixture::new();
        let dir = fixture.broker.dirs().requests.join("activity").join("feeds");
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, session: &str| {
            std::fs::write(
                dir.join(format!("{name}.json")),
                serde_json::json!({
                    "v": 1,
                    "sessionId": session,
                    "updatedAtMs": 5,
                    "events": [
                        {"id":"m1","role":"assistant","kind":"assistant","text":"hello"},
                        {"id":"m2","role":"tool","kind":"tool","text":"ok","toolName":"bash"}
                    ]
                })
                .to_string(),
            )
            .unwrap();
        };
        write("session-a", "session-a");
        write("session-b", "session-a");
        let feed = fixture
            .broker
            .read_agent_feed("session-a")
            .expect("matching feed");
        assert_eq!(feed.events.len(), 2);
        assert_eq!(feed.events[1].tool_name.as_deref(), Some("bash"));
        assert!(
            fixture.broker.read_agent_feed("session-b").is_none(),
            "content naming another session is refused"
        );
        assert!(fixture.broker.read_agent_feed("../session-a").is_none());
    }

    #[test]
    fn a_focus_request_is_written_to_the_read_only_state_mount() {
        let fixture = Fixture::new();
        fixture
            .broker
            .write_agent_focus(7, "22222222-2222-2222-2222-222222222222")
            .unwrap();
        let path = fixture
            .broker
            .dirs()
            .state
            .join("agents")
            .join("focus.json");
        let raw: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(raw["seq"], 7);
        assert_eq!(raw["sessionId"], "22222222-2222-2222-2222-222222222222");
        assert!(fixture.broker.write_agent_focus(8, "../escape").is_err());
        fixture.broker.clear_agent_focus();
        assert!(!path.exists());
    }
}
