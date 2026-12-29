//! A thin, argument-safe wrapper around the Docker CLI.
//!
//! Deepsand never builds a shell string. Every invocation is an explicit
//! argument vector, because a single shell in this path would be a
//! command-injection hole between the UI and the daemon.

use crate::error::{Result, SandboxError};
use crate::model::DockerStatus;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Label applied to everything Deepsand creates, so orphan cleanup can be
/// precise and can never touch containers it did not create.
pub const LABEL_MANAGED: &str = "deepsand.managed=1";
pub const LABEL_PROJECT_PREFIX: &str = "deepsand.project=";

/// Label recording the pid of the Deepsand process that started the container.
///
/// A container is not abandoned because *this* process has no session for it. `deepsandctl`
/// starts sandboxes, and so does a second instance pointed at its own data directory, and both
/// are supported entry points. Without this label the running window's sweep would call their
/// containers ownerless and delete them two minutes later. The sweep reads the pid and leaves
/// the container alone while that process is still running.
pub const LABEL_OWNER: &str = "deepsand.owner_pid";

/// Label the DeepCode layer writes, naming the CLI version inside the image.
///
/// It is also how an *image* identifies itself as ours: `docker images --filter label=` is the
/// one place Docker answers "which images carry this marker" without a template, and the image
/// cleanup needs that answer to tell a superseded build of ours from somebody else's image.
/// A build that never reached the DeepCode layer has no tag either, so this covers every image
/// the app itself produces; the configured stem is checked by name as well.
pub const LABEL_DEEPCODE_VERSION: &str = "deepsand.deepcode.version";

/// The user everything written into a running sandbox belongs to.
///
/// `docker exec` without `-u` runs as the container's configured user, which is root. The
/// sandbox drops `CAP_DAC_OVERRIDE`, so that root cannot write into `/home/deepcode` (owned by
/// this uid, mode 755) any more than the agent can write into `/usr`. Anything the host puts in
/// the agent's home has to be written as this user.
pub const SANDBOX_UID: &str = "1000:1000";

/// The `docker exec` vector that writes bytes into a running sandbox.
///
/// `-u` is the part that matters: root in this sandbox has no `CAP_DAC_OVERRIDE`, so it cannot
/// write into a directory owned by uid 1000. The script deliberately has no trailing `|| true`
/// -- that turned a failed write into exit 0, and the window then handed the agent a path to a
/// file that had never been created.
fn write_exec_args<'a>(container: &'a str, path: &'a str) -> [&'a str; 10] {
    [
        "exec",
        "-u",
        SANDBOX_UID,
        "-i",
        container,
        "sh",
        "-c",
        "cat > \"$1\"",
        "sh",
        path,
    ]
}

/// The `docker exec` vector for a dropped file: create the directory, then stream stdin into
/// a file inside it. As the sandbox user, and with stdin attached.
fn copy_exec_args<'a>(container: &'a str, dir: &'a str, name: &'a str) -> [&'a str; 11] {
    [
        "exec",
        "-u",
        SANDBOX_UID,
        "-i",
        container,
        "sh",
        "-c",
        "mkdir -p \"$1\" && cat > \"$1/$2\"",
        "sh",
        dir,
        name,
    ]
}

/// The `docker exec` vector that creates a directory in a running sandbox.
fn mkdir_exec_args<'a>(container: &'a str, path: &'a str) -> [&'a str; 9] {
    [
        "exec",
        "-u",
        SANDBOX_UID,
        container,
        "sh",
        "-c",
        "mkdir -p \"$1\"",
        "sh",
        path,
    ]
}

/// How long one engine-restart step may take before it is ended.
///
/// `docker desktop stop` waits for the engine to go down, which is the slow one; the rest
/// are quick. A step that outlives this is ended and the next one still runs, because the
/// goal is a fresh engine, not a tidy shutdown.
pub const ENGINE_RESTART_STEP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

/// The leash for one attempt at "can a container start yet".
///
/// Shorter than the launch gate's, because recovery is a wait that repeats rather than a
/// verdict reached once.
const RUNTIME_RECOVERY_LEASH: std::time::Duration = std::time::Duration::from_secs(15);

/// How long the recovery waits for the runtime to answer before giving up on it.
pub const ENGINE_RECOVERY_DEADLINE: std::time::Duration = std::time::Duration::from_secs(180);

/// The leash the status watcher uses to notice, on its own, that a wedge has cleared.
pub const WEDGE_RECHECK_LEASH: std::time::Duration = std::time::Duration::from_secs(15);

/// The leash for one step of the host-sharing probe.
///
/// The probe is a *preflight*: the operator is staring at "Starting…" while it runs, so its cost has
/// to be bounded by what a healthy answer needs, not by how long a sick daemon may take. Measured on
/// this machine: a `docker cp` of one small file out of a bind mount answers in well under a second
/// when the file-sharing layer is healthy, and took **three minutes** when it was not -- while
/// `version`, `images` and `create` kept answering instantly. Fifteen seconds is two orders of
/// magnitude more than a healthy answer needs, so a probe that has not answered by then is telling
/// us about Docker Desktop rather than about the directory.
pub const SHARING_PROBE_LEASH: std::time::Duration = std::time::Duration::from_secs(15);

/// The leash for reading the container inventory.
///
/// The app asks for this on a timer and on demand. A daemon that has stopped answering would
/// otherwise hold the call for the full command timeout, and a repeating sweep would leave one
/// blocked thread per tick behind it. A healthy `docker ps` answers in well under a second, so
/// a silence this long is a fact about Docker rather than about the containers.
pub const INVENTORY_LEASH: std::time::Duration = std::time::Duration::from_secs(15);

/// The leash for taking a container down.
///
/// `stop_session_internal` runs on the Stop button's thread, and the window shows "Stopping..."
/// until it returns. `rm -f` answers in well under a second on a healthy daemon; on one that
/// has stopped answering, the full command timeout made a stop look like a hang, and the same
/// container is residue the sweep removes on its next pass. A removal that does not happen now
/// is not lost, so it does not get two minutes to happen.
pub const REMOVAL_LEASH: std::time::Duration = std::time::Duration::from_secs(15);

/// The leash for the cleanup that follows a failed probe step.
///
/// Short for the same reason: removing the probe container is not what is being measured, and a
/// daemon that has just failed to answer would otherwise charge a second full timeout for it.
const SHARING_PROBE_CLEANUP_LEASH: std::time::Duration = std::time::Duration::from_secs(5);

/// One step in the sequence that brings a wedged container runtime back.
///
/// A value rather than a pile of `Command::new` calls, because the order is the part worth
/// asserting: Docker Desktop owns the engine, but on Windows the engine runs inside a WSL2
/// distro that can survive a Docker Desktop restart still wedged -- which is exactly the
/// `docker create` answers / `docker start` hangs state this recovery exists for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineRestartStep {
    /// `docker desktop restart` — one command, for a platform with no WSL underneath.
    RestartDockerDesktop,
    /// `docker desktop stop` — shut Docker Desktop down cleanly before its VM is killed.
    StopDockerDesktop,
    /// `wsl --terminate docker-desktop` — end the distro the engine runs in. Named, never
    /// `wsl --shutdown`, which would take every other distro with it.
    TerminateWslDistro(&'static str),
    /// `docker desktop start` — start Docker Desktop again so it recreates that distro.
    StartDockerDesktop,
}

/// The ordered steps that restart Docker's engine.
///
/// On Windows the engine lives in a WSL2 distro, and that distro is what actually stays
/// wedged: `docker desktop restart` reuses a running one. So the distro is ended between a
/// clean stop and a start, which is the part that is specific to this machine.
pub fn engine_restart_plan(windows: bool) -> Vec<EngineRestartStep> {
    if windows {
        vec![
            EngineRestartStep::StopDockerDesktop,
            EngineRestartStep::TerminateWslDistro("docker-desktop"),
            EngineRestartStep::StartDockerDesktop,
        ]
    } else {
        vec![EngineRestartStep::RestartDockerDesktop]
    }
}

/// The recovery plan for a machine, given whether the engine's own WSL distro actually exists.
///
/// `docker desktop restart` reuses a running WSL distro, which is why a WSL-backed engine is
/// stopped and its distro ended before it is started. A machine with **no** docker distro --
/// Docker Desktop's Hyper-V/LinuxKit backend, or macOS -- has nothing to terminate, and
/// splitting the restart into a stop and a start is worse than Docker's own sequencing: the
/// start can run before the previous backend has finished stopping. Measured on this machine,
/// that produced a start with no reason, a four-minute gap, and a restart that never completed.
/// One command that owns both halves is the correct plan there.
pub fn engine_recovery_plan(windows: bool, distro: Option<&str>) -> Vec<EngineRestartStep> {
    if windows && distro.is_some() {
        engine_restart_plan(true)
    } else {
        vec![EngineRestartStep::RestartDockerDesktop]
    }
}

/// The one step that starts a Docker Desktop which is not running.
///
/// Deliberately *not* the recovery plan. A start has nothing to stop, and ending the WSL
/// distro is for an engine that is running and wedged. `docker desktop start` starts the app
/// and recreates whatever VM the engine needs; turning a start into a stop-and-terminate
/// would take down a machine the operator did not ask us to interrupt.
pub fn engine_start_plan() -> Vec<EngineRestartStep> {
    vec![EngineRestartStep::StartDockerDesktop]
}

/// The steps that stop Docker Desktop and free the VM it runs in.
///
/// This is the second idle stage, and it is only called when no sandbox exists. It ends with
/// the engine's own WSL distro on Windows, the same way the restart plan does, because a
/// stopped app can leave that distro resident; there is deliberately no start step.
pub fn engine_stop_plan(windows: bool) -> Vec<EngineRestartStep> {
    if windows {
        vec![
            EngineRestartStep::StopDockerDesktop,
            EngineRestartStep::TerminateWslDistro("docker-desktop"),
        ]
    } else {
        vec![EngineRestartStep::StopDockerDesktop]
    }
}

/// The result of a host-file-sharing preflight.
///
/// `ok` is the only thing callers should branch on; `detail` is written to be
/// shown to a human verbatim, because the underlying failure is otherwise
/// invisible.
#[derive(Debug, Clone)]
pub struct SharingCheck {
    pub ok: bool,
    pub detail: String,
    /// True when the daemon accepted the probe's commands and then did not answer in time.
    ///
    /// That is a fact about Docker Desktop rather than about the directory, and it is answered
    /// differently: this is what becomes the sticky "the container runtime is not answering" state,
    /// whose callout carries the restart button. Reporting it as an unshared directory instead
    /// leaves the operator holding a sentence about file sharing and nothing to do about it.
    pub unanswered: bool,
}

impl SharingCheck {
    fn ok() -> Self {
        Self {
            ok: true,
            detail: "Files in this directory are readable inside a container.".to_string(),
            unanswered: false,
        }
    }

    fn unavailable(detail: String) -> Self {
        Self {
            ok: false,
            detail,
            unanswered: false,
        }
    }

    /// The daemon did not answer. `detail` says what was being asked when it stopped answering.
    fn no_answer(detail: String) -> Self {
        Self {
            ok: false,
            detail,
            unanswered: true,
        }
    }
}

/// What one bounded step of the sharing probe produced.
enum ProbeStep {
    /// Docker answered -- possibly by refusing, which is a fact about the arguments.
    Answered(std::result::Result<String, String>),
    /// Docker did not answer in time. A fact about Docker Desktop, and the end of the probe.
    Silent,
}

/// What one candidate image produced for the sharing probe.
///
/// `Silent` is not folded into `Refused` because the two lead to different next steps: a refusal is
/// worth trying on the other image, and silence is worth trying on nothing at all.
enum ProbeAttempt {
    /// The probe file, read back from the bind mount.
    Read(String),
    /// Docker answered, and what it said was a refusal.
    Refused(String),
    /// Docker did not answer in time.
    Silent,
}

#[derive(Debug, Clone)]
pub struct Docker {
    program: PathBuf,
}

impl Docker {
    /// Find the Docker CLI. Prefers an explicit path, then `PATH`, then the
    /// well-known Docker Desktop install locations.
    pub fn locate() -> Result<Self> {
        if let Ok(explicit) = std::env::var("DEEPSAND_DOCKER") {
            let path = PathBuf::from(explicit);
            if path.exists() {
                return Ok(Self { program: path });
            }
        }

        let candidates: &[&str] = if cfg!(windows) {
            &[
                r"C:\Program Files\Docker\Docker\resources\bin\docker.exe",
                r"C:\ProgramData\DockerDesktop\version-bin\docker.exe",
            ]
        } else {
            &["/usr/bin/docker", "/usr/local/bin/docker", "/opt/homebrew/bin/docker", "/snap/bin/docker"]
        };

        for candidate in candidates {
            let path = PathBuf::from(candidate);
            if path.exists() {
                return Ok(Self { program: path });
            }
        }

        if let Some(found) = which("docker") {
            return Ok(Self { program: found });
        }

        Err(SandboxError::DockerUnavailable(
            "the `docker` command was not found. Install Docker Desktop (or Docker Engine on Linux) and make sure \
             it is running."
                .to_string(),
        ))
    }

