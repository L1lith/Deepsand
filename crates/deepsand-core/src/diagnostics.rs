//! Project-level diagnostics that explain where a sandbox's time and memory go.
//!
//! Two host-side facts are cheap to measure and expensive to discover by surprise:
//!
//! * A project's own `AGENTS.md` is loaded into every model request, and it replaces the
//!   generated instructions Deepsand writes for the sandbox. A very large file is therefore a
//!   permanent tax on every turn.
//! * The container's memory and `/tmp` are fitted to the Docker engine's own VM memory by
//!   [`crate::docker_memory::fit_limits`]. A project that asks for 4 GB inside a 3 GB engine
//!   silently gets less than half of that, which matters most for rendering and browser work.
//!
//! Nothing here changes a policy. It reports what the existing policy will actually do and
//! what the project is asking the model to carry, so the window can show it before a task
//! stalls or a sandbox is killed.

use crate::docker_memory;
use crate::model::ResourceLimits;
use std::path::Path;

/// The size above which a project's own instruction file is called out as expensive.
///
/// 64 KiB is roughly 16,000 estimated tokens: already a substantial part of a request, and a
/// file that reaches this size is almost always reference material that can load on demand.
pub const INSTRUCTION_WARN_BYTES: u64 = 64 * 1024;

/// The rough bytes-per-token ratio used for the estimate.
///
/// Deliberately an estimate rather than a tokenizer: the host does not carry the model's
/// tokenizer, and the point is to catch an order-of-magnitude problem (a 470 KB instruction
/// file) rather than to predict a bill. Four bytes per token is the usual English/code average.
pub const ESTIMATED_BYTES_PER_TOKEN: u64 = 4;

/// A project instruction file that DeepCode will load, and how expensive it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionDiagnostic {
    /// The path DeepCode prefers, in the project-relative spelling it uses.
    pub path: String,
    /// The file's size on disk.
    pub bytes: u64,
    /// A rough token estimate derived from the byte count.
    pub estimated_tokens: u64,
    /// True when the file exceeds [`INSTRUCTION_WARN_BYTES`].
    pub over_budget: bool,
}

impl InstructionDiagnostic {
    /// A sentence for the start log and plan preview, or `None` when the file is small enough.
    pub fn warning(&self) -> Option<String> {
        if !self.over_budget {
            return None;
        }
        Some(format!(
            "this project's {path} is {kb} KB (roughly {tokens} estimated tokens) and is loaded \
             into every model request; it also replaces the generated instructions Deepsand \
             would otherwise install. Move detailed reference material into docs/ or \
             .deepcode/skills/ and keep the file under {limit} KB.",
            path = self.path,
            kb = self.bytes.div_ceil(1024),
            tokens = self.estimated_tokens,
            limit = INSTRUCTION_WARN_BYTES / 1024,
        ))
    }
}

/// The project instruction file DeepCode will actually load, if the project ships one.
///
/// DeepCode's own precedence: `<project>/.deepcode/AGENTS.md` wins over `<project>/AGENTS.md`,
/// and either wins over the `~/.deepcode/AGENTS.md` Deepsand installs. Empty or whitespace-only
/// files are skipped, matching DeepCode's `readNonEmptyFile`. A file that cannot be read as
/// UTF-8 is not reported as active, again matching what the CLI would do.
pub fn instructions(root: &Path) -> Option<InstructionDiagnostic> {
    for (relative, display) in [
        (".deepcode/AGENTS.md", "./.deepcode/AGENTS.md"),
        ("AGENTS.md", "./AGENTS.md"),
    ] {
        let path = root.join(relative);
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let bytes = metadata.len();
        if bytes == 0 {
            continue;
        }
        // Match DeepCode's `readNonEmptyFile` for ordinary files. A very large file is not
        // read into the host just to confirm it is not whitespace: it is already far over
        // budget, and its size is the fact the warning needs.
        if bytes <= 1024 * 1024 {
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            if content.trim().is_empty() {
                continue;
            }
        }
        return Some(InstructionDiagnostic {
            path: display.to_string(),
            bytes,
            estimated_tokens: bytes.div_ceil(ESTIMATED_BYTES_PER_TOKEN),
            over_budget: bytes > INSTRUCTION_WARN_BYTES,
        });
    }
    None
}

/// The limits a project will actually run with, alongside what it asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct LimitsDiagnostic {
    pub requested_memory_mb: u64,
    pub requested_tmpfs_mb: u64,
    pub requested_cpus: f32,
    pub effective_memory_mb: u64,
    pub effective_tmpfs_mb: u64,
    pub effective_cpus: f32,
    /// `docker info`'s `MemTotal` in MiB, when the engine reported it.
    pub engine_memory_mb: Option<u64>,
    /// `docker info`'s `NCPU`, when the engine reported it.
    pub engine_cpus: Option<u32>,
    /// True when [`docker_memory::fit_limits`] reduced the requested memory or `/tmp`.
    pub reduced: bool,
    /// The same explanation the plan carries, when a limit was reduced.
    pub warning: Option<String>,
}

