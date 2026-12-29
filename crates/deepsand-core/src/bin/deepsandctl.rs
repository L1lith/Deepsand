//! `deepsandctl` - drive a Deepsand sandbox without the desktop app.
//!
//! Everything the GUI does is available here. That keeps the core honest (no
//! behaviour can hide in the frontend), and it means the sandbox can be
//! exercised, scripted and reviewed on a machine with no display.
//!
//! ```text
//!   deepsandctl doctor
//!   deepsandctl project add "my-website" .
//!   deepsandctl plan my-website              # print the exact docker run argv
//!   deepsandctl run my-website               # attach the sandbox to this terminal
//!   deepsandctl watch my-website             # act as the permission broker
//!   deepsandctl grants my-website add ~/brand --write
//! ```

use deepsand_core::broker::Broker;
use deepsand_core::credentials;
use deepsand_core::docker::Docker;
use deepsand_core::docker_memory;
use deepsand_core::docker_shares;
use deepsand_core::model::*;
use deepsand_core::policy::{self, MountKind, PlanInput};
use deepsand_core::secrets;
use deepsand_core::session::{Session, SessionOptions};
use deepsand_core::settings as container_settings;
use deepsand_core::store::Store;
use deepsand_core::{paths, Result, SandboxError};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// How the CLI answers permission requests when there is no human on the other
/// end. Deliberately deny-by-default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ApprovePolicy {
    Deny,
    GrantRead,
    GrantWrite,
}

fn main() {
    let code = match run() {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("error: {err}");
            match err {
                SandboxError::Policy(_) => 2,
                SandboxError::Path(_) => 2,
                _ => 1,
            }
        }
    };
    std::process::exit(code);
}

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();

    // Global option: --data-dir <path>
    let mut data_dir = Store::default_data_dir();
    if let Some(index) = args.iter().position(|a| a == "--data-dir") {
        if index + 1 >= args.len() {
            return Err(SandboxError::Other(anyhow::anyhow!("--data-dir needs a path")));
        }
        data_dir = PathBuf::from(args.remove(index + 1));
        args.remove(index);
    }

    let command = args.first().cloned().unwrap_or_else(|| "help".to_string());
    let rest = if args.is_empty() { Vec::new() } else { args[1..].to_vec() };

    match command.as_str() {
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("deepsandctl {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "doctor" => cmd_doctor(&data_dir),
        "project" | "projects" => cmd_project(&data_dir, &rest),
        "grants" | "grant" => cmd_grants(&data_dir, &rest),
        "plan" => cmd_plan(&data_dir, &rest),
        "run" => cmd_run(&data_dir, &rest),
        "watch" => cmd_watch(&data_dir, &rest),
        "requests" => cmd_requests(&data_dir, &rest),
        "network" => cmd_network(&data_dir, &rest),
        "docker-shares" => cmd_docker_shares(&rest),
        "images" => cmd_images(&data_dir, &rest),
        other => Err(SandboxError::Other(anyhow::anyhow!(
            "unknown command '{other}'. Run `deepsandctl help`."
        ))),
    }
}

fn print_help() {
    println!(
        "\
deepsandctl - drive a Deepsand sandbox without the desktop app

USAGE
  deepsandctl [--data-dir <path>] <command> [args]

COMMANDS
  doctor                        Check Docker, the runtime image and the data directory
  project add <name> <dir>      Create a project whose working directory is <dir>
  project list                  List projects
  project show <name|id>        Show one project in full
  project remove <name|id>      Forget a project (its session volume is kept)
  grants <project>              List the permissions a project currently has
  grants <project> add <dir> [--write] [--label <label>] [--purpose <text>]
  grants <project> rm <slug>    Revoke a permission
  plan <project>                Print the exact `docker run` argument vector
  run <project> [--resume] [--approve deny|read|write]
                                Start the sandbox attached to this terminal
  watch <project>               Be the permission broker: show and answer requests
  requests <project>            List requests currently waiting for a decision
  network <project> [mode]      Show or change the egress policy
                                (none|internet|allowlisted|full)
  docker-shares [--prune]       List Docker Desktop's host file shares, or remove
                                entries whose paths no longer exist
  images [--prune]              List the runtime images, or remove the ones no
                                project would run and no container uses

NOTES
  `run` and `watch` are meant to be used together in two terminals: `run`
  attaches the container to one, `watch` acts as the human approval side on the
  other. With `--approve deny` (the default) `run` refuses everything itself,
  which is the safe way to smoke-test.
"
    );
}

/* ------------------------------------------------------------------------- */
/* doctor                                                                    */
/* ------------------------------------------------------------------------- */

/// Print what Docker Desktop's VM asks for, what this machine has, and what the last engine
/// start said.
///
/// Printed before the Docker probe and kept separate from it, because the most useful thing on
/// a machine where the engine will not start is exactly the information the engine cannot
/// provide. The memory failure is in Docker Desktop's own log, and nothing else in Deepsand
/// reads it.
fn report_memory() {
    let host = docker_memory::host_memory();
    let desktop = docker_memory::docker_desktop_memory();
    let vm_memory_mb = desktop.as_ref().and_then(|desktop| desktop.vm_memory_mb);

    match host {
        Some(host) => println!(
            "host memory    : {} MB total, {} MB available, commit {} of {} MB",
            host.total_mb, host.available_mb, host.commit_used_mb, host.commit_limit_mb
        ),
        None => println!("host memory    : UNKNOWN (the operating system did not report it)"),
    }

    match &desktop {
        Some(desktop) => {
            let backend = if desktop.hyperv { "Hyper-V" } else { "WSL" };
            match desktop.vm_memory_mb {
                Some(mb) => println!(
                    "docker desktop : {backend} VM, {mb} MB RAM{}",
                    desktop
                        .swap_mb
                        .map(|swap| format!(", {swap} MB swap"))
                        .unwrap_or_default()
                ),
                None => println!(
                    "docker desktop : {backend}, no VM memory setting in {}",
                    desktop.settings_path.display()
                ),
            }
        }
        None => println!("docker desktop : memory settings not found"),
    }

    if let Some(host) = host {
        match docker_memory::verdict(&host, vm_memory_mb) {
            docker_memory::MemoryVerdict::Plenty => println!(
                "memory now     : OK for a {} MB VM ({} MB free)",
                vm_memory_mb.unwrap_or(0),
                host.headroom_mb()
            ),
            docker_memory::MemoryVerdict::Tight => println!(
                "memory now     : TIGHT for a {} MB VM ({} MB free; {} MB of margin is wanted)",
                vm_memory_mb.unwrap_or(0),
                host.headroom_mb(),
                docker_memory::START_HEADROOM_MB
            ),
            docker_memory::MemoryVerdict::Insufficient => println!(
                "memory now     : NOT ENOUGH for a {} MB VM ({} MB free) - close memory-heavy \
                 applications before starting Docker Desktop",
                vm_memory_mb.unwrap_or(0),
                host.headroom_mb()
            ),
            docker_memory::MemoryVerdict::Unknown => {
                println!("memory now     : not judged (no VM size to compare against)")
            }
        }
    }

    if let Some(failure) = docker_memory::engine_start_memory_failure() {
        match (failure.vm_memory_mb, failure.at) {
            (Some(mb), Some(at)) => println!(
                "engine memory  : the last start failed: {mb} MB of VM RAM could not be supplied ({at})"
            ),
            (Some(mb), None) => println!(
                "engine memory  : the last start failed: {mb} MB of VM RAM could not be supplied"
            ),
            (None, Some(at)) => println!(
                "engine memory  : the last start failed for want of memory ({at})"
            ),
            (None, None) => println!("engine memory  : the last start failed for want of memory"),
        }
        println!("                 {}", failure.log_path.display());
    }
}

