//! Validation for the agent's presentation requests.
//!
//! The contained model may want to show a page, an image, or a small set of choices. It may
//! not put content into the privileged Deepsand webview: this module is the host's narrow gate
//! between the two. Everything here treats the request as hostile input.
//!
//! # The rules
//!
//! * **No scripts.** The preview document is sanitised and is rendered inside an iframe with
//!   an empty `sandbox` attribute and a `default-src 'none'` CSP. JavaScript would be blocked
//!   twice over even if a sanitiser bug let an element through.
//! * **No network.** Only `data:` images are permitted. Links, forms, frames, objects,
//!   stylesheets from remote origins and every other resource are removed or blocked by CSP.
//! * **No host filesystem.** An image names a path *inside the sandbox*; this module resolves
//!   it against the project root or a grant, canonicalises it, and refuses anything outside.
//! * **No grants.** A presentation answer is data for the agent. It is never a permission
//!   approval, and an action id cannot be turned into one.
//!
//! The frontend still has to render safely — the document is put in a sandboxed iframe, not
//! into the application DOM — but the expensive decisions are here so both halves cannot
//! drift apart.

use crate::model::PresentationAction;
use crate::paths;
use base64::Engine as _;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Largest markup the model may submit. A preview is a message, not a website build.
pub const MAX_HTML_BYTES: usize = 48 * 1024;
pub const MAX_TITLE_CHARS: usize = 120;
/// The combined budget for `actions` and `questions`. One answer map is built from both,
/// so two separate limits would let the values outgrow `MAX_VALUES`.
pub const MAX_ACTIONS: usize = 16;
pub const MAX_ACTION_ID_CHARS: usize = 32;
pub const MAX_ACTION_LABEL_CHARS: usize = 120;
pub const MAX_PLACEHOLDER_CHARS: usize = 120;
pub const MAX_VALUES: usize = 16;
pub const MAX_VALUE_CHARS: usize = 4000;
pub const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;
/// A carousel is a short visual comparison, not an image library.
pub const MAX_IMAGE_SLIDES: usize = 12;
/// The raw-byte budget for one carousel. Data-URL encoding adds roughly a third.
pub const MAX_IMAGE_TOTAL_BYTES: u64 = 24 * 1024 * 1024;
pub const MAX_IMAGE_PATH_CHARS: usize = 1024;
/// How many attachments one image or file field may return. The operator can drop a few
/// screenshots or documents; a form field is not an upload queue.
pub const MAX_ATTACHMENT_FIELD_PATHS: usize = 12;

/// A validated HTML presentation, ready to be put in the host's presentation panel.
#[derive(Debug, Clone)]
pub struct HtmlPresentation {
    pub title: String,
    /// The complete `srcdoc` document, with the host's CSP and base styles.
    pub document: String,
    pub actions: Vec<PresentationAction>,
}

/// One slide in an image presentation. A single image is a one-slide carousel.
#[derive(Debug, Clone)]
pub struct ImageSlide {
    pub data_url: String,
    pub alt: String,
    pub caption: String,
}

/// A validated image presentation, ready to be shown as data URLs.
#[derive(Debug, Clone)]
pub struct ImagePresentation {
    pub title: String,
    pub slides: Vec<ImageSlide>,
    pub actions: Vec<PresentationAction>,
    /// Optional task id whose host-owned decision buttons appear under the image. Only the
    /// host validates the task and updates its state; the agent supplies only this id.
    pub task_review: Option<String>,
}

pub fn parse_html_args(args: &serde_json::Value) -> Result<HtmlPresentation, String> {
    reject_nul(args, "html request")?;
    if args.get("task_review").is_some_and(|value| !value.is_null()) {
        return Err("task_review is only available on deepsand_show_image.".to_string());
    }
    let html = args
        .get("html")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "html is required.".to_string())?;
    if html.len() > MAX_HTML_BYTES {
        return Err(format!(
            "html is {} bytes, which is larger than the {MAX_HTML_BYTES} byte limit.",
            html.len()
        ));
    }
    let title = text(args, "title", MAX_TITLE_CHARS).unwrap_or_else(|| "Preview".to_string());
    let actions = parse_controls(args)?;
    let body = sanitize_html(html);
    if body.trim().is_empty() {
        return Err("html has no renderable content after sanitising.".to_string());
    }
    Ok(HtmlPresentation {
        title,
        document: document(&body),
        actions,
    })
}

pub fn parse_image_args(
    args: &serde_json::Value,
    project_root: &Path,
    grants: &[crate::model::Grant],
) -> Result<ImagePresentation, String> {
    reject_nul(args, "image request")?;
    let actions = parse_controls(args)?;
    let task_review = parse_task_review_arg(args)?;
    if task_review.is_some()
        && actions
            .iter()
            .any(|action| action.kind == crate::model::PresentationActionKind::Button)
    {
        return Err(
            "task_review owns the decision buttons; use `questions` for feedback instead of \
             adding button actions."
                .to_string(),
        );
    }
    let mut total_bytes = 0u64;
    let mut slides = Vec::new();

    if let Some(value) = args.get("images") {
        if args
            .get("path")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .is_some_and(|path| !path.is_empty())
        {
            return Err("use either path or images, not both.".to_string());
        }
        let items = value
            .as_array()
            .ok_or_else(|| "images must be an array.".to_string())?;
        if items.is_empty() {
            return Err("images must contain at least one image.".to_string());
        }
        if items.len() > MAX_IMAGE_SLIDES {
            return Err(format!(
                "at most {MAX_IMAGE_SLIDES} images can be shown in one carousel."
            ));
        }
        for (index, item) in items.iter().enumerate() {
            let (path, alt, caption) = match item {
                serde_json::Value::String(path) => (path.as_str(), None, None),
                serde_json::Value::Object(_) => {
                    let path = item
                        .get("path")
                        .and_then(|value| value.as_str())
                        .map(str::trim)
                        .filter(|path| !path.is_empty())
                        .ok_or_else(|| "each image object needs a path.".to_string())?;
                    (
                        path,
                        text(item, "alt", MAX_TITLE_CHARS),
                        text(item, "caption", MAX_TITLE_CHARS),
                    )
                }
                _ => {
                    return Err(
                        "each image must be a path string or an object with a path.".to_string(),
                    )
                }
            };
            let slide = load_image_slide(
                path,
                alt,
                caption,
                project_root,
                grants,
                &mut total_bytes,
            )
            .map_err(|err| format!("image {}: {err}", index + 1))?;
            slides.push(slide);
        }
        let title = text(args, "title", MAX_TITLE_CHARS)
            .unwrap_or_else(|| "Images from the sandbox".to_string());
        return Ok(ImagePresentation {
            title,
            slides,
            actions,
            task_review,
        });
    }

    let path = args
        .get("path")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .ok_or_else(|| "path is required; it must be a path inside this sandbox.".to_string())?;
    let alt = text(args, "alt", MAX_TITLE_CHARS)
        .or_else(|| text(args, "caption", MAX_TITLE_CHARS))
        .unwrap_or_else(|| "Image from the sandbox".to_string());
    let caption = text(args, "caption", MAX_TITLE_CHARS).unwrap_or_default();
    let title = text(args, "title", MAX_TITLE_CHARS).unwrap_or_else(|| alt.clone());
    let slide = load_image_slide(
        &path,
        Some(alt.clone()),
        Some(caption),
        project_root,
        grants,
        &mut total_bytes,
    )?;
    slides.push(slide);
    Ok(ImagePresentation {
        title,
        slides,
        actions,
        task_review,
    })
}

