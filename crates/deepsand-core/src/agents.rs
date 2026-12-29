//! Bounded views of the agent tree and its live transcript feed.
//!
//! DeepCode runs subagents as sessions inside one CLI process. The patched CLI publishes a
//! small snapshot of that tree and a bounded recent-message feed into the already-writable
//! request mount, under a directory the request scanner ignores:
//!
//! ```text
//!   /deepsand/ipc/requests/activity/agents.json
//!   /deepsand/ipc/requests/activity/feeds/<sessionId>.json
//! ```
//!
//! These files are produced by the sandbox, so everything here is treated as untrusted data:
//! sizes and identifiers are capped, unknown values are dropped, and nothing in this module can
//! authorise a permission, mount or network rule. The UI uses the data only to draw the agent
//! graph and read-only transcript panes.

use serde::{Deserialize, Serialize};

/// Ceiling on the tree snapshot. Eight active children with short summaries fit several times.
pub const MAX_AGENTS_SNAPSHOT_BYTES: u64 = 128 * 1024;
/// Ceiling on one transcript feed snapshot.
pub const MAX_AGENT_FEED_BYTES: u64 = 256 * 1024;
/// Longest list of agents the graph will render; extras are dropped.
pub const MAX_AGENTS: usize = 64;
/// How many recent feed events one snapshot may carry.
pub const MAX_FEED_EVENTS: usize = 120;
pub const MAX_AGENT_NAME_CHARS: usize = 120;
pub const MAX_AGENT_DESCRIPTION_CHARS: usize = 500;
pub const MAX_AGENT_STATUS_CHARS: usize = 32;
pub const MAX_AGENT_SUMMARY_CHARS: usize = 1200;
pub const MAX_FEED_TEXT_CHARS: usize = 4000;

/// A DeepCode session id (UUID) or another short opaque id. Kept to characters that are safe
/// in a file name and in a JSON payload; nothing in this module turns it into a host path.
pub fn safe_session_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

fn clip(value: String, max_chars: usize) -> String {
    let cleaned = value.replace('\0', "");
    let trimmed = cleaned.trim();
    let count = trimmed.chars().count();
    if count <= max_chars {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn clip_opt(value: Option<String>, max_chars: usize) -> Option<String> {
    value
        .map(|text| clip(text, max_chars))
        .filter(|text| !text.is_empty())
}

/// One node in the active agent tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentNode {
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_session_id: Option<String>,
    pub name: String,
    pub depth: u32,
    pub description: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant_reply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// `permission` or `question` when the agent is blocked on the operator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<String>,
}

/// The snapshot of the active tree published by the CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentsSnapshot {
    pub v: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at_ms: Option<i64>,
    pub agents: Vec<AgentNode>,
}

impl AgentsSnapshot {
    /// Drop anything that does not have the shape the UI expects, and bound every string.
    pub fn sanitized(mut self) -> Self {
        self.v = 1;
        self.root_session_id = self
            .root_session_id
            .filter(|id| safe_session_id(id));
        self.active_session_id = self
            .active_session_id
            .filter(|id| safe_session_id(id));
        self.active_status = clip_opt(self.active_status, MAX_AGENT_STATUS_CHARS);
        self.agents.retain(|agent| safe_session_id(&agent.session_id));
        self.agents.truncate(MAX_AGENTS);
        for agent in &mut self.agents {
            agent.parent_session_id = agent
                .parent_session_id
                .take()
                .filter(|id| safe_session_id(id));
            agent.root_session_id = agent
                .root_session_id
                .take()
                .filter(|id| safe_session_id(id));
            agent.name = {
                let name = clip(std::mem::take(&mut agent.name), MAX_AGENT_NAME_CHARS);
                if name.is_empty() {
                    "agent".to_string()
                } else {
                    name
                }
            };
            agent.description = clip(std::mem::take(&mut agent.description), MAX_AGENT_DESCRIPTION_CHARS);
            agent.status = {
                let status = clip(std::mem::take(&mut agent.status), MAX_AGENT_STATUS_CHARS);
                if status.is_empty() {
                    "pending".to_string()
                } else {
                    status
                }
            };
            agent.update_time = clip_opt(agent.update_time.take(), 80);
            agent.summary = clip_opt(agent.summary.take(), MAX_AGENT_SUMMARY_CHARS);
            agent.assistant_reply = clip_opt(agent.assistant_reply.take(), MAX_AGENT_SUMMARY_CHARS);
            agent.tool = clip_opt(agent.tool.take(), MAX_AGENT_STATUS_CHARS);
            agent.attention = match agent.attention.as_deref() {
                Some("permission") => Some("permission".to_string()),
                Some("question") => Some("question".to_string()),
                _ => None,
            };
            agent.depth = agent.depth.min(8);
            agent.active_tokens = agent.active_tokens.map(|tokens| tokens.min(1_000_000_000));
        }
        self
    }
}