/// What the host itself says about supporting Docker Desktop, and whether it has a history of
/// hanging. Printed by `doctor` because it is the one place an operator looks when the machine
/// stops responding, and because a host freeze is not a project failure.
fn report_host_health() {
    let health = deepsand_core::host_health::HostHealth::read();

    match health.windows_build {
        Some(build) => {
            let verdict = match health.docker_desktop_supported() {
                Some(true) => "supported by Docker Desktop".to_string(),
                Some(false) => format!(
                    "UNSUPPORTED by Docker Desktop (needs build {} / Windows 10 22H2 or newer)",
                    deepsand_core::host_health::DOCKER_DESKTOP_MIN_WINDOWS_BUILD
                ),
                None => "support not judged".to_string(),
            };
            println!("host OS        : Windows build {build} ({verdict})");
        }
        None => println!("host OS        : not reported (the Windows build could not be read)"),
    }

    if !health.unexpected_boots.is_empty() {
        let count = if health.unexpected_boots.len()
            >= deepsand_core::host_health::UNEXPECTED_SHUTDOWN_QUERY_LIMIT
        {
            format!("at least {}", health.unexpected_boots.len())
        } else {
            health.unexpected_boots.len().to_string()
        };
        println!(
            "host freezes   : {count} recent unexpected-shutdown record(s); newest boot after one at {}",
            health.unexpected_boots[0]
        );
    }
    if let Some(bugcheck) = &health.last_bugcheck {
        println!("last bugcheck  : {bugcheck}");
    }
    for warning in health.warnings() {
        println!("host warning   : {warning}");
    }
}