/// Parse the optional `task_review` argument on an image presentation.
///
/// Only a `task_id` is accepted. Labels, colours, an outcome and any other field are
/// refused rather than ignored: the buttons and the task transition belong to the host.
fn parse_task_review_arg(args: &serde_json::Value) -> Result<Option<String>, String> {
    let Some(value) = args.get("task_review") else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let object = value
        .as_object()
        .ok_or_else(|| "task_review must be an object with a task_id.".to_string())?;
    for key in object.keys() {
        if key != "task_id" {
            return Err(format!(
                "task_review does not accept '{key}': Deepsand controls its labels, colours and \
                 outcome."
            ));
        }
    }
    let task_id = object
        .get("task_id")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| "task_review needs a task_id.".to_string())?;
    if !crate::tasks::is_safe_task_id(task_id) {
        return Err("task_review.task_id must name a task (task_...).".to_string());
    }
    Ok(Some(task_id.to_string()))
}

/// The task id an image request asks to review, if any. Used by the host when it validates
/// the operator's answer and updates the task.
pub fn task_review_id(args: &serde_json::Value) -> Result<Option<String>, String> {
    parse_task_review_arg(args)
}

/// Read, validate and encode one slide, keeping the carousel's total budget.
fn load_image_slide(
    path: &str,
    alt: Option<String>,
    caption: Option<String>,
    project_root: &Path,
    grants: &[crate::model::Grant],
    total_bytes: &mut u64,
) -> Result<ImageSlide, String> {
    if path.chars().count() > MAX_IMAGE_PATH_CHARS {
        return Err(format!(
            "path is longer than the {MAX_IMAGE_PATH_CHARS} character limit."
        ));
    }
    let file = resolve_sandbox_path(path, project_root, grants)?;
    let metadata = std::fs::metadata(&file)
        .map_err(|err| format!("the image could not be read: {err}"))?;
    if !metadata.is_file() {
        return Err("path is not a regular file.".to_string());
    }
    if metadata.len() == 0 {
        return Err("the image is empty.".to_string());
    }
    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "the image is {} bytes, which is larger than the {MAX_IMAGE_BYTES} byte limit.",
            metadata.len()
        ));
    }
    *total_bytes = total_bytes.saturating_add(metadata.len());
    if *total_bytes > MAX_IMAGE_TOTAL_BYTES {
        return Err(format!(
            "the carousel is larger than the {MAX_IMAGE_TOTAL_BYTES} byte total limit."
        ));
    }
    let bytes = std::fs::read(&file)
        .map_err(|err| format!("the image could not be read: {err}"))?;
    let mime = image_mime(&bytes)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    let caption = caption.unwrap_or_default();
    let alt = alt
        .or_else(|| (!caption.is_empty()).then(|| caption.clone()))
        .unwrap_or_else(|| "Image from the sandbox".to_string());
    Ok(ImageSlide {
        data_url: format!("data:{mime};base64,{encoded}"),
        alt,
        caption,
    })
}

fn reject_nul(value: &serde_json::Value, what: &str) -> Result<(), String> {
    let text = value.to_string();
    if text.contains('\u{0}') {
        return Err(format!("{what} contains a NUL byte."));
    }
    Ok(())
}

fn text(args: &serde_json::Value, key: &str, limit: usize) -> Option<String> {
    let value = args.get(key)?.as_str()?.trim();
    if value.is_empty() {
        return None;
    }
    Some(truncate_chars(value, limit))
}

fn truncate_chars(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}

/// Everything the agent asked the operator to do: buttons, text fields, and question forms.
///
/// `questions` is sugar for a series of text fields. It exists because "ask the operator a
/// few questions" is the common shape and should not require the model to remember that a
/// text field is encoded as an action with `kind: "text"`. Both lists share one id space and
/// one total budget, so a button and a question cannot claim the same key and an answer
/// cannot be ambiguous about which control produced it.
fn parse_controls(args: &serde_json::Value) -> Result<Vec<PresentationAction>, String> {
    let mut seen = HashSet::new();
    let mut actions = Vec::new();
    if let Some(value) = args.get("actions") {
        parse_action_list(value, &mut seen, &mut actions)?;
    }
    if let Some(value) = args.get("questions") {
        parse_question_list(value, &mut seen, &mut actions)?;
    }
    Ok(actions)
}

fn parse_action_list(
    value: &serde_json::Value,
    seen: &mut HashSet<String>,
    actions: &mut Vec<PresentationAction>,
) -> Result<(), String> {
    let items = value
        .as_array()
        .ok_or_else(|| "actions must be an array.".to_string())?;
    check_control_budget(actions.len(), items.len())?;

    for item in items {
        let id = item
            .get("id")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| "every action needs an id.".to_string())?;
        claim_action_id(id, seen)?;
        let label = item
            .get("label")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|label| !label.is_empty())
            .map(|label| truncate_chars(label, MAX_ACTION_LABEL_CHARS))
            .ok_or_else(|| format!("action '{id}' needs a label."))?;
        let kind = match item.get("kind").and_then(|value| value.as_str()) {
            None | Some("button") => crate::model::PresentationActionKind::Button,
            Some("text") => crate::model::PresentationActionKind::Text,
            Some("image") => crate::model::PresentationActionKind::Image,
            Some("file") => crate::model::PresentationActionKind::File,
            Some(other) => {
                return Err(format!(
                    "action '{id}' has kind '{other}'; only 'button', 'text', 'image' and 'file' are understood."
                ))
            }
        };
        actions.push(PresentationAction {
            id: id.to_string(),
            kind,
            label,
            placeholder: placeholder(item),
            multiline: multiline(item),
        });
    }
    Ok(())
}