    pub fn with_program(program: impl Into<PathBuf>) -> Self {
        Self { program: program.into() }
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    fn command(&self) -> Command {
        bare_command(&self.program)
    }

    /// How long one docker command may take before its process is ended.
    ///
    /// Everything that goes through here is short -- `inspect`, `ps`, `cp`, `exec` -- and none of
    /// it is the PTY, which has a lifetime of its own. Until this existed, `run_raw` waited with no
    /// limit at all: a docker CLI that never exits hung its caller forever, with no log line and no
    /// error, and a launch button sat on "Starting…" until the window's own fifteen-minute watchdog
    /// gave up. That is exactly what a wedged Docker Desktop produces, and the app had no way to say
    /// so. Bounded, a stuck command becomes a sentence that names it.
    pub const COMMAND_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

    /// The leash for one Docker call on the path that starts a sandbox.
    ///
    /// The start path holds `AppState::begin_start`, so a daemon that has stopped answering must
    /// not keep a project "already starting" for the full `COMMAND_TIMEOUT`. This is the same
    /// healthy-answer reasoning as `SHARING_PROBE_LEASH`: `volume inspect/create`, `image inspect`
    /// and `image label` answer in well under a second when Docker is well, and a call that has
    /// not answered by then is evidence about Docker, not about the project.
    pub const START_LEASH: std::time::Duration = std::time::Duration::from_secs(15);

    fn run_raw(&self, args: &[OsString]) -> Result<std::process::Output> {
        self.run_raw_within(args, Self::COMMAND_TIMEOUT)
    }

    /// The same, with a shorter leash. The command name is kept in the error so a timeout says
    /// which Docker call was silent, not just that something was.
    fn run_raw_within(
        &self,
        args: &[OsString],
        limit: std::time::Duration,
    ) -> Result<std::process::Output> {
        let mut cmd = self.command();
        cmd.args(args);
        let named = format!(
            "{} {}",
            self.program.display(),
            args.iter()
                .map(|arg| arg.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(" ")
        );
        wait_bounded(cmd, limit).map_err(|err| {
            if err.starts_with("could not start") {
                SandboxError::DockerUnavailable(format!(
                    "could not run {}: {err}. Is Docker Desktop running?",
                    self.program.display()
                ))
            } else {
                SandboxError::Docker {
                    command: named,
                    stderr: err,
                }
            }
        })
    }

    /// Run and return trimmed stdout, failing on a non-zero exit status.
    pub fn run(&self, args: &[String]) -> Result<String> {
        self.run_within(args, Self::COMMAND_TIMEOUT)
    }

    /// The same, with a shorter leash. This is for calls on the start path, where the operation
    /// holds `begin_start` and a silent daemon must not look like a project that is still starting.
    pub fn run_within(&self, args: &[String], limit: std::time::Duration) -> Result<String> {
        let os_args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let output = self.run_raw_within(&os_args, limit)?;
        if !output.status.success() {
            return Err(SandboxError::Docker {
                command: format!("{} {}", self.program.display(), args.join(" ")),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Run, returning `None` instead of an error when the command fails.
    pub fn try_run(&self, args: &[String]) -> Option<String> {
        let os_args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let output = self.run_raw(&os_args).ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Run with a shorter leash than the full command timeout, returning `None` when the
    /// command fails *or does not finish in time*. This is for a check whose answer can safely
    /// default to "no": a resume is a convenience, so waiting the whole 120 seconds would be
    /// the hang the short leash exists to prevent.
    pub fn try_run_within(&self, args: &[String], limit: std::time::Duration) -> Option<String> {
        let mut cmd = self.command();
        let os_args: Vec<std::ffi::OsString> = args.iter().map(std::ffi::OsString::from).collect();
        cmd.args(&os_args);
        let output = wait_bounded(cmd, limit).ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Cancel a build that is no longer the build we need.
    ///
    /// Changing the tool selection, or any edit under `runtime/`, changes the image tag, so a
    /// build already running is producing something nothing will ever ask for. It is cancelled
    /// rather than left to finish: the tag is a hash of the inputs, so the half-built image is
    /// not "the image, slightly old", it is a different tag that no launch can name.
    ///
    /// Same tag means the build is the one we want and is left alone -- that is the case the
    /// cache mounts make worth protecting, since cancelling a build throws away the layers it
    /// has already produced.
    pub fn cancel_superseded(previous: &str, wanted: &str) -> bool {
        if previous.is_empty() || previous == wanted {
            return false;
        }
        cancel_build(previous)
    }

    /// The argument list for a probe container: named, and without `--rm`.
    ///
    /// `--rm` removes the container when the *client* sees it exit. A client killed for
    /// overstaying its leash never sees anything, so the container the daemon had already
    /// created stays behind in `Created` -- one per attempt, for good. A name of our own is
    /// what makes the cleanup possible after the client is gone, and `--rm` alongside it
    /// would only remove it in the case where we are about to remove it ourselves.
    pub fn probe_args(args: &[String], name: &str) -> Vec<String> {
        let mut named: Vec<String> = args.iter().filter(|arg| *arg != "--rm").cloned().collect();
        if named.first().map(|first| first == "run").unwrap_or(false) {
            named.insert(1, name.to_string());
            named.insert(1, "--name".to_string());
        }
        named
    }

    /// Run a throwaway container for a probe and remove it whatever the outcome.
    pub fn run_probe(&self, args: &[String], leash: std::time::Duration) -> Option<String> {
        let name = format!("deepsand-probe-{}", crate::now_ms());
        let result = self.try_run_within(&Self::probe_args(args, &name), leash);
        // Whatever happened to the client, the container is ours to clear.
        let _ = self.try_run(&self.fmt(&["rm", "-f", &name]));
        result
    }

    /// Stream a file from this machine into a container.
    ///
    /// The bytes go through the CLI's stdin rather than through `docker cp`. `docker cp` needs
    /// the *daemon* to be able to read the path, which with Docker Desktop means the drive has
    /// to be shared with it: a file dropped from an unshared drive, or from a network path, then
    /// fails for a reason that has nothing to do with the file. Stdin asks no such thing, and it
    /// streams, so a large file is never held in memory to be sent.
    ///
    /// The name is passed as a positional argument, never interpolated into the script, so a
    /// file called `$(whatever)` is a file with an awkward name and nothing more.
    pub fn write_file_into_container(
        &self,
        container: &str,
        dir: &str,
        name: &str,
        host: &std::path::Path,
    ) -> Result<()> {
        let mut source = std::fs::File::open(host).map_err(|err| {
            SandboxError::policy(format!("{} could not be read: {err}", host.display()))
        })?;
        // Written as the sandbox user, like `write_into_container`: the agent has to be able to
        // read -- and, for a file it is meant to work on, edit -- what was dropped in. A root
        // `cat` would create a root-owned file, and the old trailing `|| true` also hid a write
        // that had failed outright, which is worse than either.
        //
        // `self.command()` is what keeps this from flashing a console window on Windows: a
        // GUI app spawning the console-mode docker CLI without `CREATE_NO_WINDOW` opens one
        // for every upload. It also sets stdin to null, which the piped() below replaces.
        let mut command = self.command();
        command.args(self.fmt(&copy_exec_args(container, dir, name)));
        command
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped());
        let mut child = command.spawn().map_err(|err| {
            SandboxError::policy(format!("docker could not be started: {err}"))
        })?;

        let sent = match child.stdin.take() {
            Some(mut pipe) => std::io::copy(&mut source, &mut pipe).map(|_| ()),
            None => Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "the container had no stdin to write to",
            )),
        };
        // Waited on after the pipe is dropped: the child sees end-of-file only once every
        // writer of it is closed, and waiting first would wait for something that never comes.
        let output = child.wait_with_output().map_err(|err| {
            SandboxError::policy(format!("docker could not be waited on: {err}"))
        })?;
        if let Err(err) = sent {
            return Err(SandboxError::policy(format!(
                "{} could not be copied into the sandbox: {err}",
                host.display()
            )));
        }
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let why = sanitize_output_line(stderr.trim())
                .unwrap_or_else(|| "no reason was given".to_string());
            return Err(SandboxError::policy(format!(
                "{} could not be copied into the sandbox: {why}",
                host.display()
            )));
        }
        Ok(())
    }

    /// Start one throwaway container to learn whether the container runtime can start
    /// containers at all, returning what happened when it cannot.
    ///
    /// `docker version` and friends answer even while `docker run` hangs, so this is the only
    /// honest probe of the wedge. Two details matter, and both were wrong at first:
    ///
    ///   * The leash has to be long. The first container after Docker Desktop starts can take
    ///     ten seconds or more on a machine that has just booted, and a five-second limit
    ///     called that "not answering" -- refusing launches that would have worked a moment
    ///     later. Two attempts of twenty seconds each, because one slow answer is not a wedge.
    ///   * The image is only a vehicle. A probe against an image that does not exist yet fails
    ///     for a reason that has nothing to do with the runtime, so a missing image falls back
    ///     to any local one before any verdict is reached.
    pub fn runtime_check(&self, image: &str) -> std::result::Result<(), String> {
        self.runtime_check_within(image, 2, std::time::Duration::from_secs(20))
    }

    /// One bounded attempt at starting a container.
    ///
    /// For the two callers that are waiting rather than deciding: the status watcher, which
    /// has to notice on its own that a restart fixed the machine, and the recovery itself,
    /// which asks again until a deadline. The launch gate uses `runtime_check`, which is
    /// patient with a single reason to be.
    pub fn runtime_answers(&self, image: &str, leash: std::time::Duration) -> bool {
        self.runtime_check_within(image, 1, leash).is_ok()
    }

    /// Wait, after a restart, until a container actually starts.
    ///
    /// The daemon answering `version` is not the runtime answering -- that is the whole shape
    /// of the wedge -- so this asks the only honest question, again and again, until it is yes
    /// or the deadline passes.
    pub fn await_runtime(
        &self,
        image: &str,
        deadline: std::time::Duration,
    ) -> std::result::Result<(), String> {
        let started = std::time::Instant::now();
        loop {
            let last = match self.runtime_check_within(image, 1, RUNTIME_RECOVERY_LEASH) {
                Ok(()) => return Ok(()),
                Err(err) => err,
            };
            if started.elapsed() >= deadline {
                return Err(last);
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
    }

    /// Restart Docker's engine, ending the WSL2 distro it lives in on Windows.
    ///
    /// Best effort and bounded: this is the recovery for a runtime that will not start a
    /// container, so a step that hangs must not hang the recovery with it. Returns one line
    /// per step, for the log and for the operator's error box.
    pub fn restart_engine(&self) -> Vec<String> {
        // The distro is looked up rather than assumed: Docker Desktop on Windows is not always
        // WSL-backed -- it can run in its own LinuxKit/Hyper-V VM, where there is no distro at
        // all -- and a machine with no docker distro must not be told its WSL terminate failed.
        let distro = if cfg!(windows) { docker_wsl_distro() } else { None };
        let plan = engine_recovery_plan(cfg!(windows), distro.as_deref());
        tracing::info!(
            steps = plan.len(),
            distro = distro.as_deref().unwrap_or("(none)"),
            "restarting Docker's engine"
        );
        plan.into_iter()
            .map(|step| self.run_restart_step(step, distro.as_deref()))
            .collect()
    }

    /// Start a Docker Desktop that is not running.
    ///
    /// One step, and bounded like a restart step: a start that hangs must not hold the
    /// operator's button for the command timeout. The caller waits for the engine separately.
    pub fn start_engine(&self) -> Vec<String> {
        engine_start_plan()
            .into_iter()
            .map(|step| self.run_restart_step(step, None))
            .collect()
    }

    /// Stop Docker Desktop and free the VM it runs in.
    ///
    /// The caller is responsible for proving there is no sandbox to lose: this method only
    /// runs the steps. It returns one line per step for the log.
    pub fn stop_engine(&self) -> Vec<String> {
        let distro = if cfg!(windows) { docker_wsl_distro() } else { None };
        engine_stop_plan(cfg!(windows))
            .into_iter()
            .map(|step| self.run_restart_step(step, distro.as_deref()))
            .collect()
    }

    fn run_restart_step(&self, step: EngineRestartStep, distro: Option<&str>) -> String {
        let (program, args, label): (PathBuf, Vec<String>, String) = match step {
            EngineRestartStep::StopDockerDesktop => (
                self.program.clone(),
                self.fmt(&["desktop", "stop"]),
                "docker desktop stop".to_string(),
            ),
            EngineRestartStep::StartDockerDesktop => (
                self.program.clone(),
                self.fmt(&["desktop", "start"]),
                "docker desktop start".to_string(),
            ),
            EngineRestartStep::RestartDockerDesktop => (
                self.program.clone(),
                self.fmt(&["desktop", "restart"]),
                "docker desktop restart".to_string(),
            ),
            EngineRestartStep::TerminateWslDistro(wanted) => match distro {
                Some(found) => (
                    PathBuf::from("wsl"),
                    vec!["--terminate".to_string(), found.to_string()],
                    format!("wsl --terminate {found}"),
                ),
                None => return format!("wsl --terminate {wanted}: no docker WSL distro on this machine"),
            },
        };
        let mut cmd = bare_command(&program);
        cmd.args(&args);
        match wait_bounded(cmd, ENGINE_RESTART_STEP_TIMEOUT) {
            Ok(output) if output.status.success() => format!("{label}: done"),
            Ok(output) => {
                let why = sanitize_output_line(String::from_utf8_lossy(&output.stderr).trim())
                    .unwrap_or_else(|| "no reason was given".to_string());
                format!("{label}: {why}")
            }
            Err(err) => format!("{label}: {err}"),
        }
    }

    fn runtime_check_within(
        &self,
        image: &str,
        attempts: usize,
        leash: std::time::Duration,
    ) -> std::result::Result<(), String> {
        // A missing *tag* is not a missing engine. A first Run has no image yet and is about to
        // build one, so the probe falls back to any local runtime image -- and when there is
        // none, to the engine's own answer. The old version turned "no image" into a failure,
        // which made a healthy Docker look broken on exactly the path that was going to build
        // the image, and turned a failed image listing into the same sentence as an empty one.
        let named_present = self.image_present_within(image, leash);
        let locals = if named_present {
            Ok(Vec::new())
        } else {
            self.local_runtime_images_within(leash)
        };
        let candidate = match Self::probe_target(named_present, image, locals)? {
            Some(candidate) => candidate,
            None => {
                return if self.engine_answers_within(leash) {
                    Ok(())
                } else {
                    Err(
                        "the Docker engine did not answer, and there is no local runtime image \
                         to start a test container from"
                            .to_string(),
                    )
                };
            }
        };

        let args = self.fmt(&["run", "--network=none", "--entrypoint=/bin/true", &candidate]);
        let mut last = format!("{candidate} did not start within {}s", leash.as_secs());
        for attempt in 1..=attempts {
            if self.run_probe(&args, leash).is_some() {
                return Ok(());
            }
            last = format!(
                "{candidate} did not start within {}s (attempt {attempt} of {attempts})",
                leash.as_secs()
            );
        }
        Err(last)
    }

    /// The image a runtime probe should run, or `None` when there is no image to try.
    ///
    /// A caller with a tagged image that exists uses it. Otherwise any local runtime image is a
    /// vehicle for the probe. An empty list means "there is nothing to run yet", which is not a
    /// verdict about the engine; a failed listing is an error and is reported as one instead of
    /// being flattened into "no images".
    fn probe_target(
        named_present: bool,
        named: &str,
        locals: std::result::Result<Vec<String>, String>,
    ) -> std::result::Result<Option<String>, String> {
        if named_present {
            return Ok(Some(named.to_string()));
        }
        Ok(locals?.into_iter().next())
    }

    /// Whether the engine answers at all, without starting a container.
    ///
    /// `version --format '{{.Server.Version}}'` is server-only: with no daemon the CLI prints
    /// nothing and exits non-zero, which `try_run_within` turns into `None`. This is the fallback
    /// for the one case a container probe cannot speak to -- no local image exists yet -- and it
    /// is the honest answer there: the engine is up, and the next step is to build an image.
    fn engine_answers_within(&self, leash: std::time::Duration) -> bool {
        self.try_run_within(
            &self.fmt(&["version", "--format", "{{.Server.Version}}"]),
            leash,
        )
        .is_some_and(|version| !version.trim().is_empty())
    }

    fn fmt(&self, args: &[&str]) -> Vec<String> {
        args.iter().map(|s| (*s).to_string()).collect()
    }

    /// Probe the installation: versions, whether it is Docker Desktop, and
    /// whether the runtime image is present.
    pub fn probe(&self, image: &str) -> DockerStatus {
        self.probe_within(image, Self::COMMAND_TIMEOUT)
    }

    /// The same probe with a caller-supplied leash.
    ///
    /// The ordinary probe inherits `COMMAND_TIMEOUT`, which is a recovery first and a question
    /// second. That is the wrong ceiling on the exit path: a daemon that has stopped answering
    /// must not keep a closed window's process alive for two minutes. The quit path asks with a
    /// few seconds instead, and treats a silence with the same answer as "not Docker Desktop".
    pub fn probe_within(&self, image: &str, leash: std::time::Duration) -> DockerStatus {
        let mut status = DockerStatus::default();

        // Three calls, not five, and made at the same time.
        //
        // Every one of these spawns the Docker CLI, which costs 180-600 ms here -- measured:
        // 181 for `version`, 175 for the server version, 420 for one `info`, 588 for the
        // other, 185 for `image inspect`. Five of them in sequence is ~1.5 s, on a path the
        // app's first paint used to wait behind. `{{json .}}` returns everything the two
        // `version` calls and the two `info` calls were each asking for separately, and
        // `thread::scope` overlaps what is left, so the probe costs about as much as its
        // slowest call.
        //
        // The third call is a listing rather than `image inspect <stem>`, and that is a
        // behaviour fix, not an optimisation. `image_present` used to mean "the *base* tag
        // exists", which is not the image any project runs: the app builds
        // `<stem>-t<tools>-r<revision>` and never the base tag, so once the sweep removed the
        // unused base image the window said "image missing" permanently while every project's
        // own image was sitting right there. The listing answers the question the badge is
        // actually asking -- has this runtime been built at all -- in the same call.
        let (version_json, info_json, tags) = std::thread::scope(|scope| {
            let version = scope.spawn(|| {
                self.try_run_within(&self.fmt(&["version", "--format", "{{json .}}"]), leash)
            });
            let info = scope.spawn(|| {
                self.try_run_within(&self.fmt(&["info", "--format", "{{json .}}"]), leash)
            });
            let images = scope.spawn(|| self.image_tags_within(leash));
            (
                version.join().ok().flatten(),
                info.join().ok().flatten(),
                images.join().ok().flatten(),
            )
        });

        let (client, server) = version_json
            .as_deref()
            .map(parse_versions)
            .unwrap_or_default();
        status.client_version = client;
        match server {
            Some(version) if !version.is_empty() => {
                status.available = true;
                status.server_version = version;
            }
            _ => {
                // Asked only here: the extra call costs nothing on the path that matters, and
                // this is the one case where the answer changes what to say.
                //
                // An engine that died starting its VM leaves the reason in Docker Desktop's own
                // log, and that reason decides what the operator should do. "Start it again" is
                // the wrong advice when the start failed for want of three gigabytes, and it is
                // what the operator already did once.
                let desktop_running = desktop_process_running();
                let memory_failure = crate::docker_memory::engine_start_memory_failure().is_some();
                // A missing client is not a stopped Docker: there is no command to start or ask.
                // `version --format '{{json .}}'` exits non-zero and produces no client version
                // when the engine is down, so an empty field is not enough to conclude the
                // command is absent. `docker --version` is client-only and answers without a
                // daemon; only when that also fails is the CLI really missing.
                let client_missing = status.client_version.trim().is_empty()
                    && self
                        .try_run_within(&self.fmt(&["--version"]), leash)
                        .is_none();
                return offline_status(
                    status.client_version.clone(),
                    desktop_running,
                    memory_failure,
                    client_missing,
                );
            }
        }

        let (operating_system, name) = info_json.as_deref().map(parse_info).unwrap_or_default();
        status.operating_system = operating_system;
        status.desktop =
            status.operating_system.contains("Docker Desktop") || name.contains("docker-desktop");
        // The size of the machine the container will actually live in. Read from the engine rather
        // than from Docker Desktop's settings file, so it is right for the WSL backend, a native
        // daemon and a Windows VM alike.
        status.memory_mb = info_json.as_deref().and_then(parse_engine_memory_mb);
        status.cpus = info_json.as_deref().and_then(parse_engine_cpus);
        status.image_present = tags
            .as_deref()
            .map(|listing| {
                listing
                    .lines()
                    .map(str::trim)
                    .any(|tag| tag_is_for_stem(image, tag))
            })
            .unwrap_or(false);
        status.detail = if status.desktop {
            "Docker Desktop detected: the daemon runs inside a VM, so limited hardening options are available."
                .to_string()
        } else {
            String::new()
        };
        status
    }

    /// Every local image, one `repository:tag` per line. The caller decides what counts.
    ///
    /// One call, so a question about "any image for this runtime" costs the same as the
    /// `image inspect` it replaced -- which asked about one tag, and the wrong one.
    pub fn image_tags(&self) -> Option<String> {
        self.image_tags_within(Self::COMMAND_TIMEOUT)
    }

    /// The same listing with a caller-supplied leash, for `probe_within`.
    pub fn image_tags_within(&self, leash: std::time::Duration) -> Option<String> {
        self.try_run_within(
            &self.fmt(&["images", "--format", "{{.Repository}}:{{.Tag}}"]),
            leash,
        )
    }

    pub fn image_present(&self, tag: &str) -> bool {
        self.image_present_within(tag, Self::COMMAND_TIMEOUT)
    }

    /// The same, with the start path's shorter leash.
    pub fn image_present_within(&self, tag: &str, limit: std::time::Duration) -> bool {
        self.try_run_within(
            &self.fmt(&["image", "inspect", tag, "--format", "{{.Id}}"]),
            limit,
        )
        .is_some_and(|out| !out.is_empty())
    }

    /// The image's content id. Changes on every rebuild, which makes it the right key for
    /// caching a check that is only valid for one build of one image.
    pub fn image_id(&self, tag: &str) -> Option<String> {
        self.image_id_within(tag, Self::COMMAND_TIMEOUT)
    }

    /// The same, with the start path's shorter leash.
    pub fn image_id_within(&self, tag: &str, limit: std::time::Duration) -> Option<String> {
        self.try_run_within(
            &self.fmt(&["image", "inspect", tag, "--format", "{{.Id}}"]),
            limit,
        )
        .filter(|id| !id.is_empty())
    }

    /// Read a file out of an image without starting a sandbox.
    ///
    /// This is how Deepsand fetches the digest the image carries for its seccomp profile:
    /// the file is inside the image, so reading it means running something, but the
    /// entrypoint is overridden so nothing from the image gets a say, and the network is
    /// off so the check cannot reach anything.
    pub fn read_file_from_image(&self, image: &str, path: &str) -> Result<String> {
        // Reading a file out of the image must not depend on the container runtime, so `docker
        // run` is not used: `docker create` only writes a container record (which even a wedged
        // daemon can do, as this machine has shown) and `docker cp` reads the image filesystem
        // directly. The seccomp verification is a launch preflight, so it must not inherit the
        // hang that `docker run` gets on a machine whose container runtime is wedged.
        let name = format!("deepsand-cat-{}", crate::now_ms());
        let probe = std::env::temp_dir().join(format!("deepsand-cat-{}-{}", std::process::id(), crate::now_ms()));
        let _ = self.try_run(&self.fmt(&["rm", "-f", &name]));
        let read = (|| -> Result<String> {
            self.run(&self.fmt(&["create", "--name", &name, image]))?;
            let mut cp_args = self.fmt(&["cp", "-"]);
            cp_args[1] = format!("{name}:{path}");
            cp_args.push(probe.display().to_string());
            self.run(&cp_args)?;
            std::fs::read_to_string(&probe).map_err(|err| {
                SandboxError::policy(format!("could not read {path} back out of the runtime image {image}: {err}"))
            })
        })();
        let _ = self.try_run(&self.fmt(&["rm", "-f", &name]));
        let _ = std::fs::remove_file(&probe);
        read.map_err(|err| match err {
            SandboxError::Docker { stderr, .. } => SandboxError::policy(format!(
                "could not read {path} out of the runtime image {image}: {stderr}"
            )),
            other => other,
        })
    }

    /// Stream a build, forwarding each output line to `sink`.
    /// Build the runtime image.
    ///
    /// `build_args` are passed as `--build-arg` pairs. They are how the tool
    /// selection reaches the image: the catalogue turns a selection into package
    /// lists and the Dockerfile installs them, so the two cannot disagree about what
    /// a project asked for.
    /// Whether the daemon's platform is `linux/amd64` or the like.
    ///
    /// The tool cache is keyed by it: a binary built for one will not run on the other.
    pub fn server_platform(&self) -> Option<String> {
        let out = self.try_run(&self.fmt(&["version", "--format", "{{.Server.Os}}/{{.Server.Arch}}"]))?;
        let out = out.trim().to_string();
        if out.is_empty() || out.starts_with('/') {
            None
        } else {
            Some(out)
        }
    }

    pub fn build(
        &self,
        context: &Path,
        tag: &str,
        build_args: &[(&str, String)],
        tool_cache: &Path,
        mut sink: impl FnMut(&str),
    ) -> Result<()> {
        let mut cmd = self.command();
        cmd.args([
            "build".as_ref(),
            "--tag".as_ref(),
            tag.as_ref(),
            "--file".as_ref(),
            context.join("Dockerfile").as_os_str(),
        ]);
        for (key, value) in build_args {
            cmd.arg("--build-arg");
            cmd.arg(format!("{key}={value}"));
        }
        // A named build context rather than a copy into the build context: a cache can be
        // hundreds of megabytes, and copying it per build would spend the time this exists to
        // save. It is passed even when empty -- the tools layer checks what is in it -- so the
        // instruction's mount always resolves.
        cmd.arg("--build-context");
        cmd.arg(format!("toolcache={}", tool_cache.display()));
        if let Some(extra) = std::env::var_os("DEEPSAND_BUILD_ARGS") {
            for part in extra.to_string_lossy().split_whitespace() {
                cmd.arg(part);
            }
        }
        cmd.arg(context.as_os_str());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|err| {
            SandboxError::DockerUnavailable(format!("could not start `docker build`: {err}"))
        })?;

        use std::io::{BufRead, BufReader};

        // Both pipes are taken before the child is shared: the readers own the pipes and the
        // watchdog owns the child.
        let stdout = child.stdout.take().map(BufReader::new);
        let stderr_reader = child.stderr.take().map(BufReader::new);

        // The clock the watchdog reads, touched by every line whichever pipe it came from, and
        // the child itself, shared so the watchdog can end it without going near a pid.
        let quiet_since = std::sync::Arc::new(std::sync::Mutex::new(std::time::Instant::now()));
        let quiet_for_watchdog = std::sync::Arc::clone(&quiet_since);
        let child = std::sync::Arc::new(std::sync::Mutex::new(child));
        let child_for_watchdog = std::sync::Arc::clone(&child);

        // Whether the build ended because it went quiet, and whether someone asked for it to
        // stop. Both are read after the wait, to say which happened.
        let stopped_for_silence = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let registered_pid = child
            .lock()
            .map(|child| child.id())
            .map_err(|_| SandboxError::policy("the build's handle was lost"))?;
        register_build(tag, registered_pid, &cancelled);

        // A build that stops talking is not going to finish. The readers below block on the
        // pipe, so nothing but the process ending can interrupt them -- and the app's own budget
        // for a build is half an hour, which is a long time to watch nothing happen.
        //
        // The first thing this checks is whether there is still a build to watch. It used to
        // `join()` instead, which meant a build that had *finished* still waited for the
        // watchdog to notice the silence that followed it -- ten minutes of a progress bar
        // frozen on the last step, which is exactly what it was written to prevent.
        let silence_flag = std::sync::Arc::clone(&stopped_for_silence);
        let watchdog = std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(5));
                let still_running = match child_for_watchdog.lock() {
                    Ok(mut child) => matches!(child.try_wait(), Ok(None)),
                    Err(_) => false,
                };
                if !still_running {
                    return;
                }
                let quiet = quiet_for_watchdog
                    .lock()
                    .map(|since| since.elapsed())
                    .unwrap_or_default();
                if !build_has_gone_quiet(quiet) {
                    continue;
                }
                tracing::warn!(
                    quiet_secs = quiet.as_secs(),
                    "the build has produced no output for {}s; stopping it",
                    quiet.as_secs()
                );
                silence_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Ok(mut child) = child_for_watchdog.lock() {
                    let _ = child.kill();
                }
                return;
            }
        });

        // Drain stdout on its own thread so a chatty build cannot deadlock
        // against the stderr reader.
        let drain = stdout.map(|reader| {
            std::thread::spawn(move || {
                let mut collected = Vec::new();
                for line in reader.lines().map_while(std::result::Result::ok) {
                    collected.push(line);
                }
                collected
            })
        });

        // Keep the last lines so a failure can say what actually went wrong. The error
        // used to read "the build failed; see the build log above", and the log lives in
        // the UI's memory and dies with the window: an operator pasted exactly that
        // sentence into a bug report and the one line that mattered -- apt refusing a
        // comma-separated package list -- was gone.
        let mut tail: Vec<String> = Vec::new();
        let keep_tail = |line: &str, tail: &mut Vec<String>| {
            if tail.len() == BUILD_TAIL_LINES {
                tail.remove(0);
            }
            tail.push(line.to_string());
        };
        // Every line goes through the filter, so none of this reaches the tail, the emit or
        // the log: the log file is the artifact a human reads after a failure, and it is the
        // one that was filled with NULs by a daemon that vanished mid-build.
        let mut sink = |line: &str| {
            let Some(line) = sanitize_output_line(line) else {
                return;
            };
            if let Ok(mut since) = quiet_since.lock() {
                *since = std::time::Instant::now();
            }
            keep_tail(&line, &mut tail);
            sink(&line);
        };

        if let Some(reader) = stderr_reader {
            for line in reader.lines().map_while(std::result::Result::ok) {
                sink(&line);
            }
        }
        if let Some(handle) = drain {
            if let Ok(lines) = handle.join() {
                for line in lines {
                    sink(&line);
                }
            }
        }

        let status = child
            .lock()
            .map_err(|_| SandboxError::policy("the build's handle was lost"))?
            .wait()?;
        unregister_build(tag);
        // The watchdog is left to notice that the build it was watching is over; joining it
        // here would block this build on the *next* thing the watchdog checks, which is how a
        // finished build sat for ten minutes with its progress bar frozen.
        drop(watchdog);

        let was_cancelled = cancelled.load(std::sync::atomic::Ordering::SeqCst);
        if was_cancelled {
            return Err(SandboxError::Docker {
                command: format!("docker build -t {tag} {}", context.display()),
                stderr: format!(
                    "the build was stopped. Nothing is wrong with the image files, and starting \
                     it again carries on from the steps that had already finished.\n\n{}",
                    describe_build_failure(&tail)
                ),
            });
        }
        if stopped_for_silence.load(std::sync::atomic::Ordering::SeqCst) {
            // A fact rather than a diagnosis: it produced nothing for the limit, so it was
            // stopped. Whatever it did say is in the log and in the tail below.
            return Err(SandboxError::Docker {
                command: format!("docker build -t {tag} {}", context.display()),
                stderr: format!(
                    "the build produced no output for {} minutes, so it was stopped. Its output \
                     up to that point is in the build log. The step it was on is the last line \
                     of it, and starting the build again resumes from the steps that finished.\n\n{}",
                    BUILD_SILENCE_LIMIT.as_secs() / 60,
                    describe_build_failure(&tail)
                ),
            });
        }
        if !status.success() {
            return Err(SandboxError::Docker {
                command: format!("docker build -t {tag} {}", context.display()),
                stderr: describe_build_failure(&tail),
            });
        }
        Ok(())
    }

    /// Copy a directory's contents into a running container.
    ///
    /// A trailing `.` on the source is what makes this copy the *contents* rather than the
    /// directory itself: `/usr/local/bin/.` lands in `/usr/local/bin`, while `/usr/local/bin`
    /// would land in `/usr/local/bin/bin`. That distinction is the difference between a tool
    /// being on `PATH` and being invisible.
    ///
    /// `docker cp` rather than a mount because the container is already running and its mounts
    /// were fixed when it started.
    pub fn copy_into_container(&self, container: &str, from: &Path, to: &str) -> Result<()> {
        self.copy_into_container_within(container, from, to, Self::COMMAND_TIMEOUT)
    }

    /// The same copy with a caller-supplied leash. A directory can be much larger than one
    /// file, and `docker cp` streams all of it, so the folder path gets a longer but still
    /// bounded clock of its own.
    pub fn copy_into_container_within(
        &self,
        container: &str,
        from: &Path,
        to: &str,
        limit: std::time::Duration,
    ) -> Result<()> {
        let source = format!("{}{}.", from.display(), std::path::MAIN_SEPARATOR);
        self.run_within(
            &self.fmt(&["cp", &source, &format!("{container}:{to}")]),
            limit,
        )?;
        Ok(())
    }

    pub fn volume_create(&self, name: &str) -> Result<()> {
        self.volume_create_within(name, Self::COMMAND_TIMEOUT)
    }

    /// The same, with the start path's shorter leash. `begin_start` is held across this call, so
    /// a daemon that has stopped answering must not keep the project "already starting" for the
    /// full command timeout.
    pub fn volume_create_within(
        &self,
        name: &str,
        limit: std::time::Duration,
    ) -> Result<()> {
        if self
            .try_run_within(
                &self.fmt(&["volume", "inspect", name, "--format", "{{.Name}}"]),
                limit,
            )
            .is_some_and(|out| !out.is_empty())
        {
            return Ok(());
        }
        self.run_within(
            &self.fmt(&[
                "volume",
                "create",
                "--label",
                LABEL_MANAGED,
                name,
            ]),
            limit,
        )
        .map(|_| ())
    }

    /// Remove a volume, reporting whether Docker actually did it.
    ///
    /// The cleanup paths used to ignore this answer because there was nothing to say. The
    /// wipe-data command is different: it must not tell the operator their conversation
    /// history is gone while Docker still holds the volume, so the failure has to travel.
    pub fn volume_remove(&self, name: &str) -> Result<()> {
        self.run(&self.fmt(&["volume", "rm", name])).map(|_| ())
    }

    pub fn volume_exists(&self, name: &str) -> bool {
        self.volume_exists_within(name, Self::COMMAND_TIMEOUT)
    }

    /// The same, with the start path's shorter leash.
    pub fn volume_exists_within(&self, name: &str, limit: std::time::Duration) -> bool {
        self.try_run_within(
            &self.fmt(&["volume", "inspect", name, "--format", "{{.Name}}"]),
            limit,
        )
        .is_some_and(|out| out == name)
    }

    /// Does the sandbox's session volume already hold a DeepCode session index?
    ///
    /// This matters because `deepcode --last` calls `process.exit(1)` with
    /// "No previous sessions found for the current project." when the index is
    /// missing, so resuming has to be *verified* rather than assumed. The probe
    /// is a throwaway container with the sandbox's restrictions minus the
    /// network, running a fixed argument vector with no interpolated shell.
    /// Write `contents` to `path` inside a running container.
    ///
    /// Used to change a setting on a sandbox that is already running, and to put a pasted
    /// attachment where the agent can read it: the file lives in the container's named
    /// volume, which the host cannot address as a path, so it is written through `docker exec`
    /// with the bytes on stdin rather than by building a command string.
    ///
    /// **The exec runs as uid 1000, not as root.** The sandbox drops `CAP_DAC_OVERRIDE`, so
    /// root inside it is bound by permission bits like anyone else -- and `/home/deepcode` and
    /// its volume are owned by 1000. Writing as root into a 755 directory owned by 1000 fails
    /// with EACCES. It used to do exactly that, and the failure was invisible: the script ended
    /// in `|| true`, so `docker exec` exited 0 and the window typed a path into the agent's
    /// prompt for a file that had never been created. Running as the owner removes the need for
    /// both the chown and the swallow, so a failed write now fails the call.
    pub fn write_into_container(&self, container: &str, path: &str, contents: &[u8]) -> Result<()> {
        let mut cmd = self.command();
        cmd.args(self.fmt(&write_exec_args(container, path)));
        cmd.stdin(std::process::Stdio::piped());
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());

        let mut child = cmd.spawn().map_err(|err| SandboxError::Docker {
            command: "docker exec".into(),
            stderr: err.to_string(),
        })?;
        {
            use std::io::Write as _;
            let mut stdin = child.stdin.take().ok_or_else(|| SandboxError::Docker {
                command: "docker exec".into(),
                stderr: "could not open the container's stdin".into(),
            })?;
            stdin.write_all(contents).map_err(|err| SandboxError::Docker {
                command: "docker exec".into(),
                stderr: format!("could not write into the container: {err}"),
            })?;
            // Dropped here, which closes the pipe and lets `cat` finish.
        }
        let output = child.wait_with_output().map_err(|err| SandboxError::Docker {
            command: "docker exec".into(),
            stderr: err.to_string(),
        })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(SandboxError::Docker {
                command: "docker exec".into(),
                stderr: format!("could not write {path} in the running sandbox: {}", stderr.trim()),
            });
        }
        Ok(())
    }

    /// Whether a running container has a non-empty regular file at `path`, readable by the
    /// sandbox user.
    ///
    /// A write that reports success is still a claim, and this is how it is checked. The
    /// failure that made this necessary was a write into a directory uid 1000 owns while the
    /// exec ran as root: it returned 0, the window typed the path into the agent's prompt, and
    /// there was nothing at the other end. An attachment the agent cannot open is worse than a
    /// refusal, because the refusal says what happened.
    pub fn container_has_file(&self, container: &str, path: &str) -> Result<bool> {
        let mut cmd = self.command();
        cmd.args(self.fmt(&["exec", "-u", SANDBOX_UID, container, "test", "-s", path]));
        let output = cmd.output().map_err(|err| SandboxError::Docker {
            command: "docker exec".into(),
            stderr: err.to_string(),
        })?;
        Ok(output.status.success())
    }

    /// Whether a running container has a directory at `path`.
    ///
    /// A copied tree is checked the same way a copied file is: the host says it copied, and
    /// the sandbox is asked whether it can see the result.
    pub fn container_has_dir(&self, container: &str, path: &str) -> Result<bool> {
        let mut cmd = self.command();
        cmd.args(self.fmt(&["exec", "-u", SANDBOX_UID, container, "test", "-d", path]));
        let output = cmd.output().map_err(|err| SandboxError::Docker {
            command: "docker exec".into(),
            stderr: err.to_string(),
        })?;
        Ok(output.status.success())
    }

    /// Create a directory inside a running container, parents and all.
    ///
    /// `write_into_container` writes with `cat >`, which cannot create the directory it writes
    /// into, so anything that needs a new one asks for this first. It runs as the sandbox user
    /// for the same reason the write does: root in a sandbox without `CAP_DAC_OVERRIDE` cannot
    /// create anything in a directory owned by uid 1000.
    pub fn make_dirs_in_container(&self, container: &str, path: &str) -> Result<()> {
        let mut cmd = self.command();
        // The same shape as the write above: the path goes in as `$1` rather than into the
        // script, so a quote or a space in it cannot become part of a command.
        cmd.args(self.fmt(&mkdir_exec_args(container, path)));
        let output = cmd.output().map_err(|err| SandboxError::Docker {
            command: "docker exec".into(),
            stderr: err.to_string(),
        })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(SandboxError::Docker {
                command: "docker exec".into(),
                stderr: format!("could not create {path} in the running sandbox: {}", stderr.trim()),
            });
        }
        Ok(())
    }

    /// Hand a copied tree to the sandbox user.
    ///
    /// `docker cp` creates entries as root. Root in this container has `CAP_CHOWN` but not
    /// `CAP_DAC_OVERRIDE`, so it can hand ownership over; the agent then reads and (for a
    /// writable use) edits the copy without needing the host path at all.
    pub fn chown_in_container(&self, container: &str, path: &str) -> Result<()> {
        let mut cmd = self.command();
        cmd.args(
            self.fmt(&["exec", "-u", "0:0", container, "chown", "-R", SANDBOX_UID, path]),
        );
        let output = cmd.output().map_err(|err| SandboxError::Docker {
            command: "docker exec".into(),
            stderr: err.to_string(),
        })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(SandboxError::Docker {
                command: "docker exec".into(),
                stderr: format!("could not hand {path} to the sandbox user: {}", stderr.trim()),
            });
        }
        Ok(())
    }

    pub fn volume_has_session_index(&self, volume: &str, image: &str) -> bool {
        if !self.volume_exists_within(volume, Self::START_LEASH) {
            return false;
        }
        let mut args = self.fmt(&[
            "run",
            "--rm",
            "--network=none",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user=0:0",
            "--entrypoint=/usr/bin/find",
            "-v",
        ]);
        args.push(format!("{volume}:/deepsand-probe:ro"));
        args.push(image.to_string());
        for arg in ["/deepsand-probe", "-name", "sessions-index.json", "-print", "-quit"] {
            args.push(arg.to_string());
        }

        self.try_run_within(&args, std::time::Duration::from_secs(10))
            .is_some_and(|out| out.contains("sessions-index.json"))
    }

    /// Read the project's DeepCode `sessions-index.json` from its state volume.
    ///
    /// The volume is mounted read-only in a throwaway container with the same restrictions as
    /// `volume_has_session_index`; `/bin/cat` reads one fixed path and no shell is involved.
    /// DeepCode derives the project directory from its `/workspace` root, which is `-workspace`.
    /// An absent volume or absent file is `Ok(None)`; a daemon that could not answer is an
    /// error, because "could not read" must not look like "no unfinished session".
    pub fn volume_session_index(&self, volume: &str, image: &str) -> Result<Option<String>> {
        if !self.volume_exists_within(volume, Self::START_LEASH) {
            return Ok(None);
        }
        let mut args = self.fmt(&[
            "run",
            "--rm",
            "--network=none",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user=0:0",
            "--entrypoint=/bin/cat",
            "-v",
        ]);
        args.push(format!("{volume}:/deepsand-probe:ro"));
        args.push(image.to_string());
        args.push("/deepsand-probe/projects/-workspace/sessions-index.json".to_string());
        match self.run_within(&args, Self::START_LEASH) {
            Ok(text) if text.contains('\0') => Err(SandboxError::Docker {
                command: format!("{} volume_session_index {volume}", self.program.display()),
                stderr: "the session index came back with NUL bytes; treating the read as failed"
                    .to_string(),
            }),
            Ok(text) => Ok(Some(text)),
            Err(err) if err.to_string().contains("No such file or directory") => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Verify that a host directory really can be bind-mounted *and read*.
    ///
    /// This exists because the failure mode is silent and deeply confusing.
    /// Docker Desktop only shares directories listed under
    /// Settings -> Resources -> File Sharing. When a path is not shared, or the
    /// file-sharing service is misbehaving, the bind mount does not fail: the
    /// directory appears inside the container, but every entry in it appears as a
    /// zero-length *directory*. `ls` shows the names, so the mount looks fine,
    /// yet no file's contents can be read.
    ///
    /// Since the project directory is always bind-mounted, that would make
    /// Deepsand look broken rather than misconfigured. So a probe file is written
    /// on the host and read back through a container that has the directory
    /// mounted, and the answer is a plain-language verdict instead of a mystery.
    ///
    /// The container is *created* but never *started*, because starting one is the one
    /// step a wedged runtime refuses while `version`, `images`, `create` and `cp` keep
    /// answering on this machine. `docker cp` still reads the file through the daemon's
    /// view of the bind mount, so a directory the container would not be able to see is
    /// still caught; a directory that is merely waiting on a stuck runtime is not.
    pub fn check_host_sharing(&self, dir: &Path, image: &str) -> SharingCheck {
        let token = format!("deepsand-sharing-probe-{}", crate::now_ms());
        let probe = dir.join(&token);

        if let Err(err) = std::fs::write(&probe, &token) {
            return SharingCheck::unavailable(format!(
                "Deepsand could not write a probe file into {} ({err}). The project directory has to be \
                 writable by your own account before it can be shared with a container.",
                dir.display()
            ));
        }

        // The probe answers one question -- can a container read this host directory? -- so it is
        // run against whichever image can answer it. The image the plan would use is tried first,
        // but an image that has not been built yet is not a reason to fail: docker would try to
        // pull it and report "pull access denied", which says nothing about the mount. A local
        // runtime image answers just as well.
        //
        // Nothing is started, for the same reason `read_file_from_image` starts nothing: this
        // machine's container runtime wedges while the rest of the daemon -- version, images,
        // create, cp -- keeps answering. A `docker run` here burns its leash on a directory a
        // container can read perfectly well, and the launch is refused for a wedge that has
        // nothing to do with file sharing. `docker create` records the bind mount and `docker cp`
        // reads the probe file back through the daemon's own view of the host -- the same
        // file-sharing layer the launch depends on -- so a genuinely unshared directory still
        // fails, and it fails carrying docker's own words instead of a timeout sentence of ours.
        // Each step is bounded by `SHARING_PROBE_LEASH` rather than by the full command timeout,
        // and silence ends the probe at once: an unanswered `create` or `cp` says something about
        // Docker Desktop, and trying the same thing again on another image would only spend the
        // leash a second time. Docker answering "no" is the case worth a second candidate.
        let attempt = |image: &str| -> ProbeAttempt {
            // The name carries the millisecond it was made in, so it cannot collide with a
            // container from an earlier run -- which is why there is no reclaiming `rm` before the
            // create. That rm used to be here, and on a daemon that has stopped answering it was
            // another command to wait out.
            let name = format!("deepsand-sharing-{}", crate::now_ms());
            let host = std::env::temp_dir().join(format!(
                "deepsand-sharing-{}-{}",
                std::process::id(),
                crate::now_ms()
            ));
            let read = (|| -> ProbeAttempt {
                match self.probe_step(&Self::sharing_probe_create_args(
                    image,
                    dir,
                    &name,
                    std::process::id(),
                )) {
                    ProbeStep::Silent => return ProbeAttempt::Silent,
                    ProbeStep::Answered(Err(why)) => return ProbeAttempt::Refused(why),
                    ProbeStep::Answered(Ok(_)) => {}
                }
                let from = format!("{name}:/deepsand-probe/{token}");
                match self.probe_step(&self.fmt(&["cp", &from, &host.display().to_string()])) {
                    ProbeStep::Silent => return ProbeAttempt::Silent,
                    ProbeStep::Answered(Err(why)) => return ProbeAttempt::Refused(why),
                    ProbeStep::Answered(Ok(_)) => {}
                }
                match std::fs::read_to_string(&host) {
                    Ok(text) => ProbeAttempt::Read(text),
                    Err(err) => ProbeAttempt::Refused(format!(
                        "the probe file could be copied out of {image} but not read back: {err}"
                    )),
                }
            })();
            let _ = self.try_run_within(
                &self.fmt(&["rm", "-f", &name]),
                SHARING_PROBE_CLEANUP_LEASH,
            );
            let _ = std::fs::remove_file(&host);
            read
        };

        // A listing that failed leaves only the named image to try. That is enough: the probe's
        // question is about the directory, and a daemon that cannot list images will fail on the
        // named one too, which the attempt below turns into the sentence it deserves.
        let candidates: Vec<String> = std::iter::once(image.to_string())
            .chain(
                self.local_runtime_images()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|tag| tag != image)
                    .take(1),
            )
            .collect();

        let mut last_detail = String::from("no image was available to run the probe");
        for candidate in &candidates {
            match attempt(candidate) {
                ProbeAttempt::Read(out) if out.contains(&token) => {
                    let _ = std::fs::remove_file(&probe);
                    return SharingCheck::ok();
                }
                ProbeAttempt::Read(out) => {
                    last_detail = format!(
                        "the probe ran on {candidate} but did not return its token ({out:?})"
                    )
                }
                ProbeAttempt::Refused(why) => {
                    last_detail = format!("running the probe on {candidate} failed: {why}")
                }
                ProbeAttempt::Silent => {
                    let _ = std::fs::remove_file(&probe);
                    return SharingCheck::no_answer(format!(
                        "Docker accepted the probe for {} and then did not answer within {}s, so it \
                         was killed. A probe that works answers in well under a second, so this is \
                         Docker Desktop's file sharing not responding rather than anything about \
                         the directory: restart Docker Desktop, then try again.",
                        dir.display(),
                        SHARING_PROBE_LEASH.as_secs()
                    ));
                }
            }
        }
        let _ = std::fs::remove_file(&probe);

        SharingCheck::unavailable(format!(
            "Docker could not read a probe file from {} inside a container, so a bind mount would \
             look like an empty directory to DeepCode.\n\nOn Docker Desktop, add the drive that \
             holds your projects under Settings -> Resources -> File Sharing, choose Apply & \
             Restart, then try again. On Linux, check that the path is visible to the daemon.\n\n\
             Docker itself said: {last_detail}",
            dir.display()
        ))
    }

    /// One bounded step of the sharing probe.
    ///
    /// The leash is the probe's own, not the command timeout: this runs while the operator is
    /// looking at a start that has not finished.
    fn probe_step(&self, args: &[String]) -> ProbeStep {
        let mut cmd = self.command();
        cmd.args(args.iter().map(std::ffi::OsString::from));
        match wait_bounded_typed(cmd, SHARING_PROBE_LEASH) {
            Err(BoundedFailure::NoAnswer { .. }) => ProbeStep::Silent,
            Err(BoundedFailure::Refused(why)) => ProbeStep::Answered(Err(why)),
            Ok(output) if !output.status.success() => ProbeStep::Answered(Err(format!(
                "it answered with an error: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))),
            Ok(output) => ProbeStep::Answered(Ok(
                String::from_utf8_lossy(&output.stdout).trim().to_string()
            )),
        }
    }

    /// The `docker create` argv for the sharing probe.
    ///
    /// It declares the bind mount and names the container so it can be removed afterwards, but it
    /// starts nothing. Kept as a pure function, and without `run`, so a test can assert that the
    /// sharing check never depends on the step a wedged runtime refuses.
    ///
    /// It carries the managed label so the startup sweep can remove one that a failed probe left
    /// behind: the removal at the end of a probe is itself a bounded best-effort command, and a
    /// daemon that has stopped answering is exactly what leaves a container nobody owns. Three of
    /// these were found on this machine after one stalled probe, invisible to `prune_orphans`
    /// because they carried no label to be found by.
    ///
    /// It records its owner as well: a probe left behind by a process that has since died is
    /// residue, but one belonging to a live `deepsandctl` is not this window's to remove.
    fn sharing_probe_create_args(image: &str, dir: &Path, name: &str, owner_pid: u32) -> Vec<String> {
        vec![
            "create".to_string(),
            "--name".to_string(),
            name.to_string(),
            "--label".to_string(),
            LABEL_MANAGED.to_string(),
            "--label".to_string(),
            format!("{LABEL_OWNER}={owner_pid}"),
            "--network=none".to_string(),
            "-v".to_string(),
            format!("{}:/deepsand-probe:ro", dir.display()),
            image.to_string(),
        ]
    }

    /// Every local runtime image, newest first.
    ///
    /// The sharing probe can run on any of them; a plan whose image has not been built yet must
    /// not turn "image missing" into "the mount is unreadable".
    ///
    /// A failed listing is an `Err`, not an empty list. The two used to be the same value, and
    /// that is how a wedged daemon was reported as "no runtime image exists to start a test
    /// container from" -- a sentence about a missing image that sent the operator looking in the
    /// wrong place. "I could not ask" and "there are none" must not look the same before a
    /// decision is made.
    fn local_runtime_images(&self) -> std::result::Result<Vec<String>, String> {
        self.local_runtime_images_within(Self::COMMAND_TIMEOUT)
    }

    /// The same listing with the caller's leash, for a path that must not outwait its caller.
    fn local_runtime_images_within(
        &self,
        leash: std::time::Duration,
    ) -> std::result::Result<Vec<String>, String> {
        let listing = self
            .try_run_within(
                &self.fmt(&["images", "--format", "{{.CreatedAt}}\t{{.Repository}}:{{.Tag}}"]),
                leash,
            )
            .ok_or_else(|| "the Docker engine did not answer while listing local images".to_string())?;
        let mut found: Vec<(String, String)> = listing
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .filter(|(_, tag)| tag.starts_with("deepsand/runtime:"))
            .map(|(when, tag)| (when.to_string(), tag.to_string()))
            .collect();
        found.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(found.into_iter().map(|(_, tag)| tag).collect())
    }

    /// Create the per-project bridge network used by the restricted egress mode.
    pub fn network_ensure(&self, name: &str) -> Result<String> {
        if let Some(gateway) = self.network_gateway(name) {
            return Ok(gateway);
        }
        let _ = self.try_run(&self.fmt(&["network", "create", "--label", LABEL_MANAGED, name]));
        self.network_gateway(name).ok_or_else(|| SandboxError::Docker {
            command: format!("docker network create {name}"),
            stderr: "the network was created but no gateway address could be read back".to_string(),
        })
    }

    pub fn network_gateway(&self, name: &str) -> Option<String> {
        let gateway = self.try_run(&self.fmt(&[
            "network",
            "inspect",
            name,
            "--format",
            "{{range .IPAM.Config}}{{.Gateway}}{{end}}",
        ]))?;
        if gateway.is_empty() {
            None
        } else {
            Some(gateway)
        }
    }

    pub fn network_remove(&self, name: &str) {
        let _ = self.try_run(&self.fmt(&["network", "rm", name]));
    }

    /// One label's value on an *image*, or `None` if it cannot be read.
    ///
    /// Used to ask an image what it was built with rather than inferring it from the
    /// settings that requested the build. Those can have changed since, and a snapshot
    /// that contradicts the image is worse than no snapshot.
    pub fn image_label(&self, tag: &str, key: &str) -> Option<String> {
        self.image_label_within(tag, key, Self::COMMAND_TIMEOUT)
    }

    /// The same, with the start path's shorter leash.
    pub fn image_label_within(
        &self,
        tag: &str,
        key: &str,
        limit: std::time::Duration,
    ) -> Option<String> {
        let template = format!("{{{{index .Config.Labels \"{key}\"}}}}");
        let out = self.try_run_within(
            &self.fmt(&["image", "inspect", "-f", &template, tag]),
            limit,
        )?;
        let out = out.trim().to_string();
        if out.is_empty() || out == "<no value>" {
            None
        } else {
            Some(out)
        }
    }

    /// One label's value on a container, or `None` if it does not exist or lacks it.
    ///
    /// `index` rather than a dotted path, because a missing label then yields
    /// `<no value>` instead of a template error, which is what makes "does this
    /// container carry our marker" answerable without a second call.
    pub fn container_label(&self, name: &str, key: &str) -> Option<String> {
        let template = format!("{{{{index .Config.Labels \"{key}\"}}}}");
        let out = self.try_run(&self.fmt(&["inspect", "-f", &template, name]))?;
        let out = out.trim().to_string();
        if out.is_empty() || out == "<no value>" {
            None
        } else {
            Some(out)
        }
    }

    /// A one-line description of a container's state, or `None` if it does not exist.
    ///
    /// Used in the message the operator sees when a stale container is cleared, so the
    /// message can say what was cleared rather than just that something was.
    pub fn container_summary(&self, name: &str) -> Option<String> {
        let out = self.try_run(&self.fmt(&["inspect", "-f", "{{.State.Status}} {{.Id}}", name]))?;
        let mut parts = out.split_whitespace();
        let status = parts.next().unwrap_or("unknown");
        let id = parts.next().unwrap_or("");
        let short = &id[..id.len().min(12)];
        if short.is_empty() {
            Some(status.to_string())
        } else {
            Some(format!("{status}, {short}"))
        }
    }

    /// Free a container name, returning a description of what was holding it.
    ///
    /// Called immediately before `docker run`, because a name that is still held is a
    /// failure the operator cannot act on: they asked to run the project, and the
    /// answer "that name is in use" tells them nothing they can do about it.
    pub fn reclaim_container_name(&self, name: &str) -> Option<String> {
        let summary = self.container_summary(name)?;
        self.remove_container(name);
        Some(summary)
    }

    /// Force-remove a container by name, returning whether it is actually gone.
    ///
    /// Thaws first, always, including for a container this process never froze: a leftover from
    /// a crash can be frozen too, and every removal path goes through here. Each step is bounded
    /// by `REMOVAL_LEASH` rather than the command timeout, because this runs on the Stop
    /// button's thread and a removal that is refused now is residue the sweep removes later.
    ///
    /// The old signature returned nothing and callers reported success unconditionally. On a
    /// wedged daemon every `docker rm` timed out while the log said "removed", so the sweep kept
    /// reporting cleanup that had not happened. The boolean is now the command's own outcome.
    pub fn remove_container(&self, name: &str) -> bool {
        let _ = self.try_run_within(&self.fmt(&["unpause", name]), REMOVAL_LEASH);
        let args = self.fmt(&["rm", "-f", "-v", name]);
        match self.run_within(&args, REMOVAL_LEASH) {
            Ok(_) => true,
            Err(err) => container_already_gone(&err.to_string()),
        }
    }

    /// Freeze every process in a container.
    ///
    /// This is how a sandbox is held while the operator has a permission dialog open: the agent
    /// cannot run at all, so it cannot work ahead on an answer it has not been given. Returns
    /// whether Docker accepted it -- a container that is not running cannot be paused, and that
    /// is not worth failing over, because the fallback is simply that it was not frozen.
    pub fn pause_container(&self, name: &str) -> bool {
        self.try_run(&self.fmt(&["pause", name])).is_some()
    }

    /// Thaw a frozen container. Safe to call when it is not paused.
    pub fn unpause_container(&self, name: &str) -> bool {
        self.try_run(&self.fmt(&["unpause", name])).is_some()
    }

    /// Thaw a frozen container with a bounded wait, for a path the operator is watching.
    ///
    /// A stop that is waiting on a wedged daemon is a button that says "Stopping..." and
    /// never moves; the container is removed on this same path, where a refusal is also
    /// residue for the sweep.
    pub fn unpause_container_within(&self, name: &str, leash: std::time::Duration) -> bool {
        self.try_run_within(&self.fmt(&["unpause", name]), leash)
            .is_some()
    }

    /// Whether a container exists and is frozen.
    pub fn container_paused(&self, name: &str) -> bool {
        self.try_run(&self.fmt(&["inspect", "-f", "{{.State.Paused}}", name]))
            .is_some_and(|out| out == "true")
    }

    /// Whether a container is paused, bounded, with "could not ask" kept separate.
    ///
    /// This is used after an unpause command reported failure. Docker can return an error for
    /// an unpause that in fact worked (or was already unnecessary), and proceeding to write is
    /// what keeps a first keystroke. `None` must not be read as "not paused": if the daemon did
    /// not answer, the safe answer is to report the input as undelivered rather than write into
    /// a frozen PTY.
    pub fn container_paused_within(
        &self,
        name: &str,
        leash: std::time::Duration,
    ) -> Option<bool> {
        self.try_run_within(&self.fmt(&["inspect", "-f", "{{.State.Paused}}", name]), leash)
            .map(|out| out == "true")
    }

    pub fn container_running(&self, name: &str) -> bool {
        self.try_run(&self.fmt(&["inspect", "-f", "{{.State.Running}}", name]))
            .is_some_and(|out| out == "true")
    }

    /// Names of every running container, bounded.
    ///
    /// The idle stage subtracts the containers its own idle sessions own: those are about to be
    /// stopped deliberately, so they are not a reason to keep the whole VM alive. A container it
    /// cannot account for is. `None` means the question could not be asked, which is never zero.
    pub fn running_container_names_within(
        &self,
        leash: std::time::Duration,
    ) -> Option<Vec<String>> {
        self.try_run_within(&self.fmt(&["ps", "--format", "{{.Names}}"]), leash)
            .map(|out| {
                out.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_string)
                    .collect()
            })
    }

    /// Every container Deepsand has created that carries the managed label, by name.
    ///
    /// Kept for callers that only need names. The label alone is not the whole of "ours": a
    /// build before the label was written on probe containers left some behind, which is what
    /// [`Self::container_inventory`] exists to see.
    pub fn managed_containers(&self) -> Vec<String> {
        self.try_run(&self.fmt(&[
            "ps",
            "-a",
            "--filter",
            &format!("label={LABEL_MANAGED}"),
            "--format",
            "{{.Names}}",
        ]))
        .map(|out| out.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
    }

    /// Every container Deepsand created, with the fields an inventory needs.
    ///
    /// One `docker ps` call rather than an `inspect` per container: the app asks this on a
    /// timer, and each Docker CLI invocation costs 180-600 ms here. A daemon that does not
    /// answer is an error rather than an empty list, because "no containers" shown for a
    /// Docker that is down is a claim the operator would act on.
    ///
    /// `runtime_image` is the configured stem. It is what recognises a container whose labels
    /// predate the managed marker -- the name prefix and the runtime image together are still
    /// unambiguous, and they are what let the probe containers from an older build be found.
    pub fn container_inventory(&self, runtime_image: &str) -> Result<Vec<ManagedContainer>> {
        let out = self
            .try_run_within(
                &self.fmt(&["ps", "-a", "--format", "{{json .}}"]),
                INVENTORY_LEASH,
            )
            .ok_or_else(|| SandboxError::Docker {
                command: "docker ps -a".to_string(),
                stderr: format!(
                    "the daemon did not answer within {}s, so no container inventory could be read",
                    INVENTORY_LEASH.as_secs()
                ),
            })?;
        Ok(out
            .lines()
            .filter_map(|line| parse_ps_container(line, runtime_image))
            .collect())
    }

    /// Remove Deepsand containers that nothing owns.
    ///
    /// Used at startup and on the way out, when this process has no sessions at all. It used to
    /// mean "every container of ours is residue", which stopped being true once `deepsandctl`
    /// and a second instance could be running their own sandboxes: the caller decides, with the
    /// same owner rule the sweep uses. A container left by a dead process is removed; one whose
    /// owner is still running is kept.
    pub fn prune_orphans(
        &self,
        runtime_image: &str,
        keep: impl Fn(&ManagedContainer) -> bool,
    ) -> Vec<String> {
        let mut removed = Vec::new();
        for container in self.container_inventory(runtime_image).unwrap_or_default() {
            if !keep(&container) {
                if !self.remove_container(&container.name) {
                    // A daemon that stopped answering will not answer the next removal either.
                    // Stop here rather than spending a leash per container in the inventory.
                    break;
                }
                removed.push(container.name);
            }
        }
        removed
    }

    /// Every image Docker has, with what the cleanup decides on.
    ///
    /// Two listing calls and one inspect, never one call per image: each Docker CLI invocation
    /// costs 180-600 ms here, and a machine with a dozen images would otherwise spend ten
    /// seconds before the sweep had decided anything.
    ///
    /// `docker images --format` cannot report labels (its format context has no `.Labels`), and
    /// `docker image inspect` cannot ask for a label that an image does not have -- a plain
    /// `{{index .Config.Labels "..."}}` fails the whole template on a foreign image. So "ours"
    /// is answered by the *filter* form, which is the one place Docker answers that question
    /// without a template, and the inspect only asks for the id and the creation time.
    ///
    /// A daemon that does not answer is an error, not an empty inventory: "nothing to clean" and
    /// "could not ask" must not look the same, because one of them is followed by deletions
    /// elsewhere.
    pub fn image_inventory(&self, runtime_image: &str) -> Result<Vec<crate::image_gc::ImageEntry>> {
        let listing = self
            .try_run_within(
                &self.fmt(&[
                    "images",
                    "--no-trunc",
                    "--format",
                    "{{.ID}}|{{.Repository}}|{{.Tag}}|{{.Size}}",
                ]),
                INVENTORY_LEASH,
            )
            .ok_or_else(|| SandboxError::Docker {
                command: "docker images".to_string(),
                stderr: format!(
                    "the daemon did not answer within {}s, so no image inventory could be read",
                    INVENTORY_LEASH.as_secs()
                ),
            })?;

        let labelled: Vec<String> = self
            .try_run_within(
                &self.fmt(&[
                    "images",
                    "--no-trunc",
                    "--filter",
                    &format!("label={LABEL_DEEPCODE_VERSION}"),
                    "--format",
                    "{{.ID}}",
                ]),
                INVENTORY_LEASH,
            )
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();

        let mut entries = Vec::new();
        for line in listing.lines() {
            let mut fields = line.splitn(4, '|');
            let (Some(id), Some(repository), Some(tag), Some(size)) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            let id = id.trim();
            if id.is_empty() {
                continue;
            }
            let reference = if repository == "<none>" || tag == "<none>" {
                crate::image_gc::DANGLING_REFERENCE.to_string()
            } else {
                format!("{}:{}", repository.trim(), tag.trim())
            };
            entries.push(crate::image_gc::ImageEntry {
                ours: labelled.iter().any(|labelled_id| labelled_id == id)
                    || crate::image_gc::looks_like_ours(runtime_image, &reference),
                reference,
                id: id.to_string(),
                size: size.trim().to_string(),
                created_ms: None,
            });
        }

        // One inspect for every image's creation time. A tag can move under us, so a failure
        // here is not fatal: the entries keep `created_ms: None`, which the policy reads as
        // "unknown age, do not touch".
        if !entries.is_empty() {
            let mut args = self.fmt(&["image", "inspect", "--format", "{{.Id}}|{{.Created}}"]);
            args.extend(entries.iter().map(|entry| entry.id.clone()));
            if let Some(out) = self.try_run_within(&args, INVENTORY_LEASH) {
                for line in out.lines() {
                    let Some((id, created)) = line.split_once('|') else {
                        continue;
                    };
                    let created_ms = crate::ms_from_iso(created.trim());
                    if let Some(entry) = entries.iter_mut().find(|entry| entry.id == id.trim()) {
                        entry.created_ms = created_ms;
                    }
                }
            }
        }

        Ok(entries)
    }

    /// The image id of every container in this daemon, whoever created it.
    ///
    /// Deliberately not filtered to our label: an image that a *foreign* container uses must not
    /// be removed either. The id is the only identity worth matching, because a container may
    /// name an image by a tag that has since moved to something else.
    pub fn images_in_use(&self) -> Result<Vec<String>> {
        let listing = self
            .try_run_within(&self.fmt(&["ps", "-aq"]), INVENTORY_LEASH)
            .ok_or_else(|| SandboxError::Docker {
                command: "docker ps -aq".to_string(),
                stderr: format!(
                    "the daemon did not answer within {}s, so the images in use could not be read",
                    INVENTORY_LEASH.as_secs()
                ),
            })?;
        let ids: Vec<String> = listing
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut args = self.fmt(&["container", "inspect", "--format", "{{.Image}}"]);
        args.extend(ids);
        let out = self
            .try_run_within(&args, INVENTORY_LEASH)
            .ok_or_else(|| SandboxError::Docker {
                command: "docker container inspect".to_string(),
                stderr: "a container inventory was readable but its images were not; refusing to decide what to delete"
                    .to_string(),
            })?;
        Ok(out
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// Remove one image by tag or id.
    ///
    /// No `--force`, and no `-f`: an image a container is using is not ours to tear out, and a
    /// refusal is information (the plan was wrong about something) rather than an obstacle to
    /// push through.
    pub fn remove_image(&self, reference: &str) -> bool {
        self.try_run_within(&self.fmt(&["rmi", reference]), REMOVAL_LEASH)
            .is_some()
    }

    /// Remove the images no project would run and no container uses.
    ///
    /// The order matters: what is in use is read *first*, so a failure to answer leaves the
    /// sweep with nothing to do rather than with a plan built on half the facts. Every rule
    /// about what may go lives in [`crate::image_gc::plan`]; this only gathers and executes.
    pub fn prune_images(
        &self,
        runtime_image: &str,
        wanted_tags: &[String],
        grace_ms: i64,
    ) -> Result<crate::image_gc::Report> {
        let used = self.images_in_use()?;
        let images = self.image_inventory(runtime_image)?;
        let decisions =
            crate::image_gc::plan(&images, runtime_image, wanted_tags, &used, crate::now_ms(), grace_ms);

        let mut report = crate::image_gc::Report {
            decisions,
            removed: Vec::new(),
            failed: Vec::new(),
        };
        let targets: Vec<(String, String)> = report
            .decisions
            .iter()
            .filter(|decision| decision.is_removal())
            .map(|decision| {
                // A dangling image has no tag to name it by, so it goes by id.
                let target = if decision.reference == crate::image_gc::DANGLING_REFERENCE {
                    decision.id.clone()
                } else {
                    decision.reference.clone()
                };
                (decision.reference.clone(), target)
            })
            .collect();
        for (reference, target) in targets {
            if self.remove_image(&target) {
                report.removed.push(reference);
            } else {
                report.failed.push(reference);
            }
        }
        Ok(report)
    }
}

/// Whether `tag` is an image built from `stem`: the base tag itself, or one of the derived tags
/// (`<stem>-t<tools>-r<revision>`) that projects actually run.
///
/// This is the question behind the window's "image missing" badge. It used to be answered with
/// `image inspect <stem>`, and the base tag is built by `runtime/scripts/build-image.mjs` only --
/// the app builds the derived tags and never the base one. So the badge was wrong in both
/// directions before this: it survived on an image nothing ran, and once the sweep removed that
/// image it reported "missing" forever while every project's own image existed.
///
/// Looser than [`crate::image_gc::looks_like_ours`] on purpose: that one decides what may be
/// *deleted*, and being wrong there costs a build. This one only decides what a badge says, so
/// any `-`-suffixed tag counts, including one built by hand from the build script.
pub fn tag_is_for_stem(stem: &str, tag: &str) -> bool {
    tag == stem || tag.strip_prefix(stem).is_some_and(|rest| rest.starts_with('-'))
}

/// How long a container must have existed before a sweep may call it abandoned.
///
/// A start creates the container, hands it a PTY and only then registers the session; the
/// sharing probe creates one and removes it within seconds. Two minutes is far longer than
/// either, so "not in the map yet" can never be mistaken for abandonment -- and it is short
/// enough that a container left by a failure is gone before the operator looks again.
pub const CONTAINER_GRACE_MS: i64 = 120_000;

/// One container Deepsand created, as Docker reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedContainer {
    /// The container name, without Docker's leading slash.
    pub name: String,
    pub image: String,
    /// Docker's lowercase state: `running`, `paused`, `created`, `exited`, `dead`.
    pub state: String,
    /// Docker's own line: "Up 12 minutes", "Exited (0) 3 days ago".
    pub status: String,
    /// The project this container belongs to, from its label.
    pub project_id: Option<String>,
    /// Creation time in milliseconds since the epoch, when Docker's answer could be read.
    pub created_ms: Option<i64>,
    /// Whether the container carried `deepsand.managed=1`.
    pub labelled: bool,
    /// The pid of the Deepsand process that started it, from `deepsand.owner_pid`.
    ///
    /// `None` for a container from a build that predates the label. Unknown is not abandoned:
    /// [`abandonment_reason`] leaves such a container alone, and only the startup and shutdown
    /// purges -- where no other process is expected to be starting sandboxes -- act on it.
    pub owner_pid: Option<u32>,
}

impl ManagedContainer {
    /// Whether Docker says this container is not running.
    pub fn is_stopped(&self) -> bool {
        matches!(self.state.as_str(), "exited" | "dead" | "created")
    }
}

/// What the sweep knows about the process that started a container.
///
/// Liveness is answered by the app, not here: the core must stay testable without starting a
/// process, and the caller is the one that can read the host's process list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerState {
    /// Started by this process. Its own leftovers are the sweep's business.
    ThisProcess,
    /// Another Deepsand process that is still running. `deepsandctl run` is the usual case.
    AliveElsewhere,
    /// The process that started it is gone, so nobody can be using it.
    Gone,
    /// No owner recorded: a container from a build before the label existed.
    Unknown,
}

/// Why this container is abandoned, or `None` when it is not.
///
/// The codes are values rather than sentences because the window translates them; the host
/// does not know which language the operator reads.
///
/// Four things protect a container from a sweep. A live session owns it by name. A start is
/// in flight for its project, which covers the moment between `docker run` and registration.
/// It is younger than the grace period, which covers probes and a registration that has not
/// landed yet. And its owner is either still running or unknown, because a container started
/// by `deepsandctl` or by another Deepsand instance is in use even though *this* process has
/// no session for it. Only a container this process started, or one whose owner is provably
/// gone, is residue.
pub fn abandonment_reason(
    container: &ManagedContainer,
    owner: OwnerState,
    live: &[String],
    starting: &[String],
    known_projects: &[String],
    now_ms: i64,
    grace_ms: i64,
) -> Option<&'static str> {
    if live.iter().any(|name| name == &container.name) {
        return None;
    }
    if let Some(project) = &container.project_id {
        if starting.iter().any(|id| id == project) {
            return None;
        }
    }
    if matches!(owner, OwnerState::AliveElsewhere | OwnerState::Unknown) {
        return None;
    }
    let Some(created) = container.created_ms else {
        // An age we could not read is not evidence of abandonment. The startup and shutdown
        // sweeps still remove it, because there "nothing is running" is known rather than
        // inferred.
        return None;
    };
    if now_ms.saturating_sub(created) < grace_ms {
        return None;
    }
    Some(match container.project_id.as_deref() {
        Some(project) if !known_projects.iter().any(|id| id == project) => "project-missing",
        Some(_) => "no-session",
        None => "previous-run",
    })
}

/// The subset of `docker ps --format '{{json .}}'` the inventory reads.
#[derive(Debug, serde::Deserialize)]
struct PsRow {
    #[serde(rename = "Names", default)]
    names: String,
    #[serde(rename = "Image", default)]
    image: String,
    #[serde(rename = "State", default)]
    state: String,
    #[serde(rename = "Status", default)]
    status: String,
    #[serde(rename = "Labels", default)]
    labels: String,
    #[serde(rename = "CreatedAt", default)]
    created_at: String,
}

/// One line of `docker ps` as a container of ours, or `None` for anything else.
///
/// Ownership is the label when it is there, and the name prefix plus the runtime image when it
/// is not: a build before the probe carried the label left containers that only the second
/// test can find, and they held their names for ever.
fn parse_ps_container(line: &str, runtime_image: &str) -> Option<ManagedContainer> {
    let row: PsRow = serde_json::from_str(line).ok()?;
    let name = row
        .names
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .trim_start_matches('/')
        .to_string();
    if name.is_empty() {
        return None;
    }
    let labelled = label_value(&row.labels, "deepsand.managed").as_deref() == Some("1");
    let project_id = label_value(&row.labels, "deepsand.project").filter(|value| !value.is_empty());
    // A label that is not a number is treated as missing rather than as owner 0: unknown is
    // kept by the sweep, while "owned by pid 0" would look authoritative and never be alive.
    let owner_pid = label_value(&row.labels, LABEL_OWNER).and_then(|value| value.parse().ok());
    let ours = labelled
        || (name.starts_with("deepsand-") && same_runtime_repository(&row.image, runtime_image));
    if !ours {
        return None;
    }
    Some(ManagedContainer {
        name,
        image: row.image,
        state: row.state,
        status: row.status,
        project_id,
        created_ms: parse_docker_timestamp(&row.created_at),
        labelled,
        owner_pid,
    })
}

/// One label from Docker's comma-joined `Labels` column.
fn label_value(labels: &str, key: &str) -> Option<String> {
    labels
        .split(',')
        .find_map(|pair| pair.trim().strip_prefix(key).and_then(|rest| rest.strip_prefix('=')))
        .map(str::to_string)
}

/// Whether an image is a tag of the configured runtime image's repository.
///
/// The stem is `repo:version`, and every build appends its inputs to the tag, so comparing the
/// repository half recognises every tag of ours without pinning a version.
fn same_runtime_repository(image: &str, runtime_image: &str) -> bool {
    let repo = runtime_image.split(':').next().unwrap_or(runtime_image).trim();
    !repo.is_empty() && (image == repo || image.starts_with(&format!("{repo}:")))
}

/// Docker's `CreatedAt` ("2026-10-26 09:37:23 -0600 MDT") as milliseconds since the epoch.
///
/// The trailing timezone name is ignored; the numeric offset before it is what makes the
/// answer unambiguous. A string this cannot read becomes `None`, which the sweep treats as
/// "young"/unknown rather than as an old container.
fn parse_docker_timestamp(raw: &str) -> Option<i64> {
    static FORMAT: &[time::format_description::FormatItem<'static>] = time::macros::format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second] [offset_hour sign:mandatory][offset_minute]"
    );
    let mut parts = raw.split_whitespace();
    let date = parts.next()?;
    let clock = parts.next()?;
    let offset = parts.next()?;
    let stamp = format!("{date} {clock} {offset}");
    let parsed = time::OffsetDateTime::parse(&stamp, FORMAT).ok()?;
    Some((parsed.unix_timestamp_nanos() / 1_000_000) as i64)
}

/// The argv for a plain shell inside a running sandbox.
///
/// This is a `docker exec`, not a second `docker run`: the operator is asking to use the
/// project's existing container, with its existing mounts, network and uid. It deliberately
/// runs as `1000:1000` and in `/workspace`; the agent and the operator's shell see the same
/// files and reach the same policy. Nothing here can become root, and no new mount is added.
pub fn free_shell_args(name: &str) -> Vec<String> {
    [
        "exec",
        "-i",
        "-t",
        "-u",
        "1000:1000",
        "-e",
        "HOME=/home/deepcode",
        "-e",
        "TERM=xterm-256color",
        "-w",
        "/workspace",
        name,
        "bash",
        "-l",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

/// The commands that end a Deepsand container, in the order they run.
///
/// The thaw comes first because a frozen container refuses everything else: `docker exec` is
/// refused outright ("unpause the container before exec"), and the polite way to stop one is a
/// signal its tasks cannot receive while they are frozen. Removal itself was measured against a
/// frozen container on Docker Desktop here -- `rm -f -v` took 0.29 s -- so this is not a race
/// being won, it is what keeps "nothing this app starts outlives it" true for a sandbox that was
/// frozen when the app went away.
pub fn container_teardown_args(name: &str) -> Vec<Vec<String>> {
    vec![
        vec!["unpause".to_string(), name.to_string()],
        vec!["rm".to_string(), "-f".to_string(), "-v".to_string(), name.to_string()],
    ]
}

/// Does a failed `docker rm` mean the container is already gone?
///
/// A named removal can race another sweep or the container's own `--rm`. That is success, not
/// a stuck daemon; a timeout or any other error is not.
fn container_already_gone(detail: &str) -> bool {
    let detail = detail.to_ascii_lowercase();
    detail.contains("no such container") || detail.contains("no such object")
}

/// What to do about the freeze: freeze, thaw, or nothing.
///
/// `None` is the answer that matters. The broker that notices a request polls every 400 ms and
/// a `docker` invocation costs 180-600 ms on this machine, so the reconciliation has to be
/// edge-triggered on the answer changing rather than level-triggered on the question being
/// asked -- otherwise a sandbox with a dialog open would spawn a Docker CLI four times a second
/// to freeze what is already frozen.
pub fn freeze_transition(has_pending: bool, currently_frozen: bool) -> Option<bool> {
    match (has_pending, currently_frozen) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// The build step a line reports, if it reports one.
///
/// BuildKit writes `#7 [4/23] RUN …`; the classic builder writes `Step 4/23 : RUN …`.
/// Both are the same information, and it is the only progress a Docker build reliably
/// exposes -- there is no percentage, and the log is not proportional to the work.
///
/// Returns `None` rather than a guess when a line reports nothing, so a caller can show
/// an indeterminate bar instead of a fabricated number.
/// How many lines of build output a failure carries. Enough for the failing step's own
/// message and its last line of context; not so many that the toast is a wall of text.
/// What the status reports when this app stopped Docker Desktop for idleness.
///
/// It is deliberately not an "unreachable" sentence: nothing is broken, the operator asked for
/// the feature, and the next Run (or the power-menu Start) wakes it.
pub const IDLE_SLEEP_DETAIL: &str =
    "Docker Desktop is stopped to save resources. It starts again when a project runs or from \
     the application menu.";

/// What to tell the operator when the daemon does not answer.
///
/// The daemon and the Docker Desktop application are not the same thing. The window can be up
/// with every one of its processes running -- `Docker Desktop.exe`, `com.docker.backend.exe`,
/// `com.docker.build.exe` -- while the daemon behind it answers nothing, which is a state this
/// machine spends real time in. Telling somebody to start what they can see running is how a
/// correct message gets ignored, so the two cases say different things.
pub fn unreachable_detail(desktop_running: bool) -> &'static str {
    if desktop_running {
        "Docker Desktop is running, but its daemon is not answering. It can take a minute to come \
         up after starting; if it stays like this, restart Docker Desktop."
    } else {
        "Docker Desktop is not running. Start it and try again."
    }
}

/// The status for a Docker CLI that answered but whose engine did not.
///
/// This is its own function so the decision can be tested without a daemon, and so the probe
/// and its tests cannot drift apart. Two things are deliberately separate:
///
///   * `stopped` is the neutral offline state: a Run tries to start the engine, and a start that
///     fails is what makes it a remembered wedge. It does **not** depend on whether the Docker
///     Desktop UI happens to be open.
///   * `detail` is the sentence the operator reads when the state is not neutral, and it must
///     name the part that is not answering. A running Docker Desktop with a silent daemon is
///     told to restart; a Desktop that is not running is told to start. The two used to share a
///     generic "stopped" sentence, which is how a running-but-wedged Desktop came to be reported
///     as stopped and then "started" for three minutes.
fn offline_status(
    client_version: String,
    desktop_running: bool,
    memory_failure: bool,
    client_missing: bool,
) -> DockerStatus {
    let mut status = DockerStatus::default();
    status.client_version = client_version;
    status.desktop = desktop_running || memory_failure;
    status.stopped = !memory_failure && !client_missing;
    status.detail = if memory_failure {
        OUT_OF_MEMORY_DETAIL.to_string()
    } else if client_missing {
        "the docker command could not be run; is Docker installed and on PATH?".to_string()
    } else {
        unreachable_detail(desktop_running).to_string()
    };
    status
}

/// What to tell the operator when the daemon does not answer and Docker Desktop's own log says
/// the engine never started because the VM could not get its RAM.
///
/// Fixed text, not a formatted one: it is translated in the window by prefix, and a sentence
/// with a number in it would need a different key per number. The numbers belong in
/// `deepsandctl doctor`, which is a terminal and is not translated.
pub const OUT_OF_MEMORY_DETAIL: &str =
    "Docker Desktop could not start its VM because this machine did not have enough free memory. \
     Close memory-heavy applications, then start Docker Desktop again.";

/// Whether the Docker Desktop application is running, asked only when the daemon did not answer.
///
/// Windows and macOS only, and deliberately forgiving: a check that cannot run says "not
/// running", which is the message that was there before this existed.
fn desktop_process_running() -> bool {
    #[cfg(windows)]
    {
        let mut command = std::process::Command::new("tasklist");
        command.args(["/FI", "IMAGENAME eq Docker Desktop.exe", "/NH"]);
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
        // `tasklist` exits 0 whether or not the task exists, and says so in the output, so this
        // looks for the image name rather than for success.
        return command
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).contains("Docker Desktop.exe"))
            .unwrap_or(false);
    }
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("pgrep")
            .args(["-x", "Docker Desktop"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
    }
    #[allow(unreachable_code)]
    false
}

/// The client and server versions out of `docker version --format '{{json .}}'`.
///
/// A daemon that is not running still prints a `Client` block, and may omit `Server` or
/// report it as null, so the server half is optional rather than an error: the caller turns
/// its absence into "the daemon is not reachable".
/// One line of build output, or `None` if it is not text at all.
///
/// A read from a dying Docker daemon's pipe can come back **zero-filled**: the reader gets
/// its whole buffer length in NULs and no newline, so `lines()` hands back one "line" of
/// 32 KiB of nothing. That was written to the build log as content, and the log from the
/// failure this comes from is 302 bytes of real output followed by 32,289 NULs -- a file
/// 32,767 bytes long that had five lines to say. Anything after the first NUL is not text,
/// so it is dropped, and a line that is only that is dropped entirely.
///
/// Long lines are truncated rather than trusted: no build step writes a 4 KiB line, and a
/// log whose whole purpose is to be read should not be filled by something that is not.
pub fn sanitize_output_line(line: &str) -> Option<String> {
    const MAX: usize = 4096;
    let text = match line.find('\0') {
        Some(index) => &line[..index],
        None => line,
    };
    // Other control characters are not output either, but tab is (make and cargo indent with
    // it). This keeps the line readable instead of turning it into a row of escapes.
    let cleaned: String = text
        .chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect();
    let trimmed = cleaned.trim_end();
    if trimmed.trim().is_empty() {
        return None;
    }
    if trimmed.len() > MAX {
        let mut cut = String::with_capacity(MAX + 16);
        cut.push_str(&trimmed[..MAX]);
        cut.push_str(" …[truncated]");
        return Some(cut);
    }
    Some(trimmed.to_string())
}

/// Whether a build failure is the daemon going away rather than the build being wrong.
///
/// Docker Desktop restarting mid-build, or its VM dying, surfaces as an RPC error from the
/// client: the build never got as far as reporting anything about the image. That is worth
/// distinguishing because the two need opposite responses -- one is retried, the other is
/// read -- and because the cache survives it, so the retry is usually cheap.
pub fn is_daemon_interruption(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    const SIGNS: [&str; 9] = [
        "failed to receive status",
        "rpc error",
        "error reading from server",
        "cannot connect to the docker daemon",
        "error during connect",
        "is the docker daemon running",
        "unexpected eof",
        "connection reset by peer",
        "connection refused",
    ];
    SIGNS.iter().any(|sign| lower.contains(sign))
}

pub fn parse_versions(json: &str) -> (String, Option<String>) {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return (String::new(), None);
    };
    let text = |at: Option<&serde_json::Value>| {
        at.and_then(|value| value.as_str())
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    let client = text(value.get("Client").and_then(|client| client.get("Version")));
    let server = value
        .get("Server")
        .and_then(|server| server.get("Version"))
        .and_then(|version| version.as_str())
        .map(|version| version.trim().to_string())
        .filter(|version| !version.is_empty());
    (client, server)
}

/// The operating system and daemon name out of `docker info --format '{{json .}}'`.
pub fn parse_info(json: &str) -> (String, String) {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return (String::new(), String::new());
    };
    let text = |key: &str| {
        value
            .get(key)
            .and_then(|field| field.as_str())
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    (text("OperatingSystem"), text("Name"))
}

/// The engine's total RAM, in MiB, out of `docker info --format '{{json .}}'`.
///
/// `MemTotal` is bytes. On Docker Desktop this is the VM's memory, which is the real ceiling for
/// a container's `--memory`: a cgroup above it can never be reached before the VM itself runs
/// out. A missing or zero value is reported as unknown rather than as "no memory", because an
/// engine that did not say is not an engine that has none.
pub fn parse_engine_memory_mb(json: &str) -> Option<u64> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let bytes = value.get("MemTotal")?.as_u64()?;
    let mb = bytes / (1024 * 1024);
    (mb > 0).then_some(mb)
}

/// The engine's logical CPU count, out of `docker info --format '{{json .}}'`.
///
/// `NCPU` is the number of processors Docker sees inside its VM. It is shown beside the VM's
/// memory so a project capped at two CPUs can be compared with what is actually available.
/// Missing or zero is unknown, not zero CPUs.
pub fn parse_engine_cpus(json: &str) -> Option<u32> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let ncpu = value.get("NCPU")?.as_u64()?;
    u32::try_from(ncpu).ok().filter(|count| *count > 0)
}

/// How long a build may produce no output at all before it is stopped.
///
/// Generous on purpose: this is not a timeout on the work, it is a limit on silence, and every
/// step that can take minutes -- apt, npm, cargo -- prints as it goes. A build that has said
/// nothing for ten minutes is not one anybody is waiting for. On this machine it was an `npm
/// install -g` behind a connection that had stopped answering, and the operator's only way out
/// was to close the app and kill the `docker build` it had left behind.
pub const BUILD_SILENCE_LIMIT: std::time::Duration = std::time::Duration::from_secs(600);

/// The builds running in this process, so one can be stopped from outside.
///
/// Keyed by image tag, because that is what everything else names a build by: the Activity tab's
/// progress, the Run that is waiting on it, and the button that wants it to stop. The flag is
/// how a cancelled build knows to say it was cancelled rather than looking like one that broke
/// on its own.
type LiveBuild = (
    String,
    u32,
    std::sync::Arc<std::sync::atomic::AtomicBool>,
);

static LIVE_BUILDS: std::sync::Mutex<Vec<LiveBuild>> = std::sync::Mutex::new(Vec::new());

fn register_build(tag: &str, pid: u32, cancelled: &std::sync::Arc<std::sync::atomic::AtomicBool>) {
    let mut builds = LIVE_BUILDS.lock().unwrap_or_else(|p| p.into_inner());
    builds.retain(|(name, _, _)| name != tag);
    builds.push((tag.to_string(), pid, std::sync::Arc::clone(cancelled)));
}

fn unregister_build(tag: &str) {
    let mut builds = LIVE_BUILDS.lock().unwrap_or_else(|p| p.into_inner());
    builds.retain(|(name, _, _)| name != tag);
}

/// Stop the build of `tag`, if one is running. Returns whether there was one.
///
/// The kill is the `docker` client and its children: BuildKit does its own work in the daemon,
/// but it stops when the client that asked for it goes away, and the client is what the app
/// started and can reach.
pub fn cancel_build(tag: &str) -> bool {
    let found = {
        let builds = LIVE_BUILDS.lock().unwrap_or_else(|p| p.into_inner());
        builds
            .iter()
            .find(|(name, _, _)| name == tag)
            .map(|(_, pid, cancelled)| {
                cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                *pid
            })
    };
    match found {
        Some(pid) => {
            tracing::warn!(pid, tag, "a build was cancelled");
            kill_process_tree(pid);
            true
        }
        None => false,
    }
}

/// One build at a time, across every image.
///
/// `Docker::build` is where Deepsand spends memory: apt, npm and cargo all run inside Docker
/// Desktop's VM, and two builds of *different* images used to run side by side. The per-image
/// claim in the app is a different rule -- it stops two writers of one log, not two images'
/// worth of compiler -- and the VM is sized for one build (Docker Desktop's default here is
/// 3072 MB). A build that takes the engine down with it looks like Docker Desktop crashing,
/// which is exactly what an operator cannot diagnose from the window.
///
/// The gate is held for the whole build, including its tool-cache copy. A second build waits
/// and says so in its log rather than failing: it is usually a Run, and its image is being
/// built by the build the operator started a moment earlier.
#[derive(Default)]
pub struct BuildGate {
    inner: std::sync::Mutex<()>,
}

impl BuildGate {
    /// Take the gate, reporting whether somebody else had it. The caller holds the returned
    /// guard until the build is over; dropping it lets the next build in.
    pub fn acquire(&self) -> (std::sync::MutexGuard<'_, ()>, bool) {
        match self.inner.try_lock() {
            Ok(guard) => (guard, false),
            Err(std::sync::TryLockError::WouldBlock) => (
                self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()),
                true,
            ),
            Err(std::sync::TryLockError::Poisoned(poisoned)) => (poisoned.into_inner(), false),
        }
    }

    /// The non-blocking half of [`Self::acquire`], so the rule can be stated in a test without
    /// a thread to wait for.
    pub fn try_acquire(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        self.inner.try_lock().ok()
    }
}