/// Fit a project's requested limits to the engine's memory, keeping the operator's CPU choice.
pub fn limits(
    requested: &ResourceLimits,
    engine_memory_mb: Option<u64>,
    engine_cpus: Option<u32>,
) -> LimitsDiagnostic {
    let fitted = docker_memory::fit_limits(requested, engine_memory_mb);
    let reduced = fitted.limits.memory_mb != requested.memory_mb
        || fitted.limits.tmpfs_mb != requested.tmpfs_mb;
    LimitsDiagnostic {
        requested_memory_mb: requested.memory_mb,
        requested_tmpfs_mb: requested.tmpfs_mb,
        requested_cpus: requested.cpus,
        effective_memory_mb: fitted.limits.memory_mb,
        effective_tmpfs_mb: fitted.limits.tmpfs_mb,
        effective_cpus: fitted.limits.cpus,
        engine_memory_mb,
        engine_cpus,
        reduced,
        warning: fitted.warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-diagnostics-{name}-{}-{}",
            std::process::id(),
            crate::now_ms()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        dir
    }

    #[test]
    fn deepcode_precedence_picks_the_active_instruction_file() {
        let root = scratch("precedence");
        std::fs::write(root.join("AGENTS.md"), "root instructions\n").unwrap();
        std::fs::create_dir_all(root.join(".deepcode")).unwrap();
        std::fs::write(root.join(".deepcode").join("AGENTS.md"), "deepcode instructions\n").unwrap();

        let found = instructions(&root).expect("an active instruction file");
        assert_eq!(found.path, "./.deepcode/AGENTS.md");
        assert_eq!(found.bytes, "deepcode instructions\n".len() as u64);

        std::fs::remove_file(root.join(".deepcode").join("AGENTS.md")).unwrap();
        let found = instructions(&root).expect("the root file is next");
        assert_eq!(found.path, "./AGENTS.md");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_empty_instruction_file_falls_back_to_the_next_candidate() {
        let root = scratch("empty");
        std::fs::create_dir_all(root.join(".deepcode")).unwrap();
        std::fs::write(root.join(".deepcode").join("AGENTS.md"), "  \n\t").unwrap();
        std::fs::write(root.join("AGENTS.md"), "real instructions\n").unwrap();

        let found = instructions(&root).expect("the non-empty candidate");
        assert_eq!(found.path, "./AGENTS.md");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_over_budget_instruction_file_warns_with_size_tokens_and_threshold() {
        let root = scratch("large");
        let content = "x".repeat((INSTRUCTION_WARN_BYTES + 1) as usize);
        std::fs::write(root.join("AGENTS.md"), &content).unwrap();

        let found = instructions(&root).expect("the large file");
        assert!(found.over_budget);
        assert_eq!(found.estimated_tokens, found.bytes.div_ceil(4));
        let warning = found.warning().expect("a warning");
        assert!(warning.contains("./AGENTS.md"), "{warning}");
        assert!(warning.contains("64 KB"), "{warning}");
        assert!(warning.contains("docs/ or .deepcode/skills/"), "{warning}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_small_instruction_file_does_not_warn() {
        let root = scratch("small");
        std::fs::write(root.join("AGENTS.md"), "keep it short\n").unwrap();
        let found = instructions(&root).expect("the small file");
        assert!(!found.over_budget);
        assert!(found.warning().is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn effective_limits_show_the_engine_clamp_and_vm_resources() {
        let requested = ResourceLimits {
            memory_mb: 4096,
            tmpfs_mb: 2048,
            cpus: 2.0,
            ..ResourceLimits::default()
        };
        let fitted = limits(&requested, Some(2936), Some(6));
        assert_eq!(fitted.requested_memory_mb, 4096);
        assert_eq!(fitted.effective_memory_mb, 2168);
        assert_eq!(fitted.effective_tmpfs_mb, 1084);
        assert_eq!(fitted.effective_cpus, 2.0);
        assert_eq!(fitted.engine_memory_mb, Some(2936));
        assert_eq!(fitted.engine_cpus, Some(6));
        assert!(fitted.reduced);
        assert!(fitted.warning.as_deref().unwrap_or_default().contains("2936"));
    }

    #[test]
    fn unknown_engine_memory_leaves_the_requested_limits_alone() {
        let requested = ResourceLimits::default();
        let fitted = limits(&requested, None, None);
        assert!(!fitted.reduced);
        assert_eq!(fitted.effective_memory_mb, requested.memory_mb);
        assert_eq!(fitted.effective_tmpfs_mb, requested.tmpfs_mb);
        assert!(fitted.warning.is_none());
    }
}