/// A question is a text, image or file field; this shorthand never creates a button.
fn parse_question_list(
    value: &serde_json::Value,
    seen: &mut HashSet<String>,
    actions: &mut Vec<PresentationAction>,
) -> Result<(), String> {
    let items = value
        .as_array()
        .ok_or_else(|| "questions must be an array.".to_string())?;
    check_control_budget(actions.len(), items.len())?;

    for item in items {
        let id = item
            .get("id")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| "every question needs an id.".to_string())?;
        claim_action_id(id, seen)?;
        let kind = match item.get("kind").and_then(|value| value.as_str()) {
            None | Some("text") => crate::model::PresentationActionKind::Text,
            Some("image") => crate::model::PresentationActionKind::Image,
            Some("file") => crate::model::PresentationActionKind::File,
            Some(other) => {
                return Err(format!(
                    "question '{id}' has kind '{other}'; only 'text', 'image' and 'file' are understood."
                ))
            }
        };
        let label = item
            .get("label")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|label| !label.is_empty())
            .map(|label| truncate_chars(label, MAX_ACTION_LABEL_CHARS))
            .ok_or_else(|| format!("question '{id}' needs a label."))?;
        actions.push(PresentationAction {
            id: id.to_string(),
            kind,
            label,
            placeholder: placeholder(item),
            multiline: multiline(item),
        });
    }
    Ok(())
}

fn claim_action_id(id: &str, seen: &mut HashSet<String>) -> Result<(), String> {
    if !is_safe_action_id(id) {
        return Err(format!(
            "control id '{id}' must be 1-{MAX_ACTION_ID_CHARS} lowercase letters, digits, '-' or '_'."
        ));
    }
    if !seen.insert(id.to_string()) {
        return Err(format!("control id '{id}' is used more than once."));
    }
    Ok(())
}

fn check_control_budget(already: usize, adding: usize) -> Result<(), String> {
    if already + adding > MAX_ACTIONS {
        return Err(format!(
            "at most {MAX_ACTIONS} actions and questions are allowed together."
        ));
    }
    Ok(())
}

fn placeholder(item: &serde_json::Value) -> String {
    item.get("placeholder")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| truncate_chars(value, MAX_PLACEHOLDER_CHARS))
        .unwrap_or_default()
}

fn multiline(item: &serde_json::Value) -> bool {
    item.get("multiline")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn is_safe_action_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ACTION_ID_CHARS
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Validate the answer the operator's window sends back.
///
/// `status` is from a fixed set. A submitted answer must name an action from this request,
/// unless the request only had text fields, in which case the host's implicit `submit` is
/// allowed. A host task review replaces that choice with its own fixed outcome. Values are
/// only accepted for text actions, so a button click cannot smuggle a field the agent never
/// rendered.
pub fn validate_answer(
    request: &crate::model::PermissionRequest,
    status: &str,
    action_id: Option<&str>,
    image_index: Option<usize>,
    values: &std::collections::BTreeMap<String, String>,
) -> Result<crate::model::PresentationAnswer, String> {
    validate_answer_with_task_review(request, status, action_id, image_index, values, None)
}

/// Validate an answer including the host task-review outcome chosen by the operator.
///
/// The outcome is accepted only when the image request carries a `task_review` and the
/// answer is `submitted`; it must be `complete` or `not_complete`. An agent-supplied button
/// answer cannot stand in for it.
pub fn validate_answer_with_task_review(
    request: &crate::model::PermissionRequest,
    status: &str,
    action_id: Option<&str>,
    image_index: Option<usize>,
    values: &std::collections::BTreeMap<String, String>,
    task_review: Option<&str>,
) -> Result<crate::model::PresentationAnswer, String> {
    let status = status.trim().to_ascii_lowercase();
    if !matches!(status.as_str(), "submitted" | "closed" | "blocked") {
        return Err("the answer status is not one this window can send.".to_string());
    }
    if values.len() > MAX_VALUES {
        return Err(format!("at most {MAX_VALUES} values are allowed."));
    }

    let actions = match request.kind {
        crate::model::RequestKind::PresentHtml | crate::model::RequestKind::ShowImage => {
            parse_controls(&request.args)?
        }
        _ => return Err("this request is not a presentation.".to_string()),
    };
    let field_kinds: HashMap<&str, crate::model::PresentationActionKind> = actions
        .iter()
        .filter(|action| action.kind != crate::model::PresentationActionKind::Button)
        .map(|action| (action.id.as_str(), action.kind))
        .collect();
    let value_ids: HashSet<&str> = field_kinds.keys().copied().collect();
    let button_ids: HashSet<&str> = actions
        .iter()
        .filter(|action| action.kind == crate::model::PresentationActionKind::Button)
        .map(|action| action.id.as_str())
        .collect();

    let requested_review_task = match request.kind {
        crate::model::RequestKind::ShowImage => task_review_id(&request.args)?,
        _ => None,
    };
    let requested_review_outcome = task_review.map(str::trim).filter(|value| !value.is_empty());
    match (&requested_review_task, status.as_str()) {
        (Some(_), "submitted") => {
            let outcome = requested_review_outcome.ok_or_else(|| {
                "this task review needs the operator to choose complete or not complete."
                    .to_string()
            })?;
            if !matches!(outcome, "complete" | "not_complete") {
                return Err(
                    "the task review outcome must be 'complete' or 'not_complete'.".to_string()
                );
            }
            if action_id.map(str::trim).filter(|id| !id.is_empty()).is_some() {
                return Err("a task review answer cannot name an action.".to_string());
            }
        }
        (Some(_), _) => {
            if requested_review_outcome.is_some() {
                return Err(
                    "a task review outcome is only valid for a submitted answer.".to_string()
                );
            }
        }
        (None, _) => {
            if requested_review_outcome.is_some() {
                return Err("this presentation has no task review.".to_string());
            }
        }
    }

    let mut cleaned = std::collections::BTreeMap::new();
    for (key, value) in values {
        let Some(kind) = field_kinds.get(key.as_str()).copied() else {
            return Err(format!("'{key}' is not a field in this presentation."));
        };
        if value.chars().count() > MAX_VALUE_CHARS {
            return Err(format!("'{key}' is longer than the {MAX_VALUE_CHARS} character limit."));
        }
        let cleaned_value = match kind {
            crate::model::PresentationActionKind::Text => value.trim().to_string(),
            crate::model::PresentationActionKind::Image
            | crate::model::PresentationActionKind::File => {
                clean_attachment_value(&request.workspace, key, value)?
            }
            crate::model::PresentationActionKind::Button => unreachable!(),
        };
        cleaned.insert(key.clone(), cleaned_value);
    }

    let action_id = action_id.map(str::trim).filter(|id| !id.is_empty());
    if status == "submitted" && requested_review_outcome.is_none() {
        let chosen = match action_id {
            Some(id) => id,
            None if button_ids.is_empty() && !value_ids.is_empty() => "submit",
            None => return Err("a submitted presentation must name an action.".to_string()),
        };
        if chosen != "submit" && !button_ids.contains(chosen) {
            return Err(format!("'{chosen}' is not a button in this presentation."));
        }
    }

    let slide_count = match request.kind {
        crate::model::RequestKind::ShowImage => image_slide_count(&request.args),
        _ => None,
    };
    let (image_index, image_count) = match (request.kind, image_index) {
        (crate::model::RequestKind::ShowImage, Some(index)) => {
            if status != "submitted" {
                return Err("an image index is only valid for a submitted answer.".to_string());
            }
            let count = slide_count.ok_or_else(|| "this image presentation has no slides.".to_string())?;
            if index >= count {
                return Err(format!(
                    "image index {index} is outside the {count}-image carousel."
                ));
            }
            (Some(index), Some(count))
        }
        (crate::model::RequestKind::ShowImage, None) => (None, slide_count),
        (_, Some(_)) => return Err("an HTML presentation has no image index.".to_string()),
        _ => (None, None),
    };

    let task_review_answer = match (&requested_review_task, status.as_str()) {
        (Some(task_id), "submitted") => {
            Some(crate::model::PresentationTaskReviewAnswer {
                task_id: task_id.clone(),
                outcome: requested_review_outcome.unwrap_or("not_complete").to_string(),
            })
        }
        _ => None,
    };

    Ok(crate::model::PresentationAnswer {
        status,
        action_id: action_id.map(str::to_string),
        values: cleaned,
        image_index,
        image_count,
        task_review: task_review_answer,
    })
}

/// Clean one image- or file-field answer.
///
/// The operator's window gets these paths from `attachments`, which has already resolved and
/// copied the files. This is the host's second check: a window bug must not be able to turn an
/// attachment field into a way to hand the model a host path, a URL or a `..` escape. Existence
/// is not checked here because the request carries the sandbox's workspace path, not the host
/// root; the sandbox itself still enforces what it can read.
fn clean_attachment_value(workspace: &str, key: &str, value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    let workspace = workspace.trim_end_matches('/');
    let workspace = if workspace.is_empty() {
        "/workspace"
    } else {
        workspace
    };
    let mut paths = Vec::new();
    for path in value.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if paths.len() >= MAX_ATTACHMENT_FIELD_PATHS {
            return Err(format!(
                "'{key}' has more than {MAX_ATTACHMENT_FIELD_PATHS} attachment paths."
            ));
        }
        if path.chars().count() > MAX_IMAGE_PATH_CHARS {
            return Err(format!(
                "'{key}' contains a path longer than {MAX_IMAGE_PATH_CHARS} characters."
            ));
        }
        if path.contains('\0') || path.split('/').any(|part| part == "..") {
            return Err(format!("'{key}' contains an unsafe image path."));
        }
        let in_workspace = path.starts_with(&format!("{workspace}/"));
        let in_grant = path.starts_with("/grants/");
        // The host's own attachment directories: the disposable /tmp incoming folder and the
        // disk-backed attachments folder in the session volume. Both are where `attach_paths`
        // and `attach_bytes` put a file the operator picked or dropped. Omitting the second
        // made an uploaded image or file pass the copy and then fail the form with "not inside
        // the workspace, a grant or its incoming folder".
        let incoming = crate::attachments::is_attachment_path(path);
        if !in_workspace && !in_grant && !incoming {
            return Err(format!(
                "'{key}' names '{path}', which is not inside this sandbox's workspace, a grant or its incoming folder."
            ));
        }
        paths.push(path.to_string());
    }
    Ok(paths.join("\n"))
}