/// One event in a transcript pane. Text is already bounded and never contains image payloads.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentFeedEvent {
    pub id: String,
    pub role: String,
    pub kind: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

/// The bounded recent transcript of one agent session.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentFeedSnapshot {
    pub v: u32,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at_ms: Option<i64>,
    pub events: Vec<AgentFeedEvent>,
}

impl AgentFeedSnapshot {
    /// Validate the snapshot against the session that was requested and cap every field.
    pub fn sanitized(mut self, expected_session_id: &str) -> Option<Self> {
        if self.session_id != expected_session_id {
            return None;
        }
        self.v = 1;
        for event in &mut self.events {
            event.id = clip(std::mem::take(&mut event.id), 80);
            event.role = match event.role.as_str() {
                "user" => "user".to_string(),
                "assistant" => "assistant".to_string(),
                "tool" => "tool".to_string(),
                _ => "system".to_string(),
            };
            event.kind = clip(std::mem::take(&mut event.kind), 32);
            if event.kind.is_empty() {
                event.kind = if event.role == "tool" {
                    "tool".to_string()
                } else {
                    event.role.clone()
                };
            }
            event.text = clip(std::mem::take(&mut event.text), MAX_FEED_TEXT_CHARS);
            event.tool_name = clip_opt(event.tool_name.take(), 80);
            event.at = clip_opt(event.at.take(), 40);
        }
        if self.events.len() > MAX_FEED_EVENTS {
            let keep_from = self.events.len() - MAX_FEED_EVENTS;
            self.events.drain(0..keep_from);
        }
        Some(self)
    }
}

/// A stable-enough digest for deciding whether a newly read snapshot changed. Not security.
pub fn digest_bytes(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_is_bounded_and_drops_unsafe_identifiers() {
        let long = "x".repeat(MAX_AGENT_DESCRIPTION_CHARS + 50);
        let snapshot = AgentsSnapshot {
            v: 9,
            root_session_id: Some("lead-session".into()),
            active_session_id: Some("../bad".into()),
            active_status: Some("processing".into()),
            updated_at_ms: Some(1),
            agents: vec![
                AgentNode {
                    session_id: "child-session".into(),
                    parent_session_id: Some("lead-session".into()),
                    root_session_id: Some("lead-session".into()),
                    name: "agent-1".into(),
                    depth: 99,
                    description: long,
                    status: "processing".into(),
                    active_tokens: Some(42),
                    update_time: None,
                    summary: None,
                    assistant_reply: Some("nul\0inside".into()),
                    tool: Some("bash".into()),
                    attention: Some("permission".into()),
                },
                AgentNode {
                    session_id: "../../escape".into(),
                    ..AgentNode::default()
                },
            ],
        }
        .sanitized();
        assert_eq!(snapshot.active_session_id, None);
        assert_eq!(snapshot.agents.len(), 1);
        let agent = &snapshot.agents[0];
        assert_eq!(agent.depth, 8);
        assert_eq!(agent.description.chars().count(), MAX_AGENT_DESCRIPTION_CHARS);
        assert_eq!(agent.assistant_reply.as_deref(), Some("nulinside"));
        assert_eq!(agent.attention.as_deref(), Some("permission"));
    }

    #[test]
    fn a_feed_must_match_its_session_and_is_capped() {
        let events: Vec<AgentFeedEvent> = (0..(MAX_FEED_EVENTS + 10))
            .map(|index| AgentFeedEvent {
                id: format!("m{index}"),
                role: "tool".into(),
                kind: "tool".into(),
                text: "x".repeat(MAX_FEED_TEXT_CHARS + 30),
                tool_name: Some("bash".into()),
                at: Some("2026-01-01T00:00:00Z".into()),
            })
            .collect();
        let feed = AgentFeedSnapshot {
            v: 1,
            session_id: "agent-session".into(),
            updated_at_ms: Some(1),
            events,
        };
        assert!(feed.clone().sanitized("someone-else").is_none());
        let bounded = feed.sanitized("agent-session").unwrap();
        assert_eq!(bounded.events.len(), MAX_FEED_EVENTS);
        assert_eq!(bounded.events[0].id, "m10");
        assert_eq!(
            bounded.events[0].text.chars().count(),
            MAX_FEED_TEXT_CHARS
        );
    }

    #[test]
    fn a_valid_session_id_is_not_a_path() {
        assert!(safe_session_id("123e4567-e89b-12d3-a456-426614174000"));
        assert!(safe_session_id("task_abc"));
        assert!(!safe_session_id(""));
        assert!(!safe_session_id("../escape"));
        assert!(!safe_session_id("a/b"));
        assert!(!safe_session_id(&"x".repeat(81)));
    }
}