/// The process-wide gate every build path holds.
pub static BUILD_GATE: BuildGate = BuildGate {
    inner: std::sync::Mutex::new(()),
};

#[cfg(test)]
mod build_gate_tests {
    use super::*;

    #[test]
    fn a_second_build_cannot_start_while_one_is_running() {
        let gate = BuildGate::default();
        let first = gate
            .try_acquire()
            .expect("the first build takes the gate");
        assert!(
            gate.try_acquire().is_none(),
            "a second build must not run beside the first: two images' worth of apt, npm and \
             cargo is what takes a small Docker Desktop VM down"
        );
        drop(first);
        assert!(
            gate.try_acquire().is_some(),
            "the gate is free again when the build ends"
        );
    }

    #[test]
    fn the_process_wide_gate_is_one_gate() {
        let held = BUILD_GATE
            .try_acquire()
            .expect("the process gate starts free");
        assert!(
            BUILD_GATE.try_acquire().is_none(),
            "while the app's build gate is held, nothing else gets in"
        );
        drop(held);
    }
}

/// Whether anything is being built right now.
pub fn builds_in_flight() -> Vec<String> {
    LIVE_BUILDS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .iter()
        .map(|(tag, _, _)| tag.clone())
        .collect()
}

/// Whether a build that has been silent this long should be stopped.
///
/// Split out from the watchdog that applies it so the rule can be read, and tested, without
/// running a build at all.
/// The first words of the message a build returns when it was stopped on purpose: by the
/// operator's Stop button, or by the silence watchdog.
///
/// Both are recognised so that neither is mistaken for a daemon that went away. A cancelled
/// build's output usually ends with BuildKit's `failed to receive status`, which is one of the
/// signs `is_daemon_interruption` looks for -- so cancelling a build used to be read as the
/// daemon going away, and the build was *retried* after a wait of up to three minutes. That is
/// what an operator saw as the Run button stuck on "Starting…" after asking for it to stop.
pub const STOPPED_BY_OPERATOR: &str = "the build was stopped.";
pub const STOPPED_FOR_SILENCE: &str = "the build produced no output for";