fn cmd_doctor(data_dir: &Path) -> Result<()> {
    println!("deepsandctl {}", env!("CARGO_PKG_VERSION"));
    println!("data directory : {}", data_dir.display());

    let store = Store::load(data_dir.to_path_buf())?;
    println!("projects       : {}", store.projects().len());

    // Before the probe: this is the half of "Docker will not start" that survives the daemon
    // being absent, and it is what the window's message is derived from.
    report_memory();
    // And the host's own compatibility/stability record, because a machine that freezes is
    // not a project that failed. This is the diagnosis a force-reboot destroys everywhere else.
    report_host_health();

    let docker_status = match Docker::locate() {
        Ok(docker) => docker.probe(store.settings().image.as_str()),
        Err(err) => {
            println!("docker         : UNAVAILABLE ({err})");
            return Ok(());
        }
    };

    println!("docker client  : {}", or_unknown(&docker_status.client_version));
    println!("docker server  : {}", or_unknown(&docker_status.server_version));
    println!("docker platform: {}", or_unknown(&docker_status.operating_system));
    println!("docker desktop : {}", docker_status.desktop);
    println!("daemon ready   : {}", docker_status.available);
    // The engine's own RAM is the ceiling a container's `--memory` has to stay below. A project
    // asking for more than this cannot be stopped by its cgroup: the VM runs out first and the
    // whole engine stalls. The plan applies the same fit; this line is the one that says so
    // without starting anything.
    match docker_status.memory_mb {
        Some(mb) => {
            let fitted = docker_memory::fit_limits(&ResourceLimits::default(), Some(mb));
            println!(
                "engine memory  : {mb} MB total; a default project request ({} MB, {} MB /tmp) is \
                 planned at {} MB, {} MB /tmp",
                ResourceLimits::default().memory_mb,
                ResourceLimits::default().tmpfs_mb,
                fitted.limits.memory_mb,
                fitted.limits.tmpfs_mb
            );
            if fitted.warning.is_some() {
                println!(
                    "                 raise Docker Desktop's memory if a project needs more than \
                     the engine can give it"
                );
            }
        }
        None => println!("engine memory  : the engine did not report its total RAM"),
    }
    // The settings tag is the stem every project's tag is derived from, and it is not the
    // image any project runs. Printing it alone read as "the runtime image is present" while
    // a project's own tag could be missing entirely, so both are shown.
    //
    // "present" here means an image built *from* this stem -- the base tag or any derived one --
    // because that is the question the window's badge asks. It used to ask whether the base tag
    // existed, which the app never builds; once the sweep removed that unused base image, the
    // badge said "missing" permanently while every project's image was there.
    println!(
        "runtime stem   : {} ({})",
        store.settings().image,
        if docker_status.image_present {
            "present - at least one image built from it"
        } else {
            "MISSING - build it from the app, or run the project"
        }
    );
    if !docker_status.detail.is_empty() {
        println!("note           : {}", docker_status.detail);
    }

    // Each project's own image, and whether the profile the daemon will apply is the profile
    // that image carries. The daemon resolves `--security-opt=seccomp=` on the host, so this
    // is the only place the two halves are ever compared -- R3-A of the escape assessment.
    //
    // Per project, and not once against the stem: the stem is not the image any project runs,
    // so a check against it would compare the host's profile with an artifact nothing starts.
    // An image that is not present is reported as unchecked rather than as a mismatch,
    // because a missing image is what the next Run builds.
    let hardening = matches!(store.settings().security.seccomp, SeccompProfile::Hardened);
    let profile = deepsand_core::seccomp::profile_path(hardening);
    match (Docker::locate(), profile) {
        (Ok(docker), Some(profile)) => {
            for project in store.projects() {
                let image = container_settings::settings_for_project_modes(store.settings(), project)
                .image;
                let verdict = if docker.image_present(&image) {
                    match verify_profile_against_image(&docker, &image, &profile) {
                        Ok(_) => "present, profile matches".to_string(),
                        Err(err) => format!("SECCOMP MISMATCH - {err}"),
                    }
                } else {
                    "MISSING - built on the next run".to_string()
                };
                println!("  project image: {} -> {image} ({verdict})", project.name);
            }
        }
        (_, None) => println!(
            "seccomp        : none (hardening is off, or runtime/seccomp-hardened.json is missing)"
        ),
        (Err(err), _) => println!("seccomp        : cannot be checked ({err})"),
    }

    // The files an image is built from, and whether the copy on disk is still readable. A
    // machine that loses the contents of a write while keeping its size leaves a Dockerfile of
    // NULs behind, and Docker's answer to that names nothing an operator can act on.
    if let Some(dir) = deepsand_core::seccomp::runtime_dir() {
        let damage = deepsand_core::runtime_files::audit(&dir);
        if damage.is_empty() {
            println!("runtime files : readable ({})", dir.display());
        } else {
            for entry in damage {
                println!("runtime files : DAMAGED - {}", entry.describe());
            }
            println!("                a build repairs these from the copy inside the app");
        }

        // Which patches an image built from *this* tree would carry. A window running an older
        // build resolves the `runtime/` next to its own executable, and that tree can predate
        // both TUI patches: the terminal then scrolls on every repaint and the `@`-index blocks
        // the first frame, while every other line of output reads normally. The revision in the
        // tag is derived from this tree, so it is printed beside the patches for comparison.
        let revision = deepsand_core::seccomp::runtime_revision(&dir);
        let patches = deepsand_core::runtime_files::tui_patches(&dir);
        if patches.len() == deepsand_core::runtime_files::TUI_PATCHES.len() {
            println!("runtime tree  : {revision} (TUI patches: {})", patches.join(", "));
        } else {
            let missing = deepsand_core::runtime_files::missing_tui_patches(&dir);
            println!(
                "runtime tree  : {revision} (NO TUI PATCHES: missing {})",
                missing.join(", ")
            );
            println!(
                "                an image built from this tree repaints its whole conversation on every"
            );
            println!(
                "                tick -- the terminal scrolls -- and its @-index delays the first frame."
            );
            println!(
                "                This is what a build older than the patches looks like: install a"
            );
            println!("                current Deepsand, or run it from the repository.");
        }
    }

    println!();
    println!("host file sharing (required: the project directory is bind-mounted):");
    match Docker::locate() {
        Ok(docker) => {
            let probe_dir = store
                .projects()
                .first()
                .map(|p| PathBuf::from(&p.root_dir))
                .filter(|p| p.is_dir())
                .unwrap_or_else(|| data_dir.to_path_buf());
            let check = docker.check_host_sharing(&probe_dir, store.settings().image.as_str());
            println!("  directory : {}", probe_dir.display());
            println!("  readable  : {}", if check.ok { "yes" } else { "NO" });
            if !check.ok {
                println!("  {}", check.detail.replace('\n', "\n  "));
            }
        }
        Err(err) => println!("  skipped   : docker CLI not found ({err})"),
    }

    println!();
    println!("Docker Desktop host shares (stale entries slow the file-sharing watcher):");
    match docker_shares::read() {
        Ok(report) => {
            println!("  settings  : {}", report.settings_path.display());
            println!("  configured: {}", report.configured_count());
            println!("  missing   : {}", report.missing_count());
            let shown = report.missing().take(8).collect::<Vec<_>>();
            for share in &shown {
                println!("    {}", share.configured);
            }
            if report.missing_count() > shown.len() {
                println!("    ... and {} more", report.missing_count() - shown.len());
            }
            if report.missing_count() > 0 {
                println!(
                    "  run `deepsandctl docker-shares --prune` to remove the missing entries"
                );
            }
        }
        Err(err) => println!("  unavailable: {err}"),
    }

    println!();
    println!("credential source: {}", credentials::host_settings_path().display());
    let host = credentials::read_host_config();
    println!("  present      : {}", host.present);
    println!("  model        : {}", host.model.as_deref().unwrap_or("(unset)"));
    println!("  base URL     : {}", host.base_url.as_deref().unwrap_or("(unset)"));
    println!("  api key      : {}", host.masked_api_key().unwrap_or_else(|| "(unset)".into()));
    if let Some(err) = &host.error {
        println!("  error        : {err}");
    }

    println!();
    println!("hardening in effect for new projects:");
    let security = &store.settings().security;
    println!("  read-only rootfs   : {}", security.read_only_rootfs);
    println!("  no-new-privileges  : {}", security.no_new_privileges);
    println!("  seccomp            : {:?}", security.seccomp);
    println!("  apparmor requested : {}", security.apparmor);
    println!("  netfilter required : {}", security.netfilter_required);
    if docker_status.desktop {
        // The seccomp profile *is* attached here -- the code that skipped it on Docker
        // Desktop was removed, and `the_seccomp_profile_is_attached_even_on_docker_desktop`
        // covers it. AppArmor genuinely is not available in the VM, so the note says only
        // that, rather than repeating a claim that was wrong about the profile.
        println!("  note               : Docker Desktop runs the daemon in a VM. The seccomp");
        println!("                       profile is still attached; AppArmor is not available.");
    }
    Ok(())
}

fn or_unknown(value: &str) -> &str {
    if value.is_empty() {
        "(unknown)"
    } else {
        value
    }
}

/* ------------------------------------------------------------------------- */
/* projects                                                                  */
/* ------------------------------------------------------------------------- */