/// The number of images a request declared, without reading any of them.
fn image_slide_count(args: &serde_json::Value) -> Option<usize> {
    if let Some(items) = args.get("images").and_then(|value| value.as_array()) {
        if !items.is_empty() {
            return Some(items.len());
        }
    }
    if args
        .get("path")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .is_some_and(|path| !path.is_empty())
    {
        return Some(1);
    }
    None
}

/// Strip everything a static preview must not contain.
///
/// The allowlist is intentionally small and semantic. No `a`, `form`, `input`, `button`,
/// `iframe`, `object`, `embed`, `link`, `meta` or `base`; no event attributes; no external
/// URL scheme. `<style>` is allowed because a preview without layout is not a preview, and
/// the document's CSP stops it loading anything.
pub fn sanitize_html(input: &str) -> String {
    let tags: HashSet<&'static str> = HashSet::from([
        "abbr", "article", "aside", "b", "blockquote", "br", "caption", "center", "cite",
        "code", "col", "colgroup", "dd", "del", "details", "dfn", "div", "dl", "dt", "em",
        "figcaption", "figure", "footer", "h1", "h2", "h3", "h4", "h5", "h6", "header",
        "hgroup", "hr", "i", "img", "ins", "kbd", "li", "main", "mark", "nav", "ol", "p",
        "pre", "q", "s", "samp", "section", "small", "span", "strike", "strong", "style",
        "sub", "summary", "sup", "table", "tbody", "td", "th", "thead", "time", "tr", "u",
        "ul", "var", "wbr",
    ]);
    let mut tag_attributes = HashMap::new();
    tag_attributes.insert(
        "img",
        HashSet::from(["src", "alt", "width", "height"]),
    );

    let mut builder = ammonia::Builder::default();
    builder
        .tags(tags)
        .tag_attributes(tag_attributes)
        .generic_attributes(HashSet::from(["class", "style", "title", "lang", "dir"]))
        .url_schemes(HashSet::from(["data"]))
        .url_relative(ammonia::UrlRelative::Deny)
        .link_rel(None)
        .rm_clean_content_tags(&["style"])
        .attribute_filter(|element, attribute, value| {
            if element.eq_ignore_ascii_case("img") && attribute.eq_ignore_ascii_case("src") {
                if is_safe_data_image(value) {
                    return Some(Cow::Borrowed(value));
                }
                return None;
            }
            Some(Cow::Borrowed(value))
        });
    builder.clean(input).to_string()
}

fn is_safe_data_image(value: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "data:image/png;base64,",
        "data:image/jpeg;base64,",
        "data:image/jpg;base64,",
        "data:image/webp;base64,",
        "data:image/gif;base64,",
    ];
    PREFIXES.iter().any(|prefix| {
        value
            .get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    })
}