/// Whether this failure was a stop somebody asked for, rather than something going wrong.
///
/// Deliberately separate from `is_daemon_interruption`: the two look alike in the output and
/// mean opposite things about what to do next.
pub fn is_our_own_stop(message: &str) -> bool {
    message.contains(STOPPED_BY_OPERATOR) || message.contains(STOPPED_FOR_SILENCE)
}

pub fn build_has_gone_quiet(quiet_for: std::time::Duration) -> bool {
    quiet_for >= BUILD_SILENCE_LIMIT
}

/// Stop a process, and anything it started.
///
/// `Child::kill` cannot reach a `docker` client's own children, and a build that has stopped
/// answering usually has one: the helper behind it is what is actually stuck.
pub fn kill_process_tree(pid: u32) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = std::process::Command::new("taskkill");
        command.args(["/PID", &pid.to_string(), "/T", "/F"]);
        command.creation_flags(CREATE_NO_WINDOW);
        return command.status().map(|status| status.success()).unwrap_or(false);
    }
    #[cfg(not(windows))]
    {
        // `kill` is in POSIX, so this needs no dependency; the group first, so a client's own
        // children go with it.
        return std::process::Command::new("kill")
            .args(["-9", &format!("-{pid}")])
            .status()
            .or_else(|_| {
                std::process::Command::new("kill")
                    .args(["-9", &pid.to_string()])
                    .status()
            })
            .map(|status| status.success())
            .unwrap_or(false);
    }
}