fn cmd_project(data_dir: &Path, args: &[String]) -> Result<()> {
    let mut store = Store::load(data_dir.to_path_buf())?;
    match args.first().map(String::as_str) {
        Some("add") => {
            if args.len() < 3 {
                return Err(SandboxError::Other(anyhow::anyhow!(
                    "usage: deepsandctl project add <name> <directory>"
                )));
            }
            let project = store.create_project(&args[1], &args[2])?;
            println!("created project '{}' ({})", project.name, project.id);
            println!("  workspace     : {}", project.root_dir);
            println!("  container     : {}", project.container_name());
            println!("  network       : {}", project.network.mode_str());
            println!();
            println!("next: `deepsandctl plan {}` to review the sandbox before starting it.", project.slug);
            Ok(())
        }
        Some("list") | None => {
            if store.projects().is_empty() {
                println!("no projects yet. Create one with `deepsandctl project add <name> <dir>`.");
                return Ok(());
            }
            println!("{:<24} {:<9} {:<10} {}", "NAME", "SLUG", "NETWORK", "WORKSPACE");
            for project in store.projects() {
                println!(
                    "{:<24} {:<9} {:<10} {}",
                    truncate(&project.name, 24),
                    truncate(&project.slug, 9),
                    project.network.mode_str(),
                    project.root_dir
                );
            }
            Ok(())
        }
        Some("show") => {
            let project = resolve_project(&store, args.get(1))?.clone();
            println!("{} ({})", project.name, project.id);
            println!("  workspace      : {}", project.root_dir);
            println!("  container      : {}", project.container_name());
            println!("  state volume   : {}", project.state_volume());
            println!("  network        : {}", project.network.mode_str());
            println!("  deepcode mode  : {:?}", project.deepcode_mode);
            println!("  created        : {}", deepsand_core::iso_from_ms(project.created_at_ms));
            println!(
                "  limits         : {} MiB, {} cpus, {} pids, {} MiB /tmp",
                project.limits.memory_mb,
                project.limits.cpus,
                project.limits.pids_limit,
                project.limits.tmpfs_mb
            );
            let app = store.settings().clone();
            let host = credentials::read_host_config();
            let app_key = match secrets::load_app_api_key(store.data_dir()) {
                Ok(key) => key,
                Err(err) => {
                    eprintln!("warning: {err}");
                    None
                }
            };
            let resolved =
                credentials::resolve_with_app_key(&project, &app, &host, app_key.as_deref());
            println!("  credentials    : from {}", resolved.provenance);
            println!("  model          : {}", resolved.model);
            println!("  base URL       : {}", resolved.base_url);
            println!("  api key        : {}", if resolved.api_key.is_some() { "set" } else { "MISSING" });
            for warning in &resolved.warnings {
                println!("  warning        : {warning}");
            }
            let grants = store.active_grants(&project.id);
            println!("  permissions    : {} granted", grants.len());
            for grant in grants {
                println!(
                    "    - {:<10} {:<24} -> {}",
                    grant.access.label(),
                    truncate(&grant.label, 24),
                    grant.container_path
                );
            }
            Ok(())
        }
        Some("remove") | Some("rm") => {
            let project = resolve_project(&store, args.get(1))?.clone();
            store.delete_project(&project.id)?;
            println!("removed '{}'. Its session volume {} was left in place.", project.name, project.state_volume());
            Ok(())
        }
        Some(other) => Err(SandboxError::Other(anyhow::anyhow!("unknown project subcommand '{other}'"))),
    }
}

fn truncate(value: &str, width: usize) -> String {
    if value.chars().count() <= width {
        return value.to_string();
    }
    let kept: String = value.chars().take(width.saturating_sub(1)).collect();
    format!("{kept}…")
}

fn resolve_project<'a>(store: &'a Store, needle: Option<&String>) -> Result<&'a Project> {
    let needle = needle.ok_or_else(|| SandboxError::Other(anyhow::anyhow!("a project name or id is required")))?;
    store
        .projects()
        .iter()
        .find(|p| &p.id == needle || &p.slug == needle || &p.name == needle)
        .ok_or_else(|| SandboxError::ProjectNotFound(needle.clone()))
}

/* ------------------------------------------------------------------------- */
/* grants                                                                    */
/* ------------------------------------------------------------------------- */

