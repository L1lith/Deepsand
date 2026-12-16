//! Host compatibility and stability evidence.
//!
//! Deepsand runs inside a container, and Docker Desktop runs that container inside a VM on
//! Windows. Neither layer can prevent the *host* from freezing, and a host freeze is not a
//! Deepsand error: it leaves no sandbox log, no useful Docker log tail and, unless the machine
//! bugchecked on the way down, no crash dump. What this module does is read the evidence the
//! operating system already keeps and say plainly what it means. It never decides whether a
//! project may run; it only tells the operator which part of the stack is unwell.

use std::process::Command;

/// The oldest Windows 10 build Docker Desktop supports.
///
/// Docker's current Windows requirements are Windows 10 22H2 (build 19044) or newer, or
/// Windows 11. An older build is not a warning about performance: Docker Desktop is simply
/// unsupported there, and the Hyper-V backend it may use has produced hard host freezes on
/// this machine (Kernel-Power 41 with no bugcheck, and one `0x101` clock-watchdog bugcheck).
pub const DOCKER_DESKTOP_MIN_WINDOWS_BUILD: u32 = 19_044;

/// What the host itself says about its compatibility and its recent stability.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostHealth {
    /// `CurrentBuildNumber` from the Windows registry, when it can be read.
    pub windows_build: Option<u32>,
    /// Boot times of recent Kernel-Power 41 records, newest first. Each one is the boot after
    /// a shutdown that did not complete cleanly.
    pub unexpected_boots: Vec<String>,
    /// The most recent WER bugcheck description, when the machine bugchecked instead of
    /// freezing outright.
    pub last_bugcheck: Option<String>,
}

impl HostHealth {
    /// Read the host's own evidence. Best effort: every part can fail without making the rest
    /// useless, and a failure is "not reported", never "the host is fine".
    pub fn read() -> Self {
        if !cfg!(windows) {
            return Self::default();
        }
        Self {
            windows_build: windows_build(),
            unexpected_boots: unexpected_boots(),
            last_bugcheck: last_bugcheck(),
        }
    }

    /// Whether this build is one Docker Desktop supports. `None` means the build could not be
    /// read, which is not a reason to accuse the host of being unsupported.
    pub fn docker_desktop_supported(&self) -> Option<bool> {
        self.windows_build
            .map(|build| build >= DOCKER_DESKTOP_MIN_WINDOWS_BUILD)
    }

    /// The sentences an operator should see. They are deliberately about the host, not about
    /// a sandbox: a project cannot cause a host freeze, and reporting one as a project failure
    /// sends the operator looking in the wrong place.
    pub fn warnings(&self) -> Vec<String> {
        let mut out = Vec::new();

        if let Some(build) = self.windows_build {
            if build < DOCKER_DESKTOP_MIN_WINDOWS_BUILD {
                out.push(format!(
                    "this is Windows build {build}; Docker Desktop requires build \
                     {DOCKER_DESKTOP_MIN_WINDOWS_BUILD} (Windows 10 22H2) or newer, and is \
                     unsupported below it. Upgrade Windows before relying on Docker. A host \
                     freeze on an unsupported build is not a Deepsand or project failure."
                ));
            }
        }

        if !self.unexpected_boots.is_empty() {
            let count = if self.unexpected_boots.len() >= UNEXPECTED_SHUTDOWN_QUERY_LIMIT {
                format!("at least {}", self.unexpected_boots.len())
            } else {
                self.unexpected_boots.len().to_string()
            };
            out.push(format!(
                "the operating system has {count} recent record(s) of a shutdown that did not \
                 complete cleanly; the newest is at {}. A force-reboot is the response to a \
                 freeze, not the cause of it. If this repeats, check the CPU/BIOS stability, RAM \
                 and the hypervisor backend before blaming a container.",
                self.unexpected_boots[0]
            ));
        }

        if let Some(bugcheck) = &self.last_bugcheck {
            out.push(format!(
                "the last bugcheck was {bugcheck}. A CLOCK_WATCHDOG_TIMEOUT (0x101) means a CPU \
                 did not service its clock interrupt; that is a host, hypervisor or driver \
                 fault, not a sandbox decision."
            ));
        }

        out
    }
}