/// Stop any `docker` client this process started that is still running.
///
/// Windows does not end a child when its parent exits, so a build that has stopped answering
/// outlives the app that started it -- one was found still running an hour and a half later,
/// holding the image tag it was building, which is what the *next* build then waits for. The
/// app's shutdown is polite first and bounded second; this is what happens to whatever is left
/// when the budget runs out.
///
/// Children are found by asking the operating system for this process's own children rather than
/// by keeping a list of every spawn: a list is one more thing to forget to update, and the hung
/// `docker run` probes that were also left behind came from a call site that would have been
/// easy to miss.
pub fn terminate_our_clients() -> Vec<u32> {
    let me = std::process::id();
    let mut killed = Vec::new();
    for (pid, name) in own_children(me) {
        // Only what this app starts. Anything else a user has running is theirs.
        if !name.to_lowercase().contains("docker") {
            continue;
        }
        if kill_process_tree(pid) {
            killed.push(pid);
        }
    }
    killed
}

/// This process's children, as `(pid, executable name)`.
fn own_children(me: u32) -> Vec<(u32, String)> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // `tasklist` cannot filter by parent, so this asks in PowerShell. It runs once, on the
        // way out, which is the only place a few hundred milliseconds do not matter.
        let script = format!(
            "Get-CimInstance Win32_Process -Filter \"ParentProcessId={me}\" | ForEach-Object {{ \
             \"$($_.ProcessId) $($_.Name)\" }}"
        );
        let mut command = std::process::Command::new("powershell");
        command.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        command.creation_flags(CREATE_NO_WINDOW);
        let Ok(output) = command.output() else {
            return Vec::new();
        };
        return String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let pid = parts.next()?.parse().ok()?;
                let name = parts.next()?.to_string();
                Some((pid, name))
            })
            .collect();
    }
    #[cfg(not(windows))]
    {
        let Ok(output) = std::process::Command::new("pgrep")
            .args(["-P", &me.to_string()])
            .output()
        else {
            return Vec::new();
        };
        return String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.trim().parse::<u32>().ok())
            .map(|pid| (pid, "docker".to_string()))
            .collect();
    }
}