/// The complete document the iframe receives.
///
/// The CSP is part of the document rather than something the window remembers to set. A
/// future component that forgets the `sandbox` attribute still gets a document that cannot
/// load scripts or network resources.
pub fn document(body: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\">\
         <meta name=\"referrer\" content=\"no-referrer\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'\">\
         <style>\
         :root{{color-scheme:dark;}}*{{box-sizing:border-box;}}\
         html,body{{margin:0;padding:0;background:#15171a;color:#e7e9ec;}}\
         body{{font-family:ui-sans-serif,system-ui,-apple-system,'Segoe UI',sans-serif;line-height:1.5;padding:16px;font-size:14px;}}\
         img{{max-width:100%;height:auto;border-radius:8px;}}\
         h1,h2,h3,h4{{line-height:1.2;margin:0 0 .6em;}}p{{margin:0 0 .8em;}}\
         code,pre{{font-family:ui-monospace,SFMono-Regular,Consolas,monospace;}}\
         pre{{overflow:auto;padding:12px;border-radius:8px;background:#0f1114;border:1px solid #2c3138;}}\
         table{{border-collapse:collapse;width:100%;}}td,th{{border:1px solid #2c3138;padding:6px 8px;text-align:left;}}\
         blockquote{{margin:0 0 .8em;padding-left:12px;border-left:3px solid #3d4450;color:#b9bec7;}}\
         </style></head><body>{body}</body></html>"
    )
}

fn image_mime(bytes: &[u8]) -> Result<&'static str, String> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok("image/png");
    }
    if bytes.starts_with(b"\xFF\xD8\xFF") {
        return Ok("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Ok("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok("image/webp");
    }
    Err("only PNG, JPEG, GIF and WebP images can be shown; SVG and unknown formats are refused."
        .to_string())
}