fn cmd_grants(data_dir: &Path, args: &[String]) -> Result<()> {
    let mut store = Store::load(data_dir.to_path_buf())?;
    let project = resolve_project(&store, args.first())?.clone();
    let sub = args.get(1).map(String::as_str);

    match sub {
        Some("add") => {
            let raw = args
                .get(2)
                .ok_or_else(|| SandboxError::Other(anyhow::anyhow!("usage: grants <project> add <directory>")))?;
            let access = if args.iter().any(|a| a == "--write" || a == "-w") {
                Access::ReadWrite
            } else {
                Access::ReadOnly
            };
            let label = flag_value(args, "--label").unwrap_or_default();
            let purpose = flag_value(args, "--purpose").unwrap_or_default();
            let grant = store.add_grant(&project.id, raw, access, &label, &purpose, GrantSource::User)?;
            println!(
                "granted {} access to {}\n  visible inside the sandbox at {}",
                grant.access.label(),
                grant.host_path,
                grant.container_path
            );
            println!();
            println!("This share takes effect the next time the sandbox container is created.");
            Ok(())
        }
        Some("rm") | Some("remove") => {
            let slug = args
                .get(2)
                .ok_or_else(|| SandboxError::Other(anyhow::anyhow!("usage: grants <project> rm <slug>")))?;
            let grants = store.grants(&project.id);
            let grant = grants
                .iter()
                .find(|g| &g.slug == slug || &g.id == slug)
                .ok_or_else(|| SandboxError::GrantNotFound(slug.clone()))?
                .clone();
            store.revoke_grant(&project.id, &grant.id)?;
            println!("revoked {} ({})", grant.label, grant.container_path);
            Ok(())
        }
        _ => {
            let grants = store.active_grants(&project.id);
            if grants.is_empty() {
                println!("'{}' has no shared directories beyond its workspace ({}).", project.name, project.root_dir);
                return Ok(());
            }
            println!("{:<24} {:<10} {:<24} {}", "LABEL", "ACCESS", "SANDBOX PATH", "HOST PATH");
            for grant in grants {
                println!(
                    "{:<24} {:<10} {:<24} {}",
                    truncate(&grant.label, 24),
                    grant.access.label(),
                    grant.container_path,
                    grant.host_path
                );
            }
            Ok(())
        }
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

/* ------------------------------------------------------------------------- */
/* plan                                                                     */
/* ------------------------------------------------------------------------- */

fn cmd_plan(data_dir: &Path, args: &[String]) -> Result<()> {
    let store = Store::load(data_dir.to_path_buf())?;
    let project = resolve_project(&store, args.first())?.clone();
    // `--offline` lets an operator review exactly what would run, and inspect
    // the generated configuration, on a machine where Docker is not running.
    let offline = args.iter().any(|a| a == "--offline");
    let plan = build_plan(&store, &project, false, offline)?;

    // Build the whole report first and emit it in one write, so a consumer that
    // closes early cannot leave half a plan on screen.
    let mut report = plan.describe();
    report.push_str("\nGenerated configuration lives in:\n");
    for path in [
        store.config_dir(&project.id).join("settings.json"),
        store.config_dir(&project.id).join("AGENTS.md"),
        store.state_dir(&project.id).join("sandbox.json"),
    ] {
        report.push_str(&format!("  {}\n", path.display()));
    }
    emit(&report);
    Ok(())
}

/// Print to stdout, tolerating a closed pipe.
///
/// `deepsandctl plan <project> | head` is an entirely reasonable thing to do,
/// and Rust's default `println!` behaviour is to panic when the reader goes
/// away. A CLI should just stop quietly.
fn emit(text: &str) {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = lock.write_all(text.as_bytes());
    let _ = lock.flush();
}

/// Assemble a plan for a project, writing the generated configuration first so
/// the mounts the plan names actually exist.
fn build_plan(store: &Store, project: &Project, resume: bool, offline: bool) -> Result<policy::RunPlan> {
    // Give a bare OS error a step to belong to. "Access is denied. (os error 5)" names nothing
    // an operator can act on, and the same error can come from creating a directory, writing
    // generated configuration or reading the image's digest.
    fn step<T>(what: &str, result: Result<T>) -> Result<T> {
        result.map_err(|err| SandboxError::Other(anyhow::anyhow!("could not {what}: {err}")))
    }

    // The image this project runs, computed the one way it is computed anywhere: the base
    // tag in settings is a stem, and the tools and the runtime revision are appended to it.
    // The probe, the profile check and the plan all have to name the same tag, or `plan`
    // reports on an image nothing runs.
    let project_settings = container_settings::settings_for_project_modes(store.settings(), project);
    let project_image = project_settings.image.clone();

    let (docker_status, docker) = if offline {
        (
            DockerStatus {
                available: true,
                client_version: "(offline review)".into(),
                server_version: "(offline review)".into(),
                operating_system: if cfg!(windows) { "Docker Desktop (assumed)" } else { "Linux (assumed)" }.into(),
                desktop: cfg!(windows) || cfg!(target_os = "macos"),
                idle_sleep: false,
                stopped: false,
                image_present: false,
                memory_mb: None,
                cpus: None,
                detail: "reviewed with --offline; nothing was started".into(),
            },
            None,
        )
    } else {
        let docker = Docker::locate()?;
        (docker.probe(&project_image), Some(docker))
    };

    step("create the project's directories", store.ensure_project_dirs(&project.id))?;
    let broker = Broker::new(store.data_dir(), &project.id);
    step("create the broker's directories", broker.ensure())?;

    let grants = store.active_grants(&project.id);
    let host = credentials::read_host_config();
    if let Some(err) = &host.error {
        eprintln!("warning: {err}");
    }
    let app_key = match secrets::load_app_api_key(store.data_dir()) {
        Ok(key) => key,
        Err(err) => {
            eprintln!("warning: {err}");
            None
        }
    };
    let resolved = credentials::resolve_with_app_key(
        project,
        store.settings(),
        &host,
        app_key.as_deref(),
    );

    let sandbox = container_settings::build_sandbox_snapshot(
        project,
        &grants,
        &project.network,
        broker.open_request_ids(),
        resolved.warnings.clone(),
        store.settings(),
    );
    let grants_snapshot = container_settings::build_grants_snapshot(project, &grants);

    // Zero means the bridge waits for the operator; the image patch removes the prompt
    // tools' 60 s MCP cap, so a PENDING fallback at 45 s is no longer wanted.
    let settings_json =
        container_settings::build_deepcode_settings(project, &grants, &resolved, store.settings(), 0);

    step(
        "write the generated configuration",
        container_settings::write_project_config(
            &store.config_dir(&project.id),
            &store.state_dir(&project.id),
            &settings_json,
            &container_settings::build_agents_md(project, &grants, &project.network, &resolved, store.settings()),
            &sandbox,
            &grants_snapshot,
            container_settings::operator_skill(project, store.settings()).as_deref(),
        ),
    )?;

    let seccomp = seccomp_path(store);
    // The daemon reads its profile from the host, so check that it is the profile the image
    // carries before anything starts. Refusing here is the point: a sandbox whose hardening
    // cannot be attributed to the image it runs is a sandbox nobody can audit (R3-A).
    if let (Some(profile), Some(docker)) = (seccomp.as_deref(), docker.as_ref()) {
        if docker_status.image_present {
            verify_profile_against_image(docker, project_image.as_str(), profile)?;
        }
    }
    // The model endpoint is not optional in any mode, so it is passed separately
    // from the project's own allowlist.
    let model_addrs: Vec<String> = deepsand_core::allowlist::endpoints_for_url(&resolved.base_url);
    let required_hosts: Vec<String> = deepsand_core::allowlist::host_from_url(&resolved.base_url)
        .into_iter()
        .collect();
    step(
        "build the docker run plan",
        policy::plan_run(&PlanInput {
            project,
            grants: &grants,
            app: &project_settings,
            docker_status: &docker_status,
            data_dir: store.data_dir(),
            guards: store.guards(),
            seccomp_host_path: seccomp.as_deref(),
            proxy: None,
            network_gateway: None,
            required_hosts: &required_hosts,
            secrets_env_file: None,
            model_endpoints: &model_addrs,
            // 0 waits for the operator; the image patch removes the prompt tools' MCP cap.
            mcp_wait_ms: 0,
            resume,
            owner_pid: std::process::id(),
        }),
    )
}

/// Locate the hardened seccomp profile, if this installation has one.
///
/// Shares the core resolver, so this agrees with the desktop app about which runtime tree
/// the profile comes from rather than searching a set of places of its own.
fn seccomp_path(store: &Store) -> Option<PathBuf> {
    deepsand_core::seccomp::profile_path(matches!(
        store.settings().security.seccomp,
        SeccompProfile::Hardened
    ))
}

/// Check the profile being applied against the digest the image carries (R3-A).
///
/// Fails closed: a missing digest file, a malformed one and a mismatch are all refusals,
/// because "I could not check" must not be usable as "the check passed".
fn verify_profile_against_image(docker: &Docker, image: &str, profile: &Path) -> Result<()> {
    let in_image = docker.read_file_from_image(image, deepsand_core::seccomp::IMAGE_DIGEST_PATH)?;
    let digest = deepsand_core::seccomp::verify(profile, &in_image)?;
    println!(
        "seccomp        : {} (sha256 {}...)",
        profile.display(),
        &digest[..12.min(digest.len())]
    );
    Ok(())
}

/* ------------------------------------------------------------------------- */
/* run                                                                      */
/* ------------------------------------------------------------------------- */

fn cmd_run(data_dir: &Path, args: &[String]) -> Result<()> {
    let store = Store::load(data_dir.to_path_buf())?;
    let project = resolve_project(&store, args.first())?.clone();

    let policy = match flag_value(args, "--approve").as_deref() {
        Some("read") => ApprovePolicy::GrantRead,
        Some("write") => ApprovePolicy::GrantWrite,
        _ => ApprovePolicy::Deny,
    };

    let docker = Docker::locate()?;
    docker.volume_create(&project.state_volume())?;

    let resume_requested = args.iter().any(|a| a == "--resume");
    let resume = resume_requested
        && docker.volume_has_session_index(&project.state_volume(), &store.settings().image);
    if resume_requested && !resume {
        eprintln!("note: --resume was requested but no previous session exists; starting fresh.");
    }

    let plan = build_plan(&store, &project, resume, false)?;
    for warning in &plan.warnings {
        eprintln!("warning: {warning}");
    }

    eprintln!("starting {} ({})", project.name, project.container_name());
    eprintln!("workspace {} -> {}", project.root_dir, Project::workspace_mount());

    // The broker loop runs beside the container, exactly as the GUI's does.
    let broker_store_dir = store.data_dir().to_path_buf();
    let broker_project = project.clone();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        broker_loop(broker_store_dir, broker_project, policy, stop_rx, false);
    });

    let (output_tx, output_rx) = mpsc::channel::<Vec<u8>>();
    let (exit_tx, exit_rx) = mpsc::channel::<i32>();

    let session = Session::spawn(
        SessionOptions {
            program: docker.program().to_path_buf(),
            args: plan.args.clone(),
            cwd: PathBuf::from(&project.root_dir),
            env: vec![],
            rows: 40,
            cols: 120,
        },
        move |chunk| {
            let _ = output_tx.send(chunk.to_vec());
        },
        move |code| {
            let _ = exit_tx.send(code);
        },
    )?;

    // Stream the sandbox's output until it exits.
    //
    // This used to break out of the loop on the first poll timeout, so `run`
    // returned after ~50 ms having printed nothing. A poll timeout means "no
    // output yet", not "the session is over" — only the exit channel firing, or
    // the output channel closing, means that.
    let mut stdout = std::io::stdout();
    let mut exit_code: Option<i32> = None;
    loop {
        match output_rx.recv_timeout(Duration::from_millis(50)) {
            Ok(chunk) => {
                let _ = stdout.write_all(&chunk);
                let _ = stdout.flush();
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // The PTY closed and every writer is gone, so the sandbox stopped.
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if let Ok(code) = exit_rx.try_recv() {
            exit_code = Some(code);
            // Drain whatever the container printed on its way out.
            while let Ok(chunk) = output_rx.try_recv() {
                let _ = stdout.write_all(&chunk);
            }
            let _ = stdout.flush();
            break;
        }
    }

    let code = exit_code.or_else(|| exit_rx.try_recv().ok()).unwrap_or(-1);
    let _ = stop_tx.send(());
    eprintln!("[deepsand] sandbox exited with code {code}");
    if code != 0 {
        eprintln!("[deepsand] command: {}", session.command_line());
    }
    Ok(())
}

/* ------------------------------------------------------------------------- */
/* watch                                                                    */
/* ------------------------------------------------------------------------- */

fn cmd_watch(data_dir: &Path, args: &[String]) -> Result<()> {
    let store = Store::load(data_dir.to_path_buf())?;
    let project = resolve_project(&store, args.first())?.clone();
    println!(
        "watching for permission requests from '{}' (project {}). Ctrl+C to stop.",
        project.name, project.id
    );
    let (_stop_tx, stop_rx) = mpsc::channel::<()>();
    broker_loop(store.data_dir().to_path_buf(), project, ApprovePolicy::Deny, stop_rx, true);
    Ok(())
}

/// The headless equivalent of the GUI's broker: surface requests, get a
/// decision, write the answer, record the grant.
fn broker_loop(
    data_dir: PathBuf,
    project: Project,
    policy: ApprovePolicy,
    stop: mpsc::Receiver<()>,
    interactive: bool,
) {
    let mut store = match Store::load(data_dir) {
        Ok(store) => store,
        Err(err) => {
            eprintln!("[broker] cannot open the Deepsand store: {err}");
            return;
        }
    };
    let broker = Broker::new(store.data_dir(), &project.id);
    if let Err(err) = broker.ensure() {
        eprintln!("[broker] cannot prepare the spool: {err}");
        return;
    }

    loop {
        if stop.try_recv().is_ok() {
            return;
        }

        let (requests, rejected) = broker.scan_detailed();
        for bad in rejected {
            eprintln!("[broker] ignored {}: {}", bad.file, bad.reason);
        }

        for request in requests {
            eprintln!(
                "\n[broker] DeepCode is asking for: {}\n         purpose: {}\n         asks for: {} access\n         id: {}",
                request.description(),
                request.purpose().unwrap_or_else(|| "(none given)".into()),
                request.requested_access().label(),
                request.id
            );

            let decision = if interactive {
                prompt_decision(&request)
            } else {
                match policy {
                    ApprovePolicy::Deny => Decision::Deny("the headless broker denies by default".into()),
                    ApprovePolicy::GrantRead => Decision::Allow(request.requested_access(), None),
                    ApprovePolicy::GrantWrite => Decision::Allow(Access::ReadWrite, None),
                }
            };

            match decision {
                Decision::Deny(reason) => {
                    let _ = broker.answer(&PermissionResponse::deny(&request.id, &reason));
                    store.append_audit(&project.id, &format!("DENY  {} ({})", request.description(), reason));
                    eprintln!("[broker] denied.");
                }
                Decision::Allow(access, chosen_path) => {
                    let host_path = chosen_path.or_else(|| request.claimed_host_path().map(str::to_string));
                    let Some(host_path) = host_path else {
                        let _ =
                            broker.answer(&PermissionResponse::deny(&request.id, "no directory was provided"));
                        eprintln!("[broker] denied: no directory was named and none was chosen.");
                        continue;
                    };

                    match store.add_grant(
                        &project.id,
                        &host_path,
                        access,
                        "",
                        request.purpose().as_deref().unwrap_or_default(),
                        GrantSource::Request,
                    ) {
                        Ok(grant) => {
                            let _ = broker.answer(&PermissionResponse::allow(
                                &request.id,
                                "",
                                Some(GrantSpec {
                                    host_path: grant.host_path.clone(),
                                    container_path: grant.container_path.clone(),
                                    access: grant.access,
                                }),
                                true,
                            ));
                            store.append_audit(
                                &project.id,
                                &format!(
                                    "ALLOW {} {} -> {} ({})",
                                    grant.access.label(),
                                    grant.host_path,
                                    grant.container_path,
                                    request.description()
                                ),
                            );
                            eprintln!(
                                "[broker] granted {} -> {}. Restart the sandbox to attach it.",
                                grant.host_path, grant.container_path
                            );
                        }
                        Err(err) => {
                            let message = format!("{err}");
                            let _ = broker.answer(&PermissionResponse::deny(&request.id, &message));
                            store.append_audit(
                                &project.id,
                                &format!("DENY  {} (refused by policy: {message})", request.description()),
                            );
                            eprintln!("[broker] refused: {message}");
                        }
                    }
                }
            }
            broker.clear_request(&request.id);
        }

        std::thread::sleep(Duration::from_millis(400));
    }
}

enum Decision {
    Allow(Access, Option<String>),
    Deny(String),
}

fn prompt_decision(request: &PermissionRequest) -> Decision {
    println!();
    println!("  [a] allow read-only   [w] allow read-write   [c] choose a folder   [d] deny");
    print!("  decision [d]: ");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_err() {
        return Decision::Deny("no answer was read".into());
    }
    match line.trim().to_ascii_lowercase().as_str() {
        "a" => Decision::Allow(Access::ReadOnly, None),
        "w" => Decision::Allow(Access::ReadWrite, None),
        "c" => {
            print!("  path on this machine: ");
            let _ = std::io::stdout().flush();
            let mut path = String::new();
            if std::io::stdin().read_line(&mut path).is_err() {
                return Decision::Deny("no path was read".into());
            }
            let trimmed = path.trim().to_string();
            if trimmed.is_empty() {
                Decision::Deny("no path was given".into())
            } else {
                Decision::Allow(request.requested_access(), Some(trimmed))
            }
        }
        _ => Decision::Deny("the operator denied this request".into()),
    }
}

/* ------------------------------------------------------------------------- */
/* requests / network                                                        */
/* ------------------------------------------------------------------------- */

fn cmd_requests(data_dir: &Path, args: &[String]) -> Result<()> {
    let store = Store::load(data_dir.to_path_buf())?;
    let project = resolve_project(&store, args.first())?.clone();
    let broker = Broker::new(store.data_dir(), &project.id);
    let (requests, rejected) = broker.scan_detailed();

    if requests.is_empty() {
        println!("no requests are waiting for a decision.");
    }
    for request in &requests {
        println!("{}", request.id);
        println!("  kind     : {}", request.kind.as_str());
        println!("  wants    : {}", request.description());
        println!("  access   : {}", request.requested_access().label());
        println!("  purpose  : {}", request.purpose().unwrap_or_else(|| "(none)".into()));
        println!("  received : {}", request.created_at);
    }
    for bad in rejected {
        println!("ignored {}: {}", bad.file, bad.reason);
    }

    println!();
    println!("recent decisions:");
    for line in store.read_audit(&project.id, 10) {
        println!("  {line}");
    }
    Ok(())
}

fn cmd_network(data_dir: &Path, args: &[String]) -> Result<()> {
    let mut store = Store::load(data_dir.to_path_buf())?;
    let project = resolve_project(&store, args.first())?.clone();

    match args.get(1).map(String::as_str) {
        None => {
            println!("'{}' egress policy: {}", project.name, project.network.mode_str());
            match &project.network {
                NetworkPolicy::None => println!("  the container gets no interfaces beyond loopback"),
                NetworkPolicy::Internet => {
                    println!("  public internet reachable; host, LAN, link-local and cloud metadata blocked")
                }
                NetworkPolicy::Allowlisted { allow } => {
                    println!("  only DNS and the Deepsand allowlist proxy are reachable");
                    for host in allow {
                        println!("    - {host}");
                    }
                }
                NetworkPolicy::Full => println!("  unrestricted egress, including the host machine"),
            }
            Ok(())
        }
        Some(mode) => {
            let parsed = match mode {
                "none" => NetworkPolicy::None,
                "internet" => NetworkPolicy::Internet,
                "full" => NetworkPolicy::Full,
                "restricted" | "allowlisted" => NetworkPolicy::Allowlisted {
                    allow: store.settings().egress_allowlist.clone(),
                },
                other => {
                    return Err(SandboxError::Other(anyhow::anyhow!(
                        "unknown network mode '{other}'; expected none, internet, allowlisted or full"
                    )))
                }
            };
            let project_mut = store.project_mut(&project.id)?;
            project_mut.network = parsed;
            store.save()?;
            println!("'{}' egress policy is now {}", project.name, mode);
            Ok(())
        }
    }
}

/* ------------------------------------------------------------------------- */
/* images                                                                    */
/* ------------------------------------------------------------------------- */

/// List the runtime images, or remove the ones nothing would run.
///
/// The decision itself is in [`deepsand_core::image_gc`], shared with the app's startup sweep,
/// so what a reviewer sees here is exactly what the app does on launch.
fn cmd_images(data_dir: &Path, args: &[String]) -> Result<()> {
    let prune = args.iter().any(|arg| arg == "--prune");
    let store = Store::load(data_dir.to_path_buf())?;
    let docker = Docker::locate()?;
    let stem = store.settings().image.clone();
    let wanted = deepsand_core::image_gc::tags_in_use(store.settings(), store.projects());
    let grace = deepsand_core::image_gc::IMAGE_GRACE_MS;

    if prune {
        let report = docker.prune_images(&stem, &wanted, grace)?;
        for reference in &report.removed {
            println!("removed        {reference}");
        }
        for reference in &report.failed {
            println!("not removed    {reference} (Docker refused; a container may use it)");
        }
        println!(
            "\n{} removed, {} kept, {} refused",
            report.removed.len(),
            report.kept(),
            report.failed.len()
        );
        return Ok(());
    }

    let used = docker.images_in_use()?;
    let images = docker.image_inventory(&stem)?;
    let decisions =
        deepsand_core::image_gc::plan(&images, &stem, &wanted, &used, deepsand_core::now_ms(), grace);
    if decisions.is_empty() {
        println!("no images");
        return Ok(());
    }

    println!("stem: {stem}");
    for tag in &wanted {
        println!("a project would run: {tag}");
    }
    println!();
    let now = deepsand_core::now_ms();
    for decision in &decisions {
        let (verdict, reason) = match &decision.action {
            deepsand_core::image_gc::Action::Remove => ("would remove".to_string(), String::new()),
            deepsand_core::image_gc::Action::Keep(keep) => {
                ("keep".to_string(), format!(" ({})", keep.code()))
            }
        };
        println!(
            "{:<13} {:>8} {:>5}  {}{}",
            verdict,
            decision.size,
            human_age(now, decision_reference_age(&images, decision)),
            decision.reference,
            reason
        );
    }
    if decisions.iter().any(|decision| decision.is_removal()) {
        println!("\nrun `deepsandctl images --prune` to remove what is marked \"would remove\"");
    } else {
        println!("\nnothing to remove");
    }
    Ok(())
}

/* ------------------------------------------------------------------------- */
/* docker-shares                                                             */
/* ------------------------------------------------------------------------- */

/// List Docker Desktop's host file-sharing allowlist, or remove entries whose paths no longer
/// exist.
///
/// The settings file belongs to Docker Desktop, so a prune stops Docker Desktop first, writes a
/// timestamped backup, removes only missing paths, and starts it again. Existing shares are never
/// removed: a path that still exists is somebody's project or grant.
fn cmd_docker_shares(args: &[String]) -> Result<()> {
    let prune = args.iter().any(|arg| arg == "--prune");
    let report = docker_shares::read()?;

    println!("settings  : {}", report.settings_path.display());
    println!("configured: {}", report.configured_count());
    println!("existing  : {}", report.existing_count());
    println!("missing   : {}", report.missing_count());

    if report.missing_count() == 0 {
        println!("\nnothing to prune");
        return Ok(());
    }

    println!("\nmissing entries:");
    for share in report.missing() {
        println!("  {}", share.configured);
    }

    if !prune {
        println!("\nrun `deepsandctl docker-shares --prune` to remove the missing entries");
        return Ok(());
    }

    let docker = Docker::locate()?;
    println!("\npruning stale Docker Desktop shares...");
    let outcome = docker_shares::prune_with_desktop(&docker)?;
    if let Some(outcome) = &outcome {
        println!("backup : {}", outcome.backup.display());
        println!("removed: {} missing entries", outcome.removed.len());
        println!("kept   : {} entries", outcome.kept);
    }

    match outcome {
        Some(outcome) => println!(
            "\npruned {} missing Docker Desktop shares",
            outcome.removed.len()
        ),
        None => println!("\nnothing to prune"),
    }
    Ok(())
}

fn decision_reference_age(
    images: &[deepsand_core::image_gc::ImageEntry],
    decision: &deepsand_core::image_gc::Decision,
) -> Option<i64> {
    images
        .iter()
        .find(|image| image.id == decision.id)
        .and_then(|image| image.created_ms)
}

/// A coarse age for a listing: minutes, hours or days. An image Docker could not date is "?".
fn human_age(now_ms: i64, created_ms: Option<i64>) -> String {
    match created_ms {
        None => "?".to_string(),
        Some(created) => {
            let minutes = now_ms.saturating_sub(created).max(0) / 60_000;
            if minutes < 60 {
                format!("{minutes}m")
            } else if minutes < 60 * 24 {
                format!("{}h", minutes / 60)
            } else {
                format!("{}d", minutes / (60 * 24))
            }
        }
    }
}

/* ------------------------------------------------------------------------- */
/* helpers used by tests                                                     */
/* ------------------------------------------------------------------------- */

/// Convenience for reviewers: print the mounts a plan would create, grouped.
pub fn summarise_mounts(plan: &policy::RunPlan) -> String {
    let mut out = String::new();
    for kind in [
        MountKind::Workspace,
        MountKind::Grant,
        MountKind::Requests,
        MountKind::Responses,
        MountKind::State,
        MountKind::Config,
        MountKind::HomeVolume,
    ] {
        let count = plan.mounts.iter().filter(|m| m.kind == kind).count();
        out.push_str(&format!("  {kind:?}: {count}\n"));
    }
    out
}

/// Report whether a path may be shared. Used by `--check` style invocations.
pub fn check_path(data_dir: &Path, candidate: &str) -> Result<()> {
    let store = Store::load(data_dir.to_path_buf())?;
    let resolved = paths::canonical_existing_dir(candidate)?;
    paths::guard_mountable(&resolved, store.guards())?;
    println!("{} is allowed to be shared", resolved.display());
    Ok(())
}