pub const BUILD_TAIL_LINES: usize = 8;

/// The message a failed build reports, including the end of its own output.
///
/// Split out from `build` so it can be tested without Docker, and so the shape of a
/// failure is a decision in one place rather than string-formatting at a call site.
pub fn describe_build_failure(tail: &[String]) -> String {
    // Empty lines are dropped: buildkit separates steps with them, and the line that
    // explains a failure is never blank.
    let useful: Vec<&str> = tail
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if useful.is_empty() {
        return "the build failed and reported no output. Run `docker build` against the runtime directory by hand."
            .to_string();
    }
    let start = useful.len().saturating_sub(BUILD_TAIL_LINES);
    format!(
        "the build failed. Last {} line(s) of its output:\n{}",
        useful.len() - start,
        useful[start..].join("\n")
    )
}

pub fn parse_build_step(line: &str) -> Option<(u32, u32)> {
    // BuildKit: the first `[n/m]` on the line.
    if let Some(open) = line.find('[') {
        if let Some(close) = line[open..].find(']') {
            if let Some(step) = parse_pair(&line[open + 1..open + close]) {
                return Some(step);
            }
        }
    }
    // Classic builder: `Step n/m`.
    if let Some(at) = line.find("Step ") {
        let rest = &line[at + 5..];
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '/').unwrap_or(rest.len());
        if let Some(step) = parse_pair(&rest[..end]) {
            return Some(step);
        }
    }
    None
}

/// `n/m` with n <= m and m > 0.
fn parse_pair(value: &str) -> Option<(u32, u32)> {
    let (left, right) = value.trim().split_once('/')?;
    let step: u32 = left.trim().parse().ok()?;
    let total: u32 = right.trim().parse().ok()?;
    // A total of zero would divide by zero downstream; a step past the total is not
    // progress and would push a bar past 100%.
    if total == 0 || step > total {
        return None;
    }
    Some((step, total))
}

/// Minimal `which`: avoids a dependency for something this small.
///
/// `pub(crate)` so `git.rs` locates the host's git the same way this locates docker, rather
/// than growing a second `PATH` walk that could disagree with it.
pub(crate) fn which(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string())
            .split(';')
            .map(|s| s.to_lowercase())
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let candidate = if ext.is_empty() {
                dir.join(program)
            } else {
                dir.join(format!("{program}{ext}"))
            };
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

    /* --- build progress ---------------------------------------------------- */

    /// The exact lines this was written against, captured from a real build, including
    /// the "internal" lines that must not be mistaken for progress.
    #[test]
    fn the_shapes_a_real_build_actually_prints_are_handled() {
        assert_eq!(parse_build_step("#5 [2/2] RUN echo probe-alpha"), Some((2, 2)));
        assert_eq!(parse_build_step("#1 [internal] load build definition from Dockerfile"), None);
        assert_eq!(parse_build_step("#1 DONE 0.2s"), None);
        assert_eq!(parse_build_step("#5 0.299 probe-alpha"), None);
    }

    #[test]
    fn buildkit_step_lines_are_read() {
        assert_eq!(
            parse_build_step("#7 [4/23] RUN set -eux; apt-get install jq"),
            Some((4, 23))
        );
        assert_eq!(parse_build_step("#12 [12/23] COPY skills/ /home/"), Some((12, 23)));
    }

    #[test]
    fn classic_builder_step_lines_are_read() {
        assert_eq!(parse_build_step("Step 4/23 : RUN apt-get install jq"), Some((4, 23)));
        assert_eq!(parse_build_step(" ---> Running in abc"), None);
    }

    /// A line with no step must not produce a number, or the bar would jump about for
    /// reasons the operator cannot see.
    #[test]
    fn a_line_without_a_step_reports_nothing() {
        for line in ["", " ---> abc123", "Successfully built abc", "#5 exporting layers"] {
            assert_eq!(parse_build_step(line), None, "{line:?}");
        }
    }

    #[test]
    fn impossible_steps_are_rejected_rather_than_shown() {
        assert_eq!(parse_build_step("#1 [0/0] FROM node"), None);
        assert_eq!(parse_build_step("#1 [9/4] FROM node"), None);
        assert_eq!(parse_build_step("#1 [a/b] FROM node"), None);
    }

/// The probe reads JSON that Docker produces, and the two pieces it needs from it. Worth
/// testing on its own: the shapes below are trimmed copies of real output, including the
/// daemon-less case, which is the one that has to be distinguished from a parse failure.
/// The words for a daemon that is not answering, which have to separate two situations an
/// operator can see differently on their own screen.
#[cfg(test)]
mod unreachable_tests {
    use super::*;

    #[test]
    fn a_running_desktop_is_not_told_to_start_itself() {
        let running = unreachable_detail(true);
        assert!(running.contains("Docker Desktop is running"));
        assert!(running.contains("daemon"), "name the part that is not answering");
        assert!(
            !running.contains("Start it"),
            "it cannot be told to start what is already running: {running}"
        );
    }

    #[test]
    fn a_desktop_that_is_not_running_is_told_to_start() {
        let stopped = unreachable_detail(false);
        assert!(stopped.contains("Docker Desktop is not running"));
        assert!(stopped.contains("Start it"));
    }

    #[test]
    fn the_two_messages_are_different() {
        assert_ne!(unreachable_detail(true), unreachable_detail(false));
    }

    /// The regression this suite is here for: the probe answered "stopped" with a generic
    /// sentence even while every Docker Desktop process was running and only the daemon was
    /// silent. The status must keep the neutral `stopped` flag (a Run starts it), but the
    /// sentence has to name the daemon and the action.
    #[test]
    fn a_running_desktop_whose_daemon_is_silent_is_not_reported_as_stopped() {
        let status = offline_status("29.8.2".to_string(), true, false, false);
        assert!(status.stopped, "the no-answer state stays the neutral offline state");
        assert!(status.desktop, "the restart control needs the Desktop flag");
        assert_eq!(status.client_version, "29.8.2");
        assert_eq!(
            status.detail,
            unreachable_detail(true),
            "the probe has to use the running-Desktop sentence, not a generic one"
        );
        assert!(status.detail.contains("daemon is not answering"), "{}", status.detail);
    }

    /// A Desktop that is not running is the other sentence, and it is the one that tells the
    /// operator to start it. The neutral flag is the same; only what to do differs.
    #[test]
    fn a_desktop_that_is_not_running_keeps_the_start_sentence() {
        let status = offline_status("29.8.2".to_string(), false, false, false);
        assert!(status.stopped);
        assert!(!status.desktop);
        assert_eq!(status.detail, unreachable_detail(false));
        assert!(status.detail.contains("Start it"), "{}", status.detail);
    }

    /// An absence of the docker command is an error, not the neutral stopped state: there is
    /// nothing to start and nothing to ask.
    #[test]
    fn a_missing_client_is_not_the_neutral_stopped_state() {
        let status = offline_status(String::new(), false, false, true);
        assert!(!status.stopped);
        assert!(status.detail.contains("docker command could not be run"), "{}", status.detail);
        assert_ne!(status.detail, unreachable_detail(false));
    }

    /// A known out-of-memory start failure outranks both sentences, and names the action that
    /// works instead of asking for a restart that will fail the same way.
    #[test]
    fn a_known_memory_failure_says_so_instead_of_asking_for_a_start() {
        let status = offline_status("29.8.2".to_string(), false, true, false);
        assert!(!status.stopped);
        assert!(status.desktop);
        assert_eq!(status.detail, OUT_OF_MEMORY_DETAIL);
    }
}

/// The choice of image for a runtime probe. A missing tag is not a missing engine, and "could
/// not list" is not "there are none"; both distinctions are what made a healthy first Run look
/// like a broken daemon.
#[cfg(test)]
mod probe_target_tests {
    use super::*;

    #[test]
    fn a_present_named_image_is_used_without_listing_anything() {
        let target = Docker::probe_target(true, "deepsand/runtime:app", Ok(Vec::new())).unwrap();
        assert_eq!(target.as_deref(), Some("deepsand/runtime:app"));
    }

    #[test]
    fn a_missing_named_image_falls_back_to_a_local_runtime_image() {
        let target = Docker::probe_target(
            false,
            "deepsand/runtime:app",
            Ok(vec!["deepsand/runtime:base".to_string()]),
        )
        .unwrap();
        assert_eq!(target.as_deref(), Some("deepsand/runtime:base"));
    }

    #[test]
    fn no_image_at_all_is_engine_only_and_not_a_failure() {
        let target = Docker::probe_target(false, "deepsand/runtime:app", Ok(Vec::new())).unwrap();
        assert_eq!(target, None, "the caller asks the engine directly instead");
    }

    #[test]
    fn a_listing_that_failed_is_reported_rather_than_read_as_no_images() {
        let failed = Docker::probe_target(
            false,
            "deepsand/runtime:app",
            Err("the Docker engine did not answer while listing local images".to_string()),
        );
        let err = failed.expect_err("a failed listing is not an empty one");
        assert!(err.contains("did not answer"), "{err}");
    }
}

/// The output filter, tested on the case it exists for: the 32 KiB of NULs a dying daemon
/// leaves in the pipe, which was written into the build log as if it were a line.
#[cfg(test)]
mod build_output_tests {
    use super::*;

    #[test]
    fn a_normal_line_is_kept() {
        assert_eq!(
            sanitize_output_line("#5 [2/3] RUN apt-get update"),
            Some("#5 [2/3] RUN apt-get update".to_string())
        );
        assert_eq!(
            sanitize_output_line("\tcompiling htmlq v0.1.0"),
            Some("\tcompiling htmlq v0.1.0".to_string()),
            "cargo and make indent with tabs"
        );
    }

    #[test]
    fn a_zero_filled_chunk_from_a_dying_daemon_is_not_content() {
        let junk = "\0".repeat(32_000);
        assert_eq!(sanitize_output_line(&junk), None);
        assert_eq!(sanitize_output_line(""), None);
        assert_eq!(sanitize_output_line("   \r"), None);
    }

    #[test]
    fn text_before_the_nulls_is_kept_and_nothing_after_it_is() {
        let line = format!("ERROR: failed to build{}", "\0".repeat(32_000));
        assert_eq!(
            sanitize_output_line(&line),
            Some("ERROR: failed to build".to_string())
        );
    }

    #[test]
    fn an_absurdly_long_line_is_cut_rather_than_written_whole() {
        let line = "x".repeat(20_000);
        let kept = sanitize_output_line(&line).expect("text is text");
        assert!(kept.len() < 4200, "{}", kept.len());
        assert!(kept.ends_with("[truncated]"));
    }

    /// The failure this comes from, verbatim.
    #[test]
    fn the_daemon_going_away_is_recognised_as_an_interruption() {
        assert!(is_daemon_interruption(
            "failed to build: failed to receive status: rpc error: code = Unavailable desc = error reading from server: EOF"
        ));
        assert!(is_daemon_interruption(
            "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?"
        ));
    }

    /// And a build that is genuinely wrong is not, because the two get opposite responses.
    #[test]
    fn a_real_build_failure_is_not_an_interruption() {
        assert!(!is_daemon_interruption(
            "the command '/bin/sh -c apt-get install -y curl,git' returned a non-zero code: 100"
        ));
        assert!(!is_daemon_interruption("E: Unable to locate package curl,git"));
    }
}

#[cfg(test)]
mod probe_parsing_tests {
    use super::*;

