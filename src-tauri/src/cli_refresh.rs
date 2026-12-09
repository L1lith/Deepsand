//! The DeepCode CLI this release runs.
//!
//! The CLI lives in the image, and the sandbox cannot update it: the rootfs is read-only and the
//! update it offers from inside the terminal is an npm install it is not allowed to perform. So
//! the only moment a CLI can be installed is while the image is being (re)built.
//!
//! Since the release pin, the version is fixed: `runtime/deepcode-version.txt` is embedded in the
//! app and is the only version a build or a start will use. Three rules follow:
//!
//! * **A Run never asks the registry.** [`pinned_version`] answers from the embedded file. An
//!   image built with a different pin is rebuilt once, before the sandbox starts.
//! * **A missing pin is an error.** There is no fallback to `latest`; that is the behaviour the
//!   pin replaced, and silently resuming it would restore the incompatibility.
//! * **The comparison is against the image's own label**, not against the settings that asked for
//!   the build. Those can have changed since, and a label is what the image actually carries.

use std::path::Path;
use std::time::{Duration, Instant};

use deepsand_core::cli;
use deepsand_core::docker::{builds_in_flight, Docker};
use tauri::Emitter as _;

use crate::state::AppState;

/// How long a rebuild is waited for before the start goes ahead on the old image.
///
/// One layer, with npm's cache mount behind it: seconds normally, a couple of minutes on a slow
/// line. The ceiling exists so a build that stopped answering cannot hold a Run hostage -- past
/// it the sandbox starts on the image it has.
const REFRESH_DEADLINE: Duration = Duration::from_secs(10 * 60);

/// What a refresh attempt came to.
pub enum Refresh {
    /// The image now carries the version that was asked for.
    Done,
    /// The rebuild did not leave the image at that version; the reason is for the log.
    Failed(String),
    /// A newer start or a stop took over while this one was waiting.
    Superseded,
}

/// The DeepCode CLI version this release was built against.
///
/// Embedded from `runtime/deepcode-version.txt` at compile time. `None` means the checkout's pin
/// is missing or names a channel; the build path refuses that rather than asking npm.
pub fn pinned_version() -> Option<String> {
    cli::pinned_version()
}

/// Whether `image` needs rebuilding for `version`, and what it says it has.
///
/// The second part of the answer is for the message: "from an older build" when the label is
/// missing, which is a different sentence from "from 1.2.3".
///
/// `None` also answers for an image that has already been rebuilt and still cannot say which CLI
/// it carries. That is a label that is missing or not expanded, and rebuilding it again on every
/// single start would turn one broken string into a permanent minute-long delay.
pub fn outdated(
    docker: &Docker,
    image: &str,
    version: &str,
    data_dir: &Path,
) -> Option<Option<String>> {
    let installed = docker.image_label_within(image, cli::CLI_VERSION_LABEL, Docker::START_LEASH);
    if !cli::needs_refresh(installed.as_deref(), Some(version)) {
        return None;
    }
    if let Some(id) = docker.image_id_within(image, Docker::START_LEASH) {
        if cli::is_unverifiable(&cli::cache_dir(data_dir), &id) {
            tracing::warn!(
                image,
                "this image still does not report which DeepCode CLI it has; not rebuilding it again"
            );
            return None;
        }
    }
    Some(installed)
}

/// Rebuild `image` for `version` and wait for that rebuild -- not for the tag to exist.
///
/// Waiting on `image_present` would be useless here: the tag already exists (it is the old
/// image), so the answer is "yes" from the first moment and the start would race the build.
/// `builds_in_flight` is the honest question, and it is what the build itself registers.
pub async fn refresh(
    app: &tauri::AppHandle,
    state: &AppState,
    docker: &Docker,
    project_id: &str,
    image: &str,
    version: &str,
    data_dir: &Path,
    attempt: u64,
    stop_before: u64,
) -> Refresh {
    // The id before the build: comparing it afterwards is how "the build produced a new image"
    // is told apart from "the build failed and the old image is still here". Only the first of
    // those means the image genuinely cannot report its version.
    let before = docker.image_id_within(image, Docker::START_LEASH);
    if let Err(err) = crate::commands::build_runtime_image_impl(
        app,
        state,
        Some(project_id.to_string()),
        None,
        false,
        Some(version.to_string()),
    ) {
        // A synchronous failure means no build thread was started, so no `BUILD_DONE` will
        // arrive. The window opened its build panel on the "Updating the CLI" line above, and a
        // panel with nothing left to close it stays open for the rest of the session -- say so
        // here, the same way the first-build path does. A build that is already running is a
        // different case: its own `BUILD_DONE` is the one that reports the outcome.
        let still_building = state
            .building
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains(image);
        if !still_building {
            let _ = app.emit(
                crate::state::events::BUILD_DONE,
                serde_json::json!({ "ok": false, "detail": err.clone() }),
            );
        }
        return Refresh::Failed(err);
    }

    let deadline = Instant::now() + REFRESH_DEADLINE;
    loop {
        if state.start_epoch(project_id) != attempt || state.stop_epoch(project_id) != stop_before {
            return Refresh::Superseded;
        }
        if !builds_in_flight().iter().any(|tag| tag == image) {
            break;
        }
        if Instant::now() >= deadline {
            return Refresh::Failed(format!(
                "the build of {image} was still running after {} minutes, so the sandbox was \
                 started on the CLI it already had",
                REFRESH_DEADLINE.as_secs() / 60
            ));
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }

    match outdated(docker, image, version, data_dir) {
        None => Refresh::Done,
        Some(installed) => {
            // If the tag moved, the build did happen and the new image still will not say what it
            // has. Record that against this image id so the next start does not rebuild the same
            // thing again -- one broken label must not cost a build per Run for ever.
            //
            // If it did not move, the build did not produce an image at all (it failed, or was
            // stopped). Saying "the image was rebuilt" there is how a failed patch read as a
            // working rebuild with a stale CLI, which sent the operator looking in the wrong
            // place.
            let after = docker.image_id_within(image, Docker::START_LEASH);
            let rebuilt = after != before;
            if rebuilt {
                if let Some(id) = &after {
                    cli::mark_unverifiable(&cli::cache_dir(data_dir), id);
                }
            }
            let holds = installed.unwrap_or_else(|| "unknown".to_string());
            Refresh::Failed(if rebuilt {
                format!("the image was rebuilt but its CLI is still {holds}, not {version}")
            } else {
                format!(
                    "rebuilding {image} for DeepCode {version} did not produce a new image (it \
                     still carries {holds}), so the sandbox was started on the CLI it already had"
                )
            })
        }
    }
}