/// `CurrentBuildNumber` is the only reliable build number on Windows 10 and 11.
///
/// `GetVersionEx` lies without an application manifest, and `ver` prints a localized string.
/// The registry value is a plain integer on every Windows build this app supports.
fn windows_build() -> Option<u32> {
    let output = hidden_command("reg")
        .args([
            "query",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "/v",
            "CurrentBuildNumber",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find(|line| line.contains("CurrentBuildNumber"))
        .and_then(|line| line.split_whitespace().find_map(|word| word.parse().ok()))
}

/// Kernel-Power 41 is written at boot when the previous shutdown was not clean.
///
/// Its `SystemTime` is the boot after the event, which is the closest timestamp Windows keeps
/// for a freeze that never got to write anything. The count is bounded because the event log
/// is a rolling buffer and the question is "has this happened recently", not an audit.
/// How many recent Event 41 records are inspected. The event log is a rolling buffer and the
/// question is "has this happened recently", not an audit; the warning says "recent" for that
/// reason.
pub const UNEXPECTED_SHUTDOWN_QUERY_LIMIT: usize = 50;

fn unexpected_boots() -> Vec<String> {
    let count = format!("/c:{UNEXPECTED_SHUTDOWN_QUERY_LIMIT}");
    let Ok(output) = hidden_command("wevtutil")
        .args([
            "qe",
            "System",
            r"/q:*[System[(EventID=41)]]",
            &count,
            "/rd:true",
            "/f:xml",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let xml = String::from_utf8_lossy(&output.stdout);
    event_times(&xml)
}

/// The most recent bugcheck description, in the words Windows Error Reporting used.
fn last_bugcheck() -> Option<String> {
    let output = hidden_command("wevtutil")
        .args([
            "qe",
            "System",
            r"/q:*[System[(EventID=1001)]]",
            "/c:1",
            "/rd:true",
            "/f:text",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    bugcheck_from_text(&text)
}

/// Pull `SystemTime` out of the XML `wevtutil` prints for Event 41 records.
fn event_times(xml: &str) -> Vec<String> {
    const MARKER: &str = "TimeCreated SystemTime='";
    xml.match_indices(MARKER)
        .filter_map(|(index, _)| {
            xml[index + MARKER.len()..]
                .split('\'')
                .next()
                .map(str::to_string)
        })
        .collect()
}

/// Pull the bugcheck sentence out of the text `wevtutil` prints for Event 1001.
///
/// The prefix is removed because callers already say "the last bugcheck was": keeping it
/// produced "bugcheck was: bugcheck was: 0x…" in `doctor`.
fn bugcheck_from_text(text: &str) -> Option<String> {
    const MARKER: &str = "bugcheck was:";
    text.lines().find_map(|line| {
        line.find(MARKER)
            .map(|at| line[at + MARKER.len()..].trim().trim_end_matches('.').to_string())
            .filter(|detail| !detail.is_empty())
    })
}

/// Spawn a console utility without flashing a window in a GUI application.
fn hidden_command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The build this machine is on is the whole diagnosis. 17763 (Windows 10 1809) is below
    /// Docker Desktop's minimum of 19044 (22H2), and must be reported as unsupported rather
    /// than silently accepted.
    #[test]
    fn an_unsupported_windows_build_is_named_as_the_problem() {
        let health = HostHealth {
            windows_build: Some(17_763),
            ..HostHealth::default()
        };
        assert_eq!(health.docker_desktop_supported(), Some(false));
        let warnings = health.warnings().join("\n");
        assert!(warnings.contains("17_763") || warnings.contains("17763"), "{warnings}");
        assert!(warnings.contains("Docker Desktop requires build 19044"), "{warnings}");
        assert!(warnings.contains("not a Deepsand or project failure"), "{warnings}");
    }

    #[test]
    fn windows_10_22h2_and_newer_are_supported() {
        for build in [19_044, 19_045, 22_631] {
            let health = HostHealth {
                windows_build: Some(build),
                ..HostHealth::default()
            };
            assert_eq!(health.docker_desktop_supported(), Some(true), "build {build}");
            assert!(health.warnings().is_empty(), "build {build}");
        }
    }

    /// A build that cannot be read is unknown, not evidence of an unsupported OS.
    #[test]
    fn an_unreadable_build_is_not_a_verdict() {
        let health = HostHealth::default();
        assert_eq!(health.docker_desktop_supported(), None);
        assert!(health.warnings().is_empty());
    }

    /// A freeze record and a bugcheck are host evidence. The warning must say so, because the
    /// previous misdiagnosis was to read the force-reboot as the cause.
    #[test]
    fn freezes_and_bugchecks_are_reported_as_host_events() {
        let health = HostHealth {
            windows_build: Some(19_045),
            unexpected_boots: vec![
                "2026-12-10T06:29:58Z".to_string(),
                "2026-12-09T06:24:58Z".to_string(),
            ],
            last_bugcheck: Some(
                "0x00000101 (0x0000000000000020, 0x0, 0x0, 0x0)".to_string(),
            ),
        };
        let warnings = health.warnings().join("\n");
        assert!(warnings.contains("2 recent record(s)"), "{warnings}");
        assert!(warnings.contains("2026-12-10T06:29:58Z"), "{warnings}");
        assert!(warnings.contains("force-reboot is the response"), "{warnings}");
        assert!(warnings.contains("CLOCK_WATCHDOG_TIMEOUT"), "{warnings}");
        assert!(warnings.contains("not a sandbox decision"), "{warnings}");
    }

    #[test]
    fn event_times_are_read_from_the_wevtutil_xml() {
        let xml = "<Event><System><TimeCreated SystemTime='2026-12-10T06:29:58.257793400Z'/>\
                   </System></Event><Event><System>\
                   <TimeCreated SystemTime='2026-12-09T06:24:58.757422700Z'/></System></Event>";
        assert_eq!(
            event_times(xml),
            vec![
                "2026-12-10T06:29:58.257793400Z".to_string(),
                "2026-12-09T06:24:58.757422700Z".to_string()
            ]
        );
    }

    #[test]
    fn the_bugcheck_sentence_is_read_from_the_wer_text() {
        let text = "Event[0]:\n  Log Name: System\n\nDescription: \nThe computer has rebooted \
                    from a bugcheck.  The bugcheck was: 0x00000101 (0x20, 0x0). A dump was saved.";
        assert_eq!(
            bugcheck_from_text(text).as_deref(),
            Some("0x00000101 (0x20, 0x0). A dump was saved")
        );
    }
}