    const WITH_SERVER: &str = r#"{"Client":{"Version":"29.8.2","Os":"windows"},
        "Server":{"Version":"29.8.2","Os":"linux"}}"#;

    /// With no daemon the client block is still printed and the server one is null.
    const WITHOUT_SERVER: &str = r#"{"Client":{"Version":"29.8.2"},"Server":null}"#;

    #[test]
    fn the_versions_come_out_of_one_call() {
        assert_eq!(
            parse_versions(WITH_SERVER),
            ("29.8.2".to_string(), Some("29.8.2".to_string()))
        );
    }

    #[test]
    fn a_daemon_that_is_not_running_is_a_missing_server_not_an_error() {
        let (client, server) = parse_versions(WITHOUT_SERVER);
        assert_eq!(client, "29.8.2", "the client version is still known");
        assert_eq!(server, None, "and the server one is what tells the caller to refuse");
    }

    /// Anything that is not the expected JSON is "unknown", never a panic and never a
    /// half-filled version string.
    #[test]
    fn nonsense_is_reported_as_unknown() {
        assert_eq!(parse_versions(""), (String::new(), None));
        assert_eq!(parse_versions("error during connect"), (String::new(), None));
        assert_eq!(parse_versions("{}"), (String::new(), None));
        assert_eq!(parse_info("not json"), (String::new(), String::new()));
    }

    #[test]
    fn the_operating_system_and_name_come_out_of_one_call() {
        let info = r#"{"OperatingSystem":"Docker Desktop","Name":"docker-desktop","NCPU":8}"#;
        assert_eq!(parse_info(info), ("Docker Desktop".to_string(), "docker-desktop".to_string()));
    }

    /// The number Docker Desktop reported on this machine, in bytes. The app compares project
    /// limits against this, so it has to be MiB and not bytes.
    #[test]
    fn the_engine_memory_is_read_from_docker_info_in_mib() {
        let info = r#"{"OperatingSystem":"Docker Desktop","MemTotal":3079225344,"NCPU":6}"#;
        assert_eq!(parse_engine_memory_mb(info), Some(2936));
    }

    /// An engine that did not report a size is unknown. It is not a zero-memory engine, and the
    /// caller must not shrink a project's limits because the answer was absent.
    #[test]
    fn an_engine_that_does_not_report_its_memory_is_unknown() {
        assert_eq!(parse_engine_memory_mb("{}"), None);
        assert_eq!(parse_engine_memory_mb(r#"{"MemTotal":0}"#), None);
        assert_eq!(parse_engine_memory_mb("not json"), None);
    }

    /// The VM's CPU count is shown beside its RAM so a project limited to two CPUs can be
    /// compared with what the engine actually offers. Missing or zero is unknown, not zero.
    #[test]
    fn the_engine_cpu_count_is_read_from_docker_info() {
        let info = r#"{"OperatingSystem":"Docker Desktop","MemTotal":3079225344,"NCPU":6}"#;
        assert_eq!(parse_engine_cpus(info), Some(6));
        assert_eq!(parse_engine_cpus("{}"), None);
        assert_eq!(parse_engine_cpus(r#"{"NCPU":0}"#), None);
        assert_eq!(parse_engine_cpus("not json"), None);
    }
}

/// The build watchdog's rule. It is the one part of that machinery which is a decision rather
/// than a side effect, so it is the part that can be asserted: silence, not elapsed time, is the
/// signal, and the limit is generous because every slow step prints as it goes.
#[cfg(test)]
mod sandbox_freeze_tests {
    use super::*;

    /// A frozen container refuses everything, including the exec that would report it, so the
    /// thaw has to come before the removal rather than after it. This is the order that keeps a
    /// sandbox frozen when the app died from outliving it.
    #[test]
    fn a_container_is_thawed_before_it_is_removed() {
        let args = container_teardown_args("deepsand-demo");
        assert_eq!(args[0], vec!["unpause".to_string(), "deepsand-demo".to_string()]);
        assert_eq!(
            args[1],
            vec!["rm".to_string(), "-f".to_string(), "-v".to_string(), "deepsand-demo".to_string()]
        );
        assert_eq!(args.len(), 2, "a teardown is a thaw and a removal, nothing else");
    }

    /// The operator's shell is the sandbox's own shell, not root and not the host.
    #[test]
    fn the_free_shell_runs_as_the_sandbox_user_in_the_workspace() {
        let args = free_shell_args("deepsand-demo");
        assert_eq!(args[0], "exec");
        assert!(args
            .windows(2)
            .any(|pair| pair[0] == "-u" && pair[1] == "1000:1000"));
        assert!(args
            .windows(2)
            .any(|pair| pair[0] == "-w" && pair[1] == "/workspace"));
        assert_eq!(args[args.len() - 2], "bash");
        assert_eq!(args[args.len() - 1], "-l");
        assert!(!args.iter().any(|arg| arg == "0:0" || arg == "root"));
        assert!(
            args.iter().any(|arg| arg == "deepsand-demo"),
            "the shell names exactly the project's container"
        );
    }

    /// The pause and the thaw name one container and nothing else: no `--all`, no name that came
    /// from anywhere but the project's own container.
    #[test]
    fn a_pause_and_a_thaw_name_exactly_one_container() {
        let program = PathBuf::from("docker");
        let docker = Docker { program };
        assert_eq!(docker.fmt(&["pause", "deepsand-demo"]), vec!["pause", "deepsand-demo"]);
        assert_eq!(docker.fmt(&["unpause", "deepsand-demo"]), vec!["unpause", "deepsand-demo"]);
    }

    /// The rule the broker reconciles against, and the reason it can run every 400 ms without
    /// spawning a Docker CLI every 400 ms.
    #[test]
    fn a_sandbox_is_frozen_only_while_the_operator_has_something_to_decide() {
        assert_eq!(freeze_transition(false, false), None, "nothing pending, nothing to do");
        assert_eq!(freeze_transition(true, false), Some(true), "a dialog is open: freeze it");
        assert_eq!(
            freeze_transition(true, true),
            None,
            "already frozen: asking again would be a docker call per poll"
        );
        assert_eq!(freeze_transition(false, true), Some(false), "nothing left to decide: thaw");
    }
}

#[cfg(test)]
mod build_watchdog_tests {
    use super::*;
    use std::time::Duration;

    /// A stop we asked for is not a daemon that went away, and the difference decides whether a
    /// build is retried behind the operator's back. The messages are the real ones, and the
    /// daemon one is from a real failure on this machine.
    #[test]
    fn a_build_we_stopped_is_never_mistaken_for_a_daemon_that_went_away() {
        assert!(is_our_own_stop(
            "the build was stopped. Nothing is wrong with the image files"
        ));
        assert!(is_our_own_stop(
            "the build produced no output for 10 minutes, so it was stopped"
        ));
        assert!(
            !is_our_own_stop("failed to receive status: rpc error: code = Unavailable"),
            "a daemon that went away is not a stop we asked for"
        );
        assert!(
            !is_our_own_stop("E: Unable to locate package curl,git,jq"),
            "and neither is a build that failed on its own"
        );
    }

    #[test]
    fn a_build_is_only_stopped_after_it_has_been_quiet_for_the_limit() {
        assert!(!build_has_gone_quiet(Duration::from_secs(0)));
        assert!(!build_has_gone_quiet(Duration::from_secs(9 * 60)));
        assert!(build_has_gone_quiet(BUILD_SILENCE_LIMIT));
        assert!(build_has_gone_quiet(Duration::from_secs(11 * 60)));
        // Long enough that a slow `cargo install` or a cold apt mirror is not mistaken for a
        // hang, which is the failure mode of a watchdog set too tight.
        assert!(BUILD_SILENCE_LIMIT >= Duration::from_secs(5 * 60));
    }

    /// A cancel has to actually stop something. This spawns a real process, registers it the way
    /// a build registers itself, and checks that cancelling ends it and marks it -- the
    /// alternative is a button that reports success while the build carries on.
    #[test]
    fn cancelling_a_build_stops_the_process_it_was_told_about() {
        let tag = format!("deepsand/runtime:cancel-test-{}", crate::now_ms());
        #[cfg(windows)]
        let spawned = std::process::Command::new("cmd")
            .args(["/C", "ping -n 30 127.0.0.1 > NUL"])
            .spawn();
        #[cfg(not(windows))]
        let spawned = std::process::Command::new("sleep").arg("30").spawn();
        let mut child = spawned.expect("a process to cancel");

        let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        register_build(&tag, child.id(), &cancelled);
        assert!(builds_in_flight().contains(&tag), "a build is in flight");

        assert!(cancel_build(&tag), "the registered build is found");
        assert!(
            cancelled.load(std::sync::atomic::Ordering::SeqCst),
            "and is marked cancelled, so its failure can say so"
        );

        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        let mut exited = false;
        while std::time::Instant::now() < deadline {
            if matches!(child.try_wait(), Ok(Some(_))) {
                exited = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(exited, "the process was stopped");
        let _ = child.kill();

        unregister_build(&tag);
        assert!(!cancel_build(&tag), "nothing to cancel is not a failure");
        assert!(!builds_in_flight().contains(&tag));
    }
}

#[cfg(test)]
mod build_failure_tests {
    use super::*;

    fn lines(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    /// The message has to carry the end of the build's own output. The reason this exists
    /// is that a failure saying only "see the build log above" is undiagnosable once the
    /// window is closed.
    #[test]
    fn a_failed_build_reports_its_own_last_lines() {
        let message = describe_build_failure(&lines(&[
            "#16 3.082 E: Unable to locate package curl,git,jq",
            "#16 ERROR: process did not complete successfully",
        ]));
        assert!(message.contains("E: Unable to locate package"), "{message}");
        assert!(message.contains("did not complete successfully"), "{message}");
    }

    /// Only the tail, and never more than the cap: a toast is not a log viewer.
    #[test]
    fn a_chatty_build_is_truncated_to_the_last_lines() {
        let mut noisy: Vec<String> = (0..100).map(|i| format!("line {i}")).collect();
        noisy.push("the one that matters".to_string());
        let message = describe_build_failure(&noisy);

        assert!(message.contains("the one that matters"), "{message}");
        assert!(!message.contains("line 0\n"), "the start must be dropped: {message}");
        assert!(
            message.lines().count() <= BUILD_TAIL_LINES + 1,
            "at most {BUILD_TAIL_LINES} lines plus the sentence: {message}"
        );
    }

    /// Buildkit separates steps with blank lines; they are not the explanation.
    #[test]
    fn blank_separator_lines_are_not_what_gets_reported() {
        let message = describe_build_failure(&lines(&["#16 failing", "", "   ", ""]));
        assert_eq!(message.lines().count(), 2, "{message}");
    }

    /// A build that died before printing anything still has to say something useful.
    #[test]
    fn a_silent_failure_says_how_to_see_more() {
        let message = describe_build_failure(&[]);
        assert!(message.contains("docker build"), "{message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_finds_a_program_that_must_exist() {
        let cargo = which(if cfg!(windows) { "cmd" } else { "sh" });
        assert!(cargo.is_some(), "expected to locate a shell on PATH");
    }

    #[test]
    fn which_returns_none_for_nonsense() {
        assert!(which("deepsand-definitely-not-installed-xyz").is_none());
    }

    /// The window's "image missing" badge asks this. It must be true for the tag a project
    /// actually runs, or the badge lies for as long as the project works -- which is exactly
    /// what happened: the base tag was swept, and the badge never cleared again.
    #[test]
    fn a_derived_tag_counts_as_the_runtime_being_built() {
        let stem = "deepsand/runtime:0.1.0";
        assert!(tag_is_for_stem(stem, stem), "the base build counts");
        assert!(tag_is_for_stem(
            stem,
            "deepsand/runtime:0.1.0-tfa9534f3b6d6876a-r708c47d8b82ea923"
        ));
        for foreign in [
            "deepsand/runtime:0.1.01-tfa9534f3b6d6876a-r708c47d8b82ea923",
            "deepsand/runtime:0.2.0-tfa9534f3b6d6876a-r708c47d8b82ea923",
            "deepsand/other:0.1.0",
            "postgres:16",
            "<none>:<none>",
        ] {
            assert!(!tag_is_for_stem(stem, foreign), "{foreign} is not this runtime");
        }
    }

    #[test]
    fn probing_reports_unavailable_instead_of_panicking_when_the_binary_is_missing() {
        let docker = Docker::with_program(if cfg!(windows) { "deepsand-no-docker.exe" } else { "deepsand-no-docker" });
        let status = docker.probe("deepsand/runtime:none");
        assert!(!status.available);
        assert!(
            !status.stopped,
            "a missing docker command is not the neutral stopped state"
        );
        assert!(!status.detail.is_empty());
    }
}

/// Run a command, ending it if it outstays `limit`.
///
/// The watcher is a thread rather than a poll loop in the caller because `wait_with_output` is the
/// only way to collect both pipes without deadlocking on a full one: the kill comes from outside
/// and that call returns by itself. `killed` is what lets the caller tell "this process was stopped
/// by the limit" from "this process said something and failed", which are the same shape otherwise
/// and mean very different things.
/// What to do about an image the sandbox is about to need.
///
/// Kept pure so the decisions can be tested without docker: each of the three answers is a
/// different bug if it is wrong. "Ready" too early runs a tag that is not there, and docker
/// reports that as "pull access denied", which reads like a permissions problem. "Wait" too
/// eagerly hangs a launch that nothing is building. "Give up" too late is the hang.
#[derive(Debug, PartialEq, Eq)]
pub enum ImageWait {
    Ready,
    Wait,
    GiveUp(String),
}

/// `grace_checks_left` is how many more checks to allow for a build that has been asked for
/// but has not registered itself yet: the request and the registration are not one act, and
/// giving up in that gap would refuse a launch that was about to be fine.
pub fn image_wait_step(present: bool, building: bool, grace_checks_left: u32, image: &str) -> ImageWait {
    if present {
        return ImageWait::Ready;
    }
    if building {
        return ImageWait::Wait;
    }
    if grace_checks_left > 0 {
        return ImageWait::Wait;
    }
    ImageWait::GiveUp(format!(
        "{image} is not built and nothing is building it. Build it from the project's Activity tab, then start again."
    ))
}

#[cfg(test)]
mod image_wait_tests {
    use super::*;

    #[test]
    fn an_image_that_is_there_is_ready_whatever_else_is_happening() {
        assert_eq!(image_wait_step(true, true, 0, "img"), ImageWait::Ready);
        assert_eq!(image_wait_step(true, false, 0, "img"), ImageWait::Ready);
    }

    #[test]
    fn an_image_being_built_is_waited_for() {
        assert_eq!(image_wait_step(false, true, 0, "img"), ImageWait::Wait);
    }

    /// A build that was just asked for has not registered yet; refusing in that gap would
    /// break the launch it was meant to protect.
    #[test]
    fn a_build_that_has_not_registered_yet_is_given_a_moment() {
        assert_eq!(image_wait_step(false, false, 5, "img"), ImageWait::Wait);
    }

    #[test]
    fn an_image_nothing_is_building_is_reported_rather_than_waited_for() {
        match image_wait_step(false, false, 0, "img") {
            ImageWait::GiveUp(message) => assert!(message.contains("img")),
            other => panic!("expected a refusal, got {other:?}"),
        }
    }
}

#[cfg(test)]
mod probe_args_tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn a_probe_is_named_so_it_can_be_removed_afterwards() {
        let named = Docker::probe_args(&args(&["run", "--network=none", "img"]), "probe-1");
        assert_eq!(named, args(&["run", "--name", "probe-1", "--network=none", "img"]));
    }

    /// The whole point: a client killed on its leash leaves the container behind, and `--rm`
    /// cannot remove what the client never saw exit.
    #[test]
    fn the_removal_is_not_left_to_the_client() {
        let named = Docker::probe_args(&args(&["run", "--rm", "img"]), "probe-2");
        assert!(!named.contains(&"--rm".to_string()));
        assert!(named.contains(&"--name".to_string()));
    }

    /// Only a `run` takes a name; anything else is passed through untouched.
    #[test]
    fn another_command_is_left_alone() {
        let unchanged = Docker::probe_args(&args(&["rm", "-f", "probe-3"]), "probe-9");
        assert_eq!(unchanged, args(&["rm", "-f", "probe-3"]));
    }

    /// The sharing probe must not depend on the container runtime *starting* anything: a wedged
    /// runtime answers `create` and refuses `start`, so a probe that used `run` would call a
    /// perfectly readable directory unreadable and refuse the launch for the wrong reason. The
    /// bind mount still has to be declared, because that is what makes the host directory visible
    /// to the daemon's own `cp`.
    #[test]
    fn the_sharing_probe_never_starts_a_container() {
        let argv = Docker::sharing_probe_create_args(
            "deepsand/runtime:tag",
            Path::new("C:/Users/05L1/Projects/WebSLC-Site"),
            "deepsand-sharing-1",
            4242,
        );
        assert_eq!(argv.first().map(String::as_str), Some("create"));
        assert!(
            !argv.iter().any(|arg| arg == "run" || arg == "start"),
            "nothing may start a container: {argv:?}"
        );
        assert!(argv.contains(&"deepsand-sharing-1".to_string()), "named so it can be removed");
        assert!(
            argv.iter()
                .any(|arg| arg == "C:/Users/05L1/Projects/WebSLC-Site:/deepsand-probe:ro"),
            "the host directory has to be bind-mounted: {argv:?}"
        );
        // Labelled, so a probe container left behind by a stalled probe is something the startup
        // sweep can find. Without it three of them sat in the daemon after one bad probe, and
        // `prune_orphans` -- which asks for this label -- could not see them.
        assert!(
            argv.iter().any(|arg| arg == LABEL_MANAGED),
            "the probe container has to carry the managed label: {argv:?}"
        );
        // And its owner, so a probe left by a dead process is residue while one belonging to a
        // live `deepsandctl` is not this window's to delete.
        assert!(
            argv.contains(&format!("{LABEL_OWNER}=4242")),
            "the probe container has to record who started it: {argv:?}"
        );
    }

    /// The probe runs while the operator is watching a start that has not finished, so its bound
    /// belongs to a preflight: long enough for a healthy answer (measured here at 0.16 s), short
    /// enough that a stalled one is a sentence rather than a wait. The command timeout is the wrong
    /// leash for it, and cleanup must not pay it a second time either.
    #[test]
    fn the_sharing_probe_is_bounded_like_a_preflight() {
        assert!(
            SHARING_PROBE_LEASH <= std::time::Duration::from_secs(20),
            "a probe the operator waits on cannot spend minutes: {SHARING_PROBE_LEASH:?}"
        );
        assert!(
            SHARING_PROBE_LEASH < Docker::COMMAND_TIMEOUT,
            "and it must be shorter than the leash that let one `docker cp` hang for two minutes"
        );
        assert!(
            SHARING_PROBE_CLEANUP_LEASH < SHARING_PROBE_LEASH,
            "cleanup is not what is being measured"
        );
    }

    /// A sweep that cannot answer the daemon must not claim removal; only a container that
    /// another path already removed counts as gone.
    #[test]
    fn a_failed_removal_is_only_success_when_the_container_is_already_gone() {
        assert!(container_already_gone(
            "Error response from daemon: No such container: deepsand-probe"
        ));
        assert!(container_already_gone("Error: No such object: abc"));
        assert!(!container_already_gone(""));
        assert!(!container_already_gone(
            "docker rm timed out after 15s waiting for the daemon"
        ));
    }
}

#[cfg(test)]
mod engine_restart_tests {
    use super::*;

    /// The distro is named, never `wsl --shutdown`: the recovery must not take down every
    /// other distro the operator is using, and a distro the engine does not use is not ours
    /// to end.
    #[test]
    fn the_wsl_step_terminates_only_the_docker_distro() {
        let steps = engine_restart_plan(true);
        assert_eq!(
            steps,
            vec![
                EngineRestartStep::StopDockerDesktop,
                EngineRestartStep::TerminateWslDistro("docker-desktop"),
                EngineRestartStep::StartDockerDesktop,
            ]
        );
        assert!(
            !format!("{steps:?}").to_lowercase().contains("shutdown"),
            "`wsl --shutdown` would end every distro, not just the engine's"
        );
    }

    /// The distro is ended between a clean stop and a start: `docker desktop restart` alone
    /// reuses a running distro, and that is the distro that stays wedged.
    #[test]
    fn the_windows_plan_stops_before_it_terminates_and_starts_after() {
        let steps = engine_restart_plan(true);
        let stop = steps.iter().position(|step| *step == EngineRestartStep::StopDockerDesktop);
        let kill = steps
            .iter()
            .position(|step| matches!(step, EngineRestartStep::TerminateWslDistro(_)));
        let start = steps.iter().position(|step| *step == EngineRestartStep::StartDockerDesktop);
        assert!(
            stop < kill && kill < start,
            "stop, terminate, start -- in that order: {steps:?}"
        );
    }

    /// Nowhere else is there a WSL distro to end, so one restart is the whole plan.
    #[test]
    fn a_platform_without_wsl_just_restarts_docker_desktop() {
        assert_eq!(
            engine_restart_plan(false),
            vec![EngineRestartStep::RestartDockerDesktop]
        );
    }

    /// A Windows machine whose engine is not WSL-backed (Docker Desktop's Hyper-V/LinuxKit
    /// backend) has no distro to terminate, so it gets Docker's own one-command restart. A
    /// stop and a separate start can race: the start runs before the previous backend has
    /// finished stopping, produces "no reason was given", and leaves a restart that never
    /// completes.
    #[test]
    fn a_windows_machine_with_no_docker_distro_uses_one_restart() {
        assert_eq!(
            engine_recovery_plan(true, None),
            vec![EngineRestartStep::RestartDockerDesktop]
        );
    }

    /// The WSL-backed plan is unchanged: stop, end the distro, start. That distro is the part
    /// `docker desktop restart` would reuse.
    #[test]
    fn a_wsl_backed_windows_engine_keeps_the_stop_terminate_start_plan() {
        assert_eq!(
            engine_recovery_plan(true, Some("docker-desktop")),
            engine_restart_plan(true)
        );
    }

    /// macOS and Linux restart in one step, with no distro question at all.
    #[test]
    fn a_non_windows_platform_restarts_in_one_step_whatever_the_distro() {
        assert_eq!(
            engine_recovery_plan(false, None),
            vec![EngineRestartStep::RestartDockerDesktop]
        );
        assert_eq!(
            engine_recovery_plan(false, Some("docker-desktop")),
            vec![EngineRestartStep::RestartDockerDesktop]
        );
    }

    /// Starting a stopped Desktop must not become a restart. Stopping and ending the WSL
    /// distro are for an engine that is running and wedged; a start has nothing to stop, and
    /// interrupting a machine the operator only asked to start is the wrong action.
    #[test]
    fn starting_a_stopped_desktop_does_not_stop_or_terminate_anything() {
        let steps = engine_start_plan();
        assert_eq!(steps, vec![EngineRestartStep::StartDockerDesktop]);
        assert!(
            !steps.iter().any(|step| matches!(
                step,
                EngineRestartStep::StopDockerDesktop | EngineRestartStep::TerminateWslDistro(_)
            )),
            "a start must not stop or terminate: {steps:?}"
        );
    }

    /// The stop stage frees the VM without starting it again. On Windows it also ends the
    /// engine's own WSL distro, because a stopped app can leave that distro resident.
    #[test]
    fn stopping_for_idleness_never_starts_anything() {
        for windows in [true, false] {
            let steps = engine_stop_plan(windows);
            assert!(
                !steps
                    .iter()
                    .any(|step| matches!(step, EngineRestartStep::StartDockerDesktop | EngineRestartStep::RestartDockerDesktop)),
                "a stop plan must not start Docker Desktop: {steps:?}"
            );
            assert_eq!(steps.first(), Some(&EngineRestartStep::StopDockerDesktop));
            assert_eq!(
                steps.iter().any(|step| matches!(step, EngineRestartStep::TerminateWslDistro(_))),
                windows,
                "the named distro is ended only on the platform that has one"
            );
        }
    }

    /// `wsl -l -q` is UTF-16LE, so the search is done on decoded text, not on the raw bytes.
    #[test]
    fn the_docker_distro_is_found_in_a_utf16_listing() {
        let listing = "Ubuntu\ndocker-desktop\ndocker-desktop-data\n";
        let mut bytes = Vec::new();
        for unit in listing.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_utf16le(&bytes), listing);
        assert_eq!(
            docker_distro_from_listing(&decode_utf16le(&bytes)).as_deref(),
            Some("docker-desktop")
        );
    }

    /// Docker Desktop can run in its own LinuxKit VM with no WSL at all, and the operator's
    /// own distros are never Docker's to end. Both are "nothing to terminate".
    #[test]
    fn a_listing_without_a_docker_distro_has_nothing_to_terminate() {
        assert_eq!(docker_distro_from_listing("Ubuntu\nDebian\n"), None);
        assert_eq!(docker_distro_from_listing(""), None);
        // A `wsl` that predates WSL2 prints a usage message on stderr and exits non-zero,
        // so this never sees it -- but garbage must not look like a distro either.
        assert_eq!(docker_distro_from_listing(&decode_utf16le(b"garbage")), None);
    }
}
/// What the image for a set of settings currently is.
///
/// Derived from the tag and the build registry rather than from a remembered flag: the tag
/// is a hash of every build input, so "does this exist" is a complete answer, and a stored
/// flag is one more thing that can drift out of step with it.
#[derive(Debug, PartialEq, Eq)]
pub enum ImageState {
    /// Built and usable now.
    Ready,
    /// Not built, and something is building it.
    Building,
    /// Not built, and nothing is.
    Missing,
}

/// Answer for one tag: does it exist, and is anything building it?
pub fn image_state(present: bool, building: bool) -> ImageState {
    match (present, building) {
        // An image that is there is usable even if a rebuild is also running.
        (true, _) => ImageState::Ready,
        (false, true) => ImageState::Building,
        (false, false) => ImageState::Missing,
    }
}

#[cfg(test)]
mod image_state_tests {
    use super::*;

    #[test]
    fn an_image_that_is_there_is_ready() {
        assert_eq!(image_state(true, false), ImageState::Ready);
        assert_eq!(image_state(true, true), ImageState::Ready);
    }

    #[test]
    fn an_image_that_is_being_built_is_building() {
        assert_eq!(image_state(false, true), ImageState::Building);
    }

    #[test]
    fn an_image_that_is_not_built_and_not_being_built_is_missing() {
        assert_eq!(image_state(false, false), ImageState::Missing);
    }

    /// Cancelling the build for the tag we want would throw away the work that is producing
    /// exactly the image the launch is about to need.
    #[test]
    fn nothing_is_cancelled_when_the_build_is_for_the_tag_we_want() {
        assert!(!Docker::cancel_superseded("img", "img"));
    }

    #[test]
    fn nothing_is_cancelled_when_there_was_no_previous_image() {
        assert!(!Docker::cancel_superseded("", "img"));
    }
}
/// The WSL2 distro Docker Desktop's engine runs in, if this machine has one.
///
/// Docker Desktop is not always WSL-backed: on Windows it can run in its own LinuxKit VM
/// instead, and then there is no distro to end. `wsl -l -q` fails outright on a `wsl` that
/// predates WSL2, which is the same answer -- nothing to terminate -- and its output is
/// UTF-16LE, so it is decoded before it is searched.
fn docker_wsl_distro() -> Option<String> {
    let mut cmd = bare_command(Path::new("wsl"));
    cmd.args(["-l", "-q"]);
    let output = wait_bounded(cmd, ENGINE_RESTART_STEP_TIMEOUT).ok()?;
    if !output.status.success() {
        return None;
    }
    docker_distro_from_listing(&decode_utf16le(&output.stdout))
}

/// The docker distro's name in `wsl -l -q` output, if it is listed.
///
/// Only a distro whose name begins with `docker-desktop` is Docker's own; an operator's
/// Ubuntu or Debian distro is theirs, and is never ended.
fn docker_distro_from_listing(listing: &str) -> Option<String> {
    listing
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("docker-desktop"))
        .map(str::to_string)
}

/// `wsl.exe` writes UTF-16 little-endian, often with a byte-order mark.
fn decode_utf16le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units).replace('\u{feff}', "")
}

/// A command with no console window and no stdin.
///
/// The docker CLI, the `wsl` it needs for a restart, and the host's git are all spawned by a
/// GUI app on Windows, where a child process without this flag flashes a console window.
pub(crate) fn bare_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::null());
    cmd
}

