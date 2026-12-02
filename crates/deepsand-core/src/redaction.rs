//! Exact-value redaction for text that leaves the host.
//!
//! This is accident reduction, not a confidentiality boundary. A secret can be split,
//! encoded, hashed or reconstructed around an exact matcher, and a malicious process that
//! has the value can always use it directly. What this removes is the common accident:
//! a token echoed into a command, a `.env` file attached to a conversation, or a key
//! printed by the agent and carried into a model request.
//!
//! The matcher deliberately works on **known values**, never on entropy or guesses. A
//! false positive here changes text the model or a tool was meant to see, so the rule is
//! one stored value at a time, longest first, plus the encodings that occur by accident
//! (JSON escaping and URL form encoding).

use std::collections::BTreeSet;

/// The marker written in place of a value. It is deliberately understandable to a model:
/// the model should know that content was removed, rather than thinking the value is empty.
pub const PLACEHOLDER: &str = "[SECRET REDACTED]";

/// Values shorter than this are not matched. A four-character value would redact ordinary
/// words; a short password is a case where exact matching cannot be both safe and useful.
pub const MIN_SECRET_LEN: usize = 8;

/// A compiled set of values and their accidental encodings.
#[derive(Debug, Clone, Default)]
pub struct Redactor {
    variants: Vec<String>,
}

impl Redactor {
    /// Build a matcher from stored values. Duplicates and short values are dropped.
    pub fn new(values: impl IntoIterator<Item = String>) -> Self {
        let mut variants = BTreeSet::new();
        for value in values {
            if value.chars().count() < MIN_SECRET_LEN {
                continue;
            }
            variants.insert(value.clone());
            if let Ok(quoted) = serde_json::to_string(&value) {
                // The body of a JSON string literal, without the surrounding quotes.
                if quoted.len() >= 2 {
                    variants.insert(quoted[1..quoted.len() - 1].to_string());
                }
            }
            let encoded = percent_encode(&value, false);
            if encoded != value {
                variants.insert(encoded);
            }
            let form = percent_encode(&value, true);
            if form != value {
                variants.insert(form);
            }
        }
        let mut variants: Vec<String> = variants.into_iter().collect();
        // Longest first: a value that contains another must be replaced before its suffix.
        variants.sort_by_key(|value| std::cmp::Reverse(value.chars().count()));
        variants.retain(|value| !value.is_empty());
        Self { variants }
    }

    pub fn is_empty(&self) -> bool {
        self.variants.is_empty()
    }

    /// Replace every known value and return the text with the number of replacements.
    pub fn redact_count(&self, text: &str) -> (String, usize) {
        if self.variants.is_empty() {
            return (text.to_string(), 0);
        }
        let mut out = text.to_string();
        let mut count = 0;
        for variant in &self.variants {
            let hits = out.matches(variant).count();
            if hits == 0 {
                continue;
            }
            count += hits;
            out = out.replace(variant, PLACEHOLDER);
        }
        (out, count)
    }

    pub fn redact(&self, text: &str) -> String {
        self.redact_count(text).0
    }

    /// Redact a text file's bytes, or return `None` when the bytes are not safe to treat as
    /// UTF-8 text or no value was found.
    ///
    /// NUL bytes are not content here: a file with them is binary, and replacing a string
    /// inside it would corrupt it rather than protect it.
    pub fn redact_bytes(&self, bytes: &[u8]) -> Option<Vec<u8>> {
        if bytes.contains(&0) {
            return None;
        }
        let text = std::str::from_utf8(bytes).ok()?;
        let (redacted, count) = self.redact_count(text);
        (count > 0).then(|| redacted.into_bytes())
    }
}

/// Percent-encode for a URL (`%20`) or a form body (`+` for a space).
///
/// The unreserved set is RFC 3986's. This is intentionally small and dependency-free; it
/// covers the two encodings that appear when a secret is pasted into a URL or a form.
fn percent_encode(value: &str, plus_for_space: bool) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else if byte == b' ' && plus_for_space {
            out.push('+');
        } else {
            out.push('%');
            out.push_str(&format!("{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_value_is_removed_from_text() {
        let redactor = Redactor::new(vec!["sk_live_supersecret".to_string()]);
        let text = "curl -H 'Authorization: Bearer sk_live_supersecret'";
        let (out, count) = redactor.redact_count(text);
        assert_eq!(count, 1);
        assert!(!out.contains("sk_live_supersecret"));
        assert!(out.contains(PLACEHOLDER));
    }

    #[test]
    fn ordinary_text_is_untouched() {
        let redactor = Redactor::new(vec!["sk_live_supersecret".to_string()]);
        assert_eq!(redactor.redact("npm install react"), "npm install react");
    }

    #[test]
    fn short_values_are_not_matched() {
        let redactor = Redactor::new(vec!["abc123".to_string()]);
        assert!(redactor.is_empty());
        assert_eq!(redactor.redact("abc123"), "abc123");
    }

    #[test]
    fn the_longest_overlapping_value_wins() {
        let redactor = Redactor::new(vec![
            "abcdefghij".to_string(),
            "abcdefgh".to_string(),
        ]);
        let out = redactor.redact("token=abcdefghij");
        assert!(!out.contains("ghij"), "{out}");
        assert!(!out.contains("abcdefgh"), "{out}");
    }

    #[test]
    fn json_escaped_and_url_encoded_forms_are_removed() {
        let value = "key/with?symbols&spaces here";
        let redactor = Redactor::new(vec![value.to_string()]);
        let json = serde_json::to_string(&format!("value: {value}")).unwrap();
        assert!(!redactor.redact(&json).contains("key/with?symbols"));
        let encoded = percent_encode(value, false);
        assert!(!redactor.redact(&encoded).contains("key%2Fwith"));
    }

    #[test]
    fn binary_bytes_are_not_rewritten() {
        let redactor = Redactor::new(vec!["sk_live_supersecret".to_string()]);
        assert!(redactor.redact_bytes(b"sk_live_supersecret\0more").is_none());
        assert!(redactor.redact_bytes(&[0xff, 0xfe]).is_none());
    }

    #[test]
    fn text_bytes_are_rewritten_only_when_something_matched() {
        let redactor = Redactor::new(vec!["sk_live_supersecret".to_string()]);
        assert!(redactor.redact_bytes(b"ordinary text").is_none());
        let out = redactor.redact_bytes(b"token=sk_live_supersecret").unwrap();
        assert!(!String::from_utf8(out).unwrap().contains("sk_live_supersecret"));
    }
}