/// Resolve a sandbox path (`/workspace/...` or `/grants/<slug>/...`) to a host file.
///
/// The path is text from the agent, so every step is checked: the mount name is matched on a
/// separator boundary, both sides are canonicalised, and the result must still be inside the
/// directory it claimed. A `..`, a symlink or a lookalike sibling cannot escape.
pub fn resolve_sandbox_path(
    path: &str,
    project_root: &Path,
    grants: &[crate::model::Grant],
) -> Result<std::path::PathBuf, String> {
    let path = path.trim().replace('\\', "/");
    let path = path.trim_end_matches('/');
    if path.is_empty() {
        return Err("path is empty.".to_string());
    }

    let mut candidate: Option<std::path::PathBuf> = None;
    let workspace = crate::model::Project::workspace_mount();
    if path == workspace {
        candidate = Some(project_root.to_path_buf());
    } else if let Some(rest) = path.strip_prefix(&format!("{workspace}/")) {
        candidate = Some(project_root.join(rest));
    } else {
        for grant in grants {
            let mount = grant.container_path.trim_end_matches('/');
            if path == mount {
                candidate = Some(std::path::PathBuf::from(&grant.host_path));
                break;
            }
            if let Some(rest) = path.strip_prefix(&format!("{mount}/")) {
                candidate = Some(std::path::PathBuf::from(&grant.host_path).join(rest));
                break;
            }
        }
    }

    let Some(candidate) = candidate else {
        return Err(format!(
            "'{path}' is not under /workspace or a directory shared with this sandbox."
        ));
    };

    // The root the candidate claimed has to be carried alongside it. Recover it from the
    // same match rather than trying to guess from the path text.
    let root = if path == workspace || path.starts_with(&format!("{workspace}/")) {
        project_root.to_path_buf()
    } else {
        grants
            .iter()
            .find(|grant| {
                let mount = grant.container_path.trim_end_matches('/');
                path == mount || path.starts_with(&format!("{mount}/"))
            })
            .map(|grant| std::path::PathBuf::from(&grant.host_path))
            .unwrap_or_default()
    };

    let root = paths::canonicalize_lenient(&root);
    let resolved = paths::canonicalize_lenient(&candidate);
    if !paths::is_within(&root, &resolved) {
        return Err(format!("'{path}' resolves outside the directory it names."));
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Grant, PresentationActionKind, RequestKind};
    use serde_json::json;
    use std::collections::BTreeMap;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-present-{tag}-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn image_review_request(args: serde_json::Value) -> crate::model::PermissionRequest {
        crate::model::PermissionRequest {
            id: "req_review_1".into(),
            kind: RequestKind::ShowImage,
            project: "p1".into(),
            workspace: "/workspace".into(),
            args,
            created_at: "2026-11-27T00:00:00Z".into(),
            pid: None,
            deferred: false,
        }
    }

    fn png_bytes() -> Vec<u8> {
        // A 1x1 PNG. Only the magic matters to this module; the browser decodes the rest.
        let bytes = base64::engine::general_purpose::STANDARD
            .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=")
            .unwrap();
        bytes
    }

    #[test]
    fn scripts_event_handlers_frames_and_external_urls_are_removed() {
        let html = sanitize_html(
            r#"<div onclick="steal()">hi</div><script>alert(1)</script>
               <iframe src="https://evil.example"></iframe>
               <a href="https://evil.example">link</a>
               <img src="https://evil.example/x.png" alt="x">
               <form action="https://evil.example"><input name="q"></form>"#,
        );
        assert!(!html.contains("script"), "{html}");
        assert!(!html.contains("onclick"), "{html}");
        assert!(!html.contains("iframe"), "{html}");
        assert!(!html.contains("href"), "{html}");
        assert!(!html.contains("https://"), "{html}");
        assert!(!html.contains("<form"), "{html}");
        assert!(!html.contains("<input"), "{html}");
        assert!(html.contains("hi"), "safe text survives: {html}");
    }

    #[test]
    fn only_a_real_data_image_survives_an_img_src() {
        let png = base64::engine::general_purpose::STANDARD.encode(png_bytes());
        let safe = sanitize_html(&format!(r#"<img src="data:image/png;base64,{png}" alt="x">"#));
        assert!(safe.contains("data:image/png;base64,"), "{safe}");

        let svg = sanitize_html(
            r#"<img src="data:image/svg+xml;base64,PHN2Zz48c2NyaXB0PjF8MDwvc2NyaXB0Pjwvc3ZnPg==" alt="x">"#,
        );
        assert!(!svg.contains("svg"), "SVG is script-capable and is refused: {svg}");
        assert!(!svg.contains("base64"), "{svg}");
    }

    #[test]
    fn the_document_carries_its_own_csp_and_no_script_host() {
        let doc = document("<p>hello</p>");
        assert!(doc.starts_with("<!doctype html>"), "{doc}");
        assert!(doc.contains("default-src 'none'"), "{doc}");
        assert!(doc.contains("img-src data:"), "{doc}");
        assert!(doc.contains("script-src") == false, "default-src none covers script: {doc}");
        assert!(doc.contains("<p>hello</p>"));
    }

    #[test]
    fn a_presentation_title_is_bounded_and_actions_are_checked() {
        let title = "x".repeat(MAX_TITLE_CHARS + 40);
        let parsed = parse_html_args(&json!({
            "title": title,
            "html": "<p>ok</p>",
            "actions": [{ "id": "yes", "label": "Yes" }],
        }))
        .unwrap();
        assert_eq!(parsed.title.chars().count(), MAX_TITLE_CHARS);
        assert_eq!(parsed.actions.len(), 1);
        assert_eq!(parsed.actions[0].kind, PresentationActionKind::Button);

        for bad in [
            json!({ "html": "<p>ok</p>", "actions": [{ "id": "../x", "label": "x" }] }),
            json!({ "html": "<p>ok</p>", "actions": [{ "id": "x", "label": "x", "kind": "script" }] }),
            json!({ "html": "<p>ok</p>", "actions": [{ "id": "x", "label": "x" }], "unused": true }),
        ] {
            // The third is valid; only the first two are expected to fail. Keep the loop
            // explicit so a future action kind is noticed here.
            let result = parse_html_args(&bad);
            if bad.get("unused").is_none() {
                assert!(result.is_err(), "{bad} should have been refused");
            }
        }

        assert!(parse_html_args(&json!({ "html": "   " })).is_err());
        assert!(parse_html_args(&json!({ "html": "<p>ok</p>", "actions": [] })).is_ok());
    }

    #[test]
    fn a_path_in_the_workspace_is_resolved_and_a_sibling_is_not() {
        let root = temp_dir("workspace");
        let nested = root.join("shots");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("shot.png"), png_bytes()).unwrap();

        let resolved = resolve_sandbox_path("/workspace/shots/shot.png", &root, &[]).unwrap();
        assert!(resolved.ends_with("shot.png"));
        assert!(resolve_sandbox_path("/workspace/../outside.png", &root, &[]).is_err());
        assert!(resolve_sandbox_path("/etc/passwd", &root, &[]).is_err());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_grant_path_is_resolved_through_its_mount() {
        let root = temp_dir("root");
        let shared = temp_dir("shared");
        std::fs::write(shared.join("logo.png"), png_bytes()).unwrap();
        let grant = Grant {
            id: "g1".into(),
            project_id: "p1".into(),
            host_path: shared.to_string_lossy().to_string(),
            container_path: "/grants/brand-assets".into(),
            slug: "brand-assets".into(),
            access: crate::model::Access::ReadOnly,
            label: String::new(),
            purpose: String::new(),
            source: crate::model::GrantSource::User,
            created_at_ms: 0,
            expires_at_ms: None,
        };
        let resolved =
            resolve_sandbox_path("/grants/brand-assets/logo.png", &root, &[grant.clone()]).unwrap();
        assert!(resolved.ends_with("logo.png"));
        assert!(resolve_sandbox_path("/grants/brand-assets-other/x.png", &root, &[grant]).is_err());

        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(shared);
    }

    #[test]
    fn an_image_is_data_url_encoded_and_svg_or_text_is_refused() {
        let root = temp_dir("images");
        std::fs::write(root.join("shot.png"), png_bytes()).unwrap();
        std::fs::write(root.join("notes.txt"), b"not an image").unwrap();
        std::fs::write(root.join("vector.svg"), b"<svg><script>1</script></svg>").unwrap();

        let parsed = parse_image_args(
            &json!({ "path": "/workspace/shot.png", "alt": "A screenshot", "caption": "Before" }),
            &root,
            &[],
        )
        .unwrap();
        assert_eq!(parsed.slides.len(), 1);
        assert!(parsed.slides[0].data_url.starts_with("data:image/png;base64,"));
        assert_eq!(parsed.slides[0].alt, "A screenshot");
        assert_eq!(parsed.slides[0].caption, "Before");

        assert!(parse_image_args(&json!({ "path": "/workspace/notes.txt" }), &root, &[]).is_err());
        assert!(parse_image_args(&json!({ "path": "/workspace/vector.svg" }), &root, &[]).is_err());
        assert!(parse_image_args(&json!({ "path": "/workspace/missing.png" }), &root, &[]).is_err());
        assert!(parse_image_args(&json!({}), &root, &[]).is_err());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn an_image_carousel_keeps_each_slide_and_the_agents_own_labels() {
        let root = temp_dir("carousel");
        std::fs::write(root.join("a.png"), png_bytes()).unwrap();
        std::fs::write(root.join("b.png"), png_bytes()).unwrap();

        let parsed = parse_image_args(
            &json!({
                "title": "Compare",
                "images": [
                    { "path": "/workspace/a.png", "caption": "Before" },
                    { "path": "/workspace/b.png", "alt": "After" }
                ],
                "actions": [
                    { "id": "looks-good", "label": "Ship it" },
                    { "id": "looks-bad", "label": "Needs work" },
                    { "id": "notes", "kind": "text", "label": "Change request", "placeholder": "What is wrong?" }
                ]
            }),
            &root,
            &[],
        )
        .unwrap();
        assert_eq!(parsed.slides.len(), 2);
        assert_eq!(parsed.slides[0].caption, "Before");
        assert_eq!(parsed.slides[1].alt, "After");
        assert_eq!(parsed.actions.len(), 3);
        assert_eq!(parsed.actions[0].label, "Ship it", "labels are the agent's");
        assert_eq!(parsed.actions[1].label, "Needs work");
        assert_eq!(parsed.actions[2].kind, PresentationActionKind::Text);

        assert!(parse_image_args(
            &json!({ "path": "/workspace/a.png", "images": ["/workspace/b.png"] }),
            &root,
            &[],
        )
        .is_err());
        assert!(parse_image_args(&json!({ "images": [] }), &root, &[]).is_err());
        let too_many: Vec<serde_json::Value> =
            (0..=MAX_IMAGE_SLIDES).map(|_| json!("/workspace/a.png")).collect();
        assert!(parse_image_args(&json!({ "images": too_many }), &root, &[]).is_err());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_carousel_answer_says_which_image_the_operator_was_on() {
        let req = crate::model::PermissionRequest {
            id: "req_carousel".into(),
            kind: RequestKind::ShowImage,
            project: "p1".into(),
            workspace: "/workspace".into(),
            args: json!({
                "images": ["/workspace/a.png", "/workspace/b.png", "/workspace/c.png"],
                "actions": [{ "id": "pick", "label": "Pick" }]
            }),
            created_at: "2026-11-27T00:00:00Z".into(),
            pid: None,
            deferred: false,
        };
        let answer = validate_answer(
            &req,
            "submitted",
            Some("pick"),
            Some(1),
            &BTreeMap::new(),
        )
        .unwrap();
        assert_eq!(answer.image_index, Some(1));
        assert_eq!(answer.image_count, Some(3));
        assert!(
            validate_answer(&req, "submitted", Some("pick"), Some(3), &BTreeMap::new()).is_err(),
            "an index outside the carousel is refused"
        );
        assert!(
            validate_answer(&req, "closed", None, Some(0), &BTreeMap::new()).is_err(),
            "a dismissal carries no image choice"
        );
    }

    fn request(kind: RequestKind, actions: serde_json::Value) -> crate::model::PermissionRequest {
        crate::model::PermissionRequest {
            id: "req_present_1".into(),
            kind,
            project: "p1".into(),
            workspace: "/workspace".into(),
            args: json!({ "actions": actions }),
            created_at: "2026-11-27T00:00:00Z".into(),
            pid: None,
            deferred: false,
        }
    }

    #[test]
    fn an_answer_may_only_name_an_action_the_request_declared() {
        let req = request(
            RequestKind::PresentHtml,
            json!([
                { "id": "compact", "label": "Compact" },
                { "id": "notes", "label": "Notes", "kind": "text" }
            ]),
        );
        let values = BTreeMap::from([("notes".to_string(), "  keep it short  ".to_string())]);
        let answer =
            validate_answer(&req, "submitted", Some("compact"), None, &values).unwrap();
        assert_eq!(answer.action_id.as_deref(), Some("compact"));
        assert_eq!(answer.values["notes"], "keep it short");

        assert!(validate_answer(&req, "submitted", Some("other"), None, &values).is_err());
        assert!(validate_answer(
            &req,
            "submitted",
            Some("compact"),
            None,
            &BTreeMap::from([("other".into(), "x".into())])
        )
        .is_err());
        assert!(validate_answer(&req, "maybe", None, None, &BTreeMap::new()).is_err());
        assert!(validate_answer(&req, "closed", None, None, &BTreeMap::new()).is_ok());
        assert!(validate_answer(&req, "blocked", None, None, &BTreeMap::new()).is_ok());
    }

    #[test]
    fn a_text_only_presentation_gets_the_hosts_submit_action() {
        let req = request(
            RequestKind::ShowImage,
            json!([{ "id": "notes", "label": "Notes", "kind": "text" }]),
        );
        let answer = validate_answer(
            &req,
            "submitted",
            Some("submit"),
            None,
            &BTreeMap::from([("notes".into(), "hello".into())]),
        )
        .unwrap();
        assert_eq!(answer.status, "submitted");
    }

    #[test]
    fn a_series_of_questions_is_a_form_of_text_fields() {
        let parsed = parse_html_args(&json!({
            "html": "<p>Two quick questions.</p>",
            "questions": [
                { "id": "summary", "label": "Is this summary accurate?" },
                {
                    "id": "changes",
                    "label": "What should change?",
                    "placeholder": "Optional",
                    "multiline": true
                }
            ]
        }))
        .unwrap();
        assert_eq!(parsed.actions.len(), 2);
        assert!(
            parsed
                .actions
                .iter()
                .all(|action| action.kind == PresentationActionKind::Text),
            "questions are fields, never buttons"
        );
        assert_eq!(parsed.actions[1].placeholder, "Optional");
        assert!(parsed.actions[1].multiline);

        let root = temp_dir("question-image");
        std::fs::write(root.join("shot.png"), png_bytes()).unwrap();
        let image = parse_image_args(
            &json!({
                "path": "/workspace/shot.png",
                "questions": [{ "id": "feel", "label": "How does it look?" }]
            }),
            &root,
            &[],
        )
        .unwrap();
        assert_eq!(image.actions.len(), 1);
        assert_eq!(image.actions[0].kind, PresentationActionKind::Text);

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn questions_and_actions_share_one_id_space_and_one_budget() {
        assert!(
            parse_html_args(&json!({
                "html": "<p>ok</p>",
                "actions": [{ "id": "same", "label": "A button" }],
                "questions": [{ "id": "same", "label": "A question" }]
            }))
            .is_err(),
            "one answer key cannot mean two controls"
        );

        assert!(
            parse_html_args(&json!({
                "html": "<p>ok</p>",
                "questions": [{ "id": "q1", "label": "Why?", "kind": "button" }]
            }))
            .is_err(),
            "a question is a text field; a button in that list is refused"
        );

        let too_many: Vec<serde_json::Value> = (0..=MAX_ACTIONS)
            .map(|index| json!({ "id": format!("q{index}"), "label": "Question" }))
            .collect();
        assert!(parse_html_args(&json!({ "html": "<p>ok</p>", "questions": too_many })).is_err());
    }

    #[test]
    fn a_question_form_answer_carries_every_typed_value() {
        let req = crate::model::PermissionRequest {
            id: "req_questions".into(),
            kind: RequestKind::PresentHtml,
            project: "p1".into(),
            workspace: "/workspace".into(),
            args: json!({
                "html": "<p>Feedback</p>",
                "questions": [
                    { "id": "summary", "label": "Accurate?" },
                    { "id": "changes", "label": "What should change?" }
                ]
            }),
            created_at: "2026-12-01T00:00:00Z".into(),
            pid: None,
            deferred: false,
        };
        let values = BTreeMap::from([
            ("summary".to_string(), "  yes  ".to_string()),
            ("changes".to_string(), "more contrast".to_string()),
        ]);
        let answer = validate_answer(&req, "submitted", Some("submit"), None, &values).unwrap();
        assert_eq!(answer.action_id.as_deref(), Some("submit"));
        assert_eq!(answer.values["summary"], "yes");
        assert_eq!(answer.values["changes"], "more contrast");
        assert!(
            validate_answer(
                &req,
                "submitted",
                Some("submit"),
                None,
                &BTreeMap::from([("not-a-question".into(), "x".into())])
            )
            .is_err(),
            "a value key the request never declared is refused"
        );
    }

    #[test]
    fn actions_and_questions_can_ask_for_images_or_files() {
        let parsed = parse_html_args(&json!({
            "html": "<p>Please send screenshots.</p>",
            "actions": [
                { "id": "shot", "kind": "image", "label": "Screenshot" },
                { "id": "doc", "kind": "file", "label": "Report" }
            ],
            "questions": [
                { "id": "more", "kind": "image", "label": "Anything else?" },
                { "id": "bundle", "kind": "file", "label": "Log bundle" }
            ]
        }))
        .unwrap();
        assert_eq!(parsed.actions[0].kind, PresentationActionKind::Image);
        assert_eq!(parsed.actions[1].kind, PresentationActionKind::File);
        assert_eq!(parsed.actions[2].kind, PresentationActionKind::Image);
        assert_eq!(parsed.actions[3].kind, PresentationActionKind::File);

        let text = parse_html_args(&json!({
            "html": "<p>Text still works.</p>",
            "questions": [{ "id": "note", "label": "Note" }]
        }))
        .unwrap();
        assert_eq!(text.actions[0].kind, PresentationActionKind::Text);
    }

    #[test]
    fn an_image_field_answer_carries_only_sandbox_paths() {
        let req = request(
            RequestKind::ShowImage,
            json!([{ "id": "shots", "kind": "image", "label": "Screenshots" }]),
        );
        let values = BTreeMap::from([(
            "shots".to_string(),
            "  /workspace/out/shot.png\n/grants/brand/logo.png\n/tmp/deepsand-incoming/pasted.png\n/home/deepcode/.deepcode/attachments/uploaded.png  "
                .to_string(),
        )]);
        let answer =
            validate_answer(&req, "submitted", Some("submit"), None, &values).unwrap();
        assert_eq!(
            answer.values["shots"],
            "/workspace/out/shot.png\n/grants/brand/logo.png\n/tmp/deepsand-incoming/pasted.png\n/home/deepcode/.deepcode/attachments/uploaded.png"
        );
        for bad in [
            "/etc/passwd",
            "C:\\Users\\me\\shot.png",
            "https://example.com/shot.png",
            "/workspace/../etc/passwd",
            "/workspace/out/shot.png\n../outside.png",
            "/home/deepcode/.deepcode/settings.json",
            "/home/deepcode/.deepcode/attachments-evil/uploaded.png",
        ] {
            assert!(
                validate_answer(
                    &req,
                    "submitted",
                    Some("submit"),
                    None,
                    &BTreeMap::from([("shots".to_string(), bad.to_string())])
                )
                .is_err(),
                "{bad} must not be accepted as an image answer"
            );
        }
    }

    #[test]
    fn a_file_field_answer_carries_only_sandbox_paths() {
        let req = request(
            RequestKind::ShowImage,
            json!([{ "id": "docs", "kind": "file", "label": "Attachments" }]),
        );
        let values = BTreeMap::from([(
            "docs".to_string(),
            "  /workspace/out/report.pdf\n/tmp/deepsand-incoming/logs.zip\n/home/deepcode/.deepcode/attachments/uploaded.pdf  ".to_string(),
        )]);
        let answer =
            validate_answer(&req, "submitted", Some("submit"), None, &values).unwrap();
        assert_eq!(
            answer.values["docs"],
            "/workspace/out/report.pdf\n/tmp/deepsand-incoming/logs.zip\n/home/deepcode/.deepcode/attachments/uploaded.pdf"
        );
        for bad in [
            "/etc/passwd",
            "C:\\Users\\me\\report.pdf",
            "https://example.com/report.pdf",
            "/workspace/../etc/passwd",
            "../outside.pdf",
            "/home/deepcode/.deepcode/settings.json",
        ] {
            assert!(
                validate_answer(
                    &req,
                    "submitted",
                    Some("submit"),
                    None,
                    &BTreeMap::from([("docs".to_string(), bad.to_string())])
                )
                .is_err(),
                "{bad} must not be accepted as a file answer"
            );
        }
    }

    #[test]
    fn a_task_review_only_accepts_a_task_id_and_owns_the_decision_buttons() {
        let root = temp_dir("task-review");
        std::fs::write(root.join("shot.png"), png_bytes()).unwrap();

        let parsed = parse_image_args(
            &json!({
                "path": "/workspace/shot.png",
                "task_review": { "task_id": "task_abc" },
                "questions": [{ "id": "note", "label": "Anything to fix?" }],
            }),
            &root,
            &[],
        )
        .unwrap();
        assert_eq!(parsed.task_review.as_deref(), Some("task_abc"));
        assert!(parsed
            .actions
            .iter()
            .all(|action| action.kind != PresentationActionKind::Button));

        for bad in [
            json!({ "task_review": { "task_id": "task_abc", "label": "Approve" } }),
            json!({ "task_review": { "task_id": "task_abc", "color": "green" } }),
            json!({ "task_review": { "task_id": "task_abc", "outcome": "complete" } }),
            json!({ "task_review": { "task_id": "task_abc", "approved": true } }),
            json!({ "task_review": "task_abc" }),
            json!({ "task_review": { "task_id": "not_a_task" } }),
            json!({ "task_review": {} }),
            json!({
                "task_review": { "task_id": "task_abc" },
                "actions": [{ "id": "approve", "label": "Approve" }],
            }),
        ] {
            let mut args = bad;
            args["path"] = json!("/workspace/shot.png");
            assert!(
                parse_image_args(&args, &root, &[]).is_err(),
                "{args} must be refused"
            );
        }

        assert!(
            parse_html_args(&json!({
                "html": "<p>ok</p>",
                "task_review": { "task_id": "task_abc" },
            }))
            .is_err(),
            "task_review belongs to image presentations only"
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_task_review_answer_requires_the_host_outcome_and_cannot_name_an_action() {
        let req = image_review_request(json!({
            "path": "/workspace/shot.png",
            "task_review": { "task_id": "task_abc" },
            "questions": [{ "id": "note", "label": "Anything to fix?" }],
        }));
        let values = BTreeMap::from([("note".to_string(), "  fix contrast  ".to_string())]);

        let complete = validate_answer_with_task_review(
            &req,
            "submitted",
            None,
            None,
            &values,
            Some("complete"),
        )
        .unwrap();
        assert_eq!(complete.task_review.as_ref().unwrap().task_id, "task_abc");
        assert_eq!(complete.task_review.as_ref().unwrap().outcome, "complete");
        assert_eq!(complete.action_id, None);
        assert_eq!(complete.values["note"], "fix contrast");

        let declined = validate_answer_with_task_review(
            &req,
            "submitted",
            None,
            None,
            &BTreeMap::new(),
            Some("not_complete"),
        )
        .unwrap();
        assert_eq!(declined.task_review.unwrap().outcome, "not_complete");

        assert!(
            validate_answer_with_task_review(&req, "submitted", None, None, &values, None)
                .is_err(),
            "a task review cannot be submitted without a host outcome"
        );
        assert!(
            validate_answer_with_task_review(
                &req,
                "submitted",
                Some("note"),
                None,
                &values,
                Some("complete")
            )
            .is_err(),
            "an agent action id cannot stand in for the task review outcome"
        );
        assert!(
            validate_answer_with_task_review(
                &req,
                "submitted",
                None,
                None,
                &BTreeMap::new(),
                Some("approved")
            )
            .is_err()
        );
        assert!(
            validate_answer_with_task_review(
                &req,
                "closed",
                None,
                None,
                &BTreeMap::new(),
                Some("complete")
            )
            .is_err()
        );

        let plain = request(RequestKind::ShowImage, json!([]));
        assert!(
            validate_answer_with_task_review(
                &plain,
                "submitted",
                None,
                None,
                &BTreeMap::new(),
                Some("complete")
            )
            .is_err(),
            "a presentation without task_review cannot receive a review outcome"
        );
    }
}