/// Why a bounded command did not produce anything usable.
///
/// The distinction is the point of the sharing probe: a command nobody answered is a fact about
/// Docker Desktop, while a command that answered "no" is a fact about the thing it was asked about.
/// Reported as a type rather than sniffed back out of a sentence, because the app reacts
/// differently -- one of these is the sticky "the runtime is not answering" state, and the other is
/// an explanation about a directory.
#[derive(Debug)]
pub(crate) enum BoundedFailure {
    /// It never answered and was killed. Nothing about the command or its arguments is known.
    NoAnswer { limit: std::time::Duration },
    /// It could not be started, or it refused and said why: docker's own words.
    Refused(String),
}

impl BoundedFailure {
    /// The sentence a caller shows when it has nothing better to say.
    pub(crate) fn sentence(&self) -> String {
        match self {
            BoundedFailure::NoAnswer { limit } => format!(
                "it gave no answer within {}s, so it was killed. This command is not the problem: \
                 something inside Docker is not answering, and restarting Docker Desktop is the usual \
                 fix.",
                limit.as_secs()
            ),
            BoundedFailure::Refused(detail) => detail.clone(),
        }
    }
}

/// Run a child with a deadline, killing it if it outlives one.
///
/// `pub(crate)` so a git clone gets the same bound this gives every docker command: a GUI has
/// no terminal to interrupt a child that has stopped answering, so the deadline is the only
/// thing that ends one.
pub(crate) fn wait_bounded(
    cmd: Command,
    limit: std::time::Duration,
) -> std::result::Result<std::process::Output, String> {
    wait_bounded_typed(cmd, limit).map_err(|err| err.sentence())
}

/// The same bound, keeping *why* it failed.
pub(crate) fn wait_bounded_typed(
    mut cmd: Command,
    limit: std::time::Duration,
) -> std::result::Result<std::process::Output, BoundedFailure> {
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|err| BoundedFailure::Refused(format!("could not start it: {err}")))?;
    let stdout = child.stdout.take().expect("the stdout pipe was requested");
    let stderr = child.stderr.take().expect("the stderr pipe was requested");

    // The pipes are drained on threads so a chatty child can never fill one and block while
    // we poll for its exit. The deadline is enforced with the child's own process handle:
    // `kill()` is TerminateProcess on Windows, which cannot be refused the way a taskkill of
    // the tree can be -- and a previous version of this bound waited forever because its
    // taskkill had been refused.
    let stdout_thread = std::thread::spawn(move || drain(stdout));
    let stderr_thread = std::thread::spawn(move || drain(stderr));

    let deadline = std::time::Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                // Joined so the pipes are closed before the error is returned, but the
                // output of a command that had to be killed is not worth reporting.
                let _ = stdout_thread.join();
                let _ = stderr_thread.join();
                return Err(BoundedFailure::NoAnswer { limit });
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(err) => {
                let _ = child.kill();
                return Err(BoundedFailure::Refused(format!(
                    "could not be waited on: {err}"
                )));
            }
        }
    };
    let stdout = stdout_thread.join().unwrap_or_default();
    let stderr = stderr_thread.join().unwrap_or_default();
    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}

/// Read a child pipe to the end on a helper thread.
fn drain(mut pipe: impl std::io::Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = pipe.read_to_end(&mut bytes);
    bytes
}

#[cfg(test)]
mod command_timeout_tests {
    use super::*;

    /// A command that ignores its limit hangs the caller forever, which is the shape of the bug
    /// this bound exists for. The child sleeps far longer than the limit, and the limit is short,
    /// so the test is short too.
    #[test]
    fn a_command_that_outstays_its_limit_is_ended_and_reported() {
        let mut cmd = if cfg!(windows) {
            let mut cmd = Command::new("ping");
            cmd.args(["-n", "20", "127.0.0.1"]);
            cmd
        } else {
            let mut cmd = Command::new("sleep");
            cmd.arg("20");
            cmd
        };
        cmd.stdout(Stdio::null());
        let started = std::time::Instant::now();
        let outcome = wait_bounded(cmd, std::time::Duration::from_millis(400));
        let elapsed = started.elapsed();
        let message = outcome.expect_err("the limit has to end it, not the command");
        assert!(message.contains("gave no answer within"), "and say why: {message}");
        assert!(
            elapsed < std::time::Duration::from_secs(10),
            "promptly, not eventually: {elapsed:?}"
        );
    }

    /// The ordinary case is untouched: a command that finishes is a command that finishes.
    #[test]
    fn a_command_that_finishes_returns_its_output() {
        let mut cmd = if cfg!(windows) {
            let mut cmd = Command::new("cmd");
            cmd.args(["/c", "echo", "hello"]);
            cmd
        } else {
            let mut cmd = Command::new("echo");
            cmd.arg("hello");
            cmd
        };
        cmd.stdout(Stdio::piped());
        let output = wait_bounded(cmd, std::time::Duration::from_secs(30)).expect("should run");
        assert!(String::from_utf8_lossy(&output.stdout).contains("hello"));
    }

    /// The sharing probe decides what to do next from *which* of these it got: silence means stop
    /// and say the runtime is unwell, while a refusal is worth trying on the other image. That
    /// distinction has to survive the bound, so it is a type rather than a sentence to be searched
    /// for keywords in -- which is what the probe used to do, matching on wording.
    #[test]
    fn silence_is_told_apart_from_a_command_that_answers() {
        let mut hangs = if cfg!(windows) {
            let mut cmd = Command::new("ping");
            cmd.args(["-n", "20", "127.0.0.1"]);
            cmd
        } else {
            let mut cmd = Command::new("sleep");
            cmd.arg("20");
            cmd
        };
        hangs.stdout(Stdio::null());
        match wait_bounded_typed(hangs, std::time::Duration::from_millis(400)) {
            Err(BoundedFailure::NoAnswer { limit }) => {
                assert_eq!(limit, std::time::Duration::from_millis(400));
            }
            other => panic!("a command nobody answered is the silent case: {other:?}"),
        }

        // A command that answers by refusing is not that: it comes back, carrying its status.
        let mut refuses = if cfg!(windows) {
            let mut cmd = Command::new("cmd");
            cmd.args(["/c", "exit", "3"]);
            cmd
        } else {
            let mut cmd = Command::new("false");
            cmd.arg("");
            cmd
        };
        refuses.stdout(Stdio::null());
        let output = wait_bounded_typed(refuses, std::time::Duration::from_secs(30))
            .expect("it answered, which is the point");
        assert!(!output.status.success(), "and said no");
    }
}

/// The container inventory and the rule that decides what is abandoned.
///
/// The rule is the part that can be wrong in a dangerous direction -- deleting a container a
/// session is using, or leaving one that holds a name for ever -- so it is a pure function and
/// every branch has a test. The parsing is here too, because the fields it reads are what the
/// rule is fed.
#[cfg(test)]
mod container_inventory_tests {
    use super::*;

    fn container(name: &str, project: Option<&str>, age_ms: i64) -> ManagedContainer {
        ManagedContainer {
            name: name.to_string(),
            image: "deepsand/runtime:0.1.0-abc".to_string(),
            state: "running".to_string(),
            status: "Up 5 minutes".to_string(),
            project_id: project.map(str::to_string),
            created_ms: Some(crate::now_ms() - age_ms),
            labelled: true,
            owner_pid: Some(std::process::id()),
        }
    }

    /// Older than the grace period by one millisecond, so the boundary itself is what the
    /// "young" test checks rather than a comfortable margin.
    const OLD: i64 = CONTAINER_GRACE_MS + 1;

    /// The common case: a container this process started, which no session owns any more.
    fn reason(
        value: &ManagedContainer,
        live: &[String],
        starting: &[String],
        known: &[String],
    ) -> Option<&'static str> {
        reason_owned(value, OwnerState::ThisProcess, live, starting, known)
    }

    fn reason_owned(
        value: &ManagedContainer,
        owner: OwnerState,
        live: &[String],
        starting: &[String],
        known: &[String],
    ) -> Option<&'static str> {
        abandonment_reason(
            value,
            owner,
            live,
            starting,
            known,
            crate::now_ms(),
            CONTAINER_GRACE_MS,
        )
    }

    #[test]
    fn a_container_a_live_session_owns_is_never_abandoned() {
        assert_eq!(
            reason(
                &container("deepsand-demo", Some("p1"), OLD),
                &["deepsand-demo".to_string()],
                &[],
                &["p1".to_string()]
            ),
            None,
            "a session is using it, so the sweep must not even consider it"
        );
    }

    #[test]
    fn a_start_in_flight_protects_its_container() {
        assert_eq!(
            reason(
                &container("deepsand-demo", Some("p1"), OLD),
                &[],
                &["p1".to_string()],
                &["p1".to_string()]
            ),
            None,
            "the container exists before the session is registered, and that gap is not abandonment"
        );
    }

    #[test]
    fn a_container_younger_than_the_grace_period_is_left_alone() {
        assert_eq!(
            reason(
                &container("deepsand-probe-1", None, CONTAINER_GRACE_MS - 1),
                &[],
                &[],
                &[]
            ),
            None,
            "a sharing probe creates a container for a few seconds"
        );
    }

    #[test]
    fn an_old_container_with_no_session_is_abandoned() {
        assert_eq!(
            reason(
                &container("deepsand-demo", Some("p1"), OLD),
                &[],
                &[],
                &["p1".to_string()]
            ),
            Some("no-session")
        );
    }

    #[test]
    fn a_container_for_a_project_that_is_gone_is_abandoned() {
        assert_eq!(
            reason(
                &container("deepsand-demo", Some("gone"), OLD),
                &[],
                &[],
                &["p1".to_string()]
            ),
            Some("project-missing"),
            "the project was removed, so nothing can ever start this sandbox again"
        );
    }

    #[test]
    fn a_container_with_no_project_of_its_own_is_left_over_from_a_previous_run() {
        assert_eq!(
            reason(&container("deepsand-probe-1", None, OLD), &[], &[], &[]),
            Some("previous-run")
        );
    }

    #[test]
    fn an_age_that_could_not_be_read_is_never_called_old() {
        let mut unknown = container("deepsand-probe-1", None, OLD);
        unknown.created_ms = None;
        assert_eq!(
            reason(&unknown, &[], &[], &[]),
            None,
            "an unreadable age is not evidence, and the startup sweep still removes it"
        );
    }

    /// `deepsandctl run`, and a second instance with its own data directory, both start
    /// sandboxes this process has no session for. They are in use, so the sweep must not
    /// consider them at all -- not even after the grace period.
    #[test]
    fn a_container_another_live_process_owns_is_never_abandoned() {
        assert_eq!(
            reason_owned(
                &container("deepsand-demo", Some("p1"), OLD),
                OwnerState::AliveElsewhere,
                &[],
                &[],
                &["p1".to_string()]
            ),
            None
        );
    }

    /// The same container whose owner has exited is residue: nobody can be using it.
    #[test]
    fn a_container_whose_owner_is_gone_is_abandoned() {
        assert_eq!(
            reason_owned(
                &container("deepsand-demo", Some("p1"), OLD),
                OwnerState::Gone,
                &[],
                &[],
                &["p1".to_string()]
            ),
            Some("no-session")
        );
    }

    /// A container from a build before the label existed has no owner to check. Unknown is
    /// not evidence of abandonment, so the running sweep leaves it alone.
    #[test]
    fn a_container_with_no_owner_record_is_left_alone() {
        assert_eq!(
            reason_owned(
                &container("deepsand-demo", Some("p1"), OLD),
                OwnerState::Unknown,
                &[],
                &[],
                &["p1".to_string()]
            ),
            None
        );
    }

    fn row(names: &str, image: &str, labels: &str) -> String {
        serde_json::json!({
            "Names": names,
            "Image": image,
            "State": "created",
            "Status": "Created",
            "Labels": labels,
            "CreatedAt": "2026-10-26 09:37:23 -0600 MDT",
        })
        .to_string()
    }

    #[test]
    fn an_unlabelled_probe_is_recognised_by_its_name_and_runtime_image() {
        let parsed = parse_ps_container(
            &row("deepsand-probe-17", "deepsand/runtime:0.1.0-old", ""),
            "deepsand/runtime:0.1.0",
        )
        .expect("a container under our prefix, from our image, is ours");
        assert!(!parsed.labelled, "this is the case the label alone missed");
        assert_eq!(parsed.name, "deepsand-probe-17");
        assert!(
            parsed.created_ms.is_some(),
            "its age has to be readable for the grace period to mean anything"
        );
    }

    #[test]
    fn a_container_that_is_not_ours_is_not_in_the_inventory() {
        assert!(
            parse_ps_container(&row("my-postgres", "postgres:16", ""), "deepsand/runtime:0.1.0")
                .is_none(),
            "a stranger's container is never ours to delete"
        );
        assert!(
            parse_ps_container(
                &row("postgres", "deepsand/runtime:0.1.0", ""),
                "deepsand/runtime:0.1.0"
            )
            .is_none(),
            "the name prefix is part of the signal, not only the image"
        );
    }

    #[test]
    fn the_managed_label_alone_is_enough_even_for_an_unfamiliar_name() {
        let parsed = parse_ps_container(
            &row("something-else", "busybox:1", "deepsand.managed=1,deepsand.project=p1"),
            "deepsand/runtime:0.1.0",
        )
        .expect("the label is Deepsand's own claim about the container");
        assert_eq!(parsed.project_id.as_deref(), Some("p1"));
    }

    #[test]
    fn the_owner_pid_is_read_from_the_label_and_absence_is_not_zero() {
        let owned = parse_ps_container(
            &row(
                "deepsand-demo",
                "deepsand/runtime:0.1.0-abc",
                "deepsand.managed=1,deepsand.project=p1,deepsand.owner_pid=4242",
            ),
            "deepsand/runtime:0.1.0",
        )
        .expect("a labelled container is ours");
        assert_eq!(owned.owner_pid, Some(4242));

        let unlabelled = parse_ps_container(
            &row("deepsand-demo", "deepsand/runtime:0.1.0-abc", "deepsand.managed=1"),
            "deepsand/runtime:0.1.0",
        )
        .unwrap();
        assert_eq!(
            unlabelled.owner_pid, None,
            "a container from before the label is unknown, not owned by pid 0"
        );

        let garbled = parse_ps_container(
            &row(
                "deepsand-demo",
                "deepsand/runtime:0.1.0-abc",
                "deepsand.managed=1,deepsand.owner_pid=not-a-pid",
            ),
            "deepsand/runtime:0.1.0",
        )
        .unwrap();
        assert_eq!(garbled.owner_pid, None);
    }

    #[test]
    fn docker_creation_times_are_understood_in_their_own_offset() {
        let first = parse_docker_timestamp("2026-10-26 09:37:23 -0600 MDT")
            .expect("Docker's CreatedAt is date, clock, numeric offset and a zone name");
        let second = parse_docker_timestamp("2026-10-26 09:38:23 -0600 MDT").unwrap();
        assert_eq!(second - first, 60_000);
        assert_eq!(
            parse_docker_timestamp("2026-10-26 15:37:23 +0000 UTC").unwrap(),
            first,
            "the same instant written in another offset is the same instant"
        );
        assert_eq!(parse_docker_timestamp("not a time"), None);
        assert_eq!(parse_docker_timestamp(""), None);
    }

    #[test]
    fn a_container_that_is_created_or_exited_is_reported_as_stopped() {
        let mut value = container("deepsand-demo", Some("p1"), OLD);
        value.state = "created".into();
        assert!(value.is_stopped());
        value.state = "exited".into();
        assert!(value.is_stopped());
        value.state = "running".into();
        assert!(!value.is_stopped());
    }
}

#[cfg(test)]
mod sandbox_write_tests {
    use super::*;

    fn runs_as_the_sandbox_user(args: &[&str]) -> bool {
        args.windows(2).any(|pair| pair[0] == "-u" && pair[1] == SANDBOX_UID)
    }

    /// Root in this sandbox has no `CAP_DAC_OVERRIDE`, and `/home/deepcode` is owned by uid
    /// 1000. A write that runs as root fails with EACCES in a 755 directory and, before this,
    /// the script's trailing `|| true` turned that into exit 0 -- so the window typed a path
    /// into the agent's prompt for a file that was never there.
    #[test]
    fn a_host_write_runs_as_the_sandbox_user_with_its_stdin_attached() {
        let args = write_exec_args("deepsand-demo", "/home/deepcode/.deepcode/attachments/x.png");
        assert!(
            runs_as_the_sandbox_user(&args),
            "the write has to run as the user that owns the directory: {args:?}"
        );
        assert!(
            args.contains(&"-i"),
            "without stdin attached the write produces an empty file: {args:?}"
        );
        assert!(
            args.contains(&"cat > \"$1\""),
            "the bytes have to be copied, not interpreted: {args:?}"
        );
    }

    /// A script ending in `|| true` reports success after a failure. That is the shape of the
    /// bug that let an attachment path reach the agent with no file behind it.
    #[test]
    fn a_failed_write_is_never_reported_as_success() {
        let write = write_exec_args("c", "/p");
        let copy = copy_exec_args("c", "/d", "n");
        let mkdir = mkdir_exec_args("c", "/d");
        for args in [&write[..], &copy[..], &mkdir[..]] {
            assert!(
                runs_as_the_sandbox_user(args),
                "every host write runs as the sandbox user: {args:?}"
            );
            assert!(
                !args.iter().any(|arg| arg.contains("|| true")),
                "a failed write must exit non-zero: {args:?}"
            );
        }
    }

    /// A dropped file is streamed, so stdin has to stay attached after `-u`.
    #[test]
    fn a_dropped_file_is_streamed_as_the_sandbox_user() {
        let args = copy_exec_args("c", "/tmp/deepsand-incoming", "photo.png");
        assert!(runs_as_the_sandbox_user(&args));
        assert!(args.contains(&"-i"), "stdin is the file: {args:?}");
        assert_eq!(args.last().copied(), Some("photo.png"));
    }
}
