/**
 * The agent's presentation surface.
 *
 * The agent is untrusted, so its content is never put into this document. HTML travels as a
 * complete host-built string and is placed in an iframe with an empty `sandbox` attribute:
 * no scripts, no same-origin access, no forms, no popups, no top navigation. The document
 * also carries its own CSP, so a component mistake cannot turn it into a live page.
 *
 * The controls that actually answer are rendered here, natively, outside the iframe. The
 * agent supplies action ids and labels; it cannot supply a callback, a URL, or code. Every
 * action is optional: an image or preview with none is read-only.
 */

import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import * as api from "../lib/api";
import type {
  AttachmentLargeFile,
  PresentationActionView,
  PresentationView,
} from "../lib/types";
import {
  describeError,
  presentationFor,
  refreshSettings,
  selectedProject,
  store,
  toast,
} from "../store";
import { t } from "../i18n";
import { Modal } from "./Dialogs";
import { FolderDropDialog } from "./FolderDropDialog";

/** The operator's last fullscreen choice, kept separately for HTML and images. */
const FULLSCREEN_KEY = "deepsand.presentation.fullscreen.";

function storedFullscreen(kind: string): boolean {
  try {
    return window.localStorage.getItem(`${FULLSCREEN_KEY}${kind}`) === "1";
  } catch {
    return false;
  }
}

function rememberFullscreen(kind: string, value: boolean) {
  try {
    window.localStorage.setItem(`${FULLSCREEN_KEY}${kind}`, value ? "1" : "0");
  } catch {
    // A webview with storage disabled still gets the in-memory choice for this presentation.
  }
}

/** The presentation the selected project is waiting on, if any. */
export function PresentationPanel() {
  const project = () => selectedProject();
  const presentation = createMemo(() => presentationFor(project()?.id));
  return (
    <Show when={presentation()}>
      {(current) => <PresentationCard presentation={current()} />}
    </Show>
  );
}

function PresentationCard(props: { presentation: PresentationView }) {
  const [values, setValues] = createSignal<Record<string, string>>({});
  const [busy, setBusy] = createSignal(false);
  const [fullscreen, setFullscreen] = createSignal(
    storedFullscreen(props.presentation.kind),
  );
  const [menuOpen, setMenuOpen] = createSignal(false);
  const [slide, setSlide] = createSignal(0);
  /** The field currently receiving an attachment, so its drop zone can say so. */
  const [attachingField, setAttachingField] = createSignal<string | null>(null);
  /** The field under an OS drag, for the highlight. */
  const [dropField, setDropField] = createSignal<string | null>(null);
  /** Dropped files waiting for the operator's confirmation: outside the permitted directories,
   *  large enough to warn about, or both. */
  const [outsideDrop, setOutsideDrop] = createSignal<{
    fieldId: string;
    paths: string[];
    outside: string[];
    large: AttachmentLargeFile[];
    remember: boolean;
  } | null>(null);
  /** A dropped folder waiting for the grant-versus-copy decision. */
  const [folderDrop, setFolderDrop] = createSignal<{
    fieldId: string;
    paths: string[];
  } | null>(null);
  const ATTACH_LIMIT_BYTES = 25 * 1024 * 1024;
  const IMAGE_EXTENSIONS = new Set(["png", "jpg", "jpeg", "gif", "webp"]);
  let menuRef: HTMLDivElement | undefined;

  // A second presentation can replace the first without the component being recreated.
  // Its fields must start empty, not carry the previous answer's text into a new question.
  // Fullscreen is remembered per kind: an operator who was reading images full-screen gets
  // the next image full-screen, while HTML keeps its own separate choice.
  createEffect(() => {
    // Track these two only; the signal writes below must not make this effect re-run.
    void props.presentation.id;
    void props.presentation.kind;
    setValues({});
    setBusy(false);
    setMenuOpen(false);
    setAttachingField(null);
    setDropField(null);
    setOutsideDrop(null);
    setFolderDrop(null);
    setSlide(0);
    setFullscreen(storedFullscreen(props.presentation.kind));
  });

  /**
   * A click or keypress here is the operator using the popup, not being away from it.
   *
   * The idle stage treats a long-open popup as idleness, which is right when the operator has
   * walked away -- but wrong while they are reading a long preview or filling in a `questions`
   * form. Clicks inside the sandboxed iframe do not cross its document boundary; the native
   * controls and the panel chrome do, and those are the interactions that can lead to an answer.
   * Throttled so a typed sentence is one command every ten seconds, not one per character.
   */
  onMount(() => {
    const projectId = props.presentation.projectId;
    let last = 0;
    const ping = (event: Event) => {
      const target = event.target;
      if (!(target instanceof HTMLElement) || !target.closest(".presentation-layer")) return;
      const now = Date.now();
      if (now - last < 10_000) return;
      last = now;
      void api.notePopupActivity(projectId).catch(() => {});
    };
    document.addEventListener("pointerdown", ping, true);
    document.addEventListener("keydown", ping, true);
    onCleanup(() => {
      document.removeEventListener("pointerdown", ping, true);
      document.removeEventListener("keydown", ping, true);
    });
  });

  // OS file drops arrive through Tauri, not the DOM. The presentation owns only its own
  // fields, so it checks the point against a field rather than swallowing the drop for the
  // whole window; the terminal pane, if it is also mounted, makes the same check.
  onMount(() => {
    let unlisten: (() => void) | undefined;
    void api
      .onDragDrop((payload) => {
        if (payload.kind === "leave") {
          setDropField(null);
          return;
        }
        const fieldId = fieldAt(payload.x, payload.y);
        if (payload.kind === "over") {
          setDropField(fieldId);
          return;
        }
        setDropField(null);
        if (fieldId) void attachPathsToField(fieldId, payload.paths);
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {
        /* A platform without drag-and-drop still has the image picker. */
      });
    onCleanup(() => unlisten?.());
  });

  // A click anywhere else closes the menu. The header's controls stay compact; the menu is
  // the only place the destructive action lives.
  createEffect(() => {
    if (!menuOpen()) return;
    const close = (event: PointerEvent) => {
      if (menuRef && !menuRef.contains(event.target as Node)) setMenuOpen(false);
    };
    document.addEventListener("pointerdown", close);
    onCleanup(() => document.removeEventListener("pointerdown", close));
  });

  const slides = createMemo(() => props.presentation.images ?? []);
  const slideCount = createMemo(() => slides().length);
  const currentSlide = createMemo(() => slides()[slide()] ?? slides()[0]);

  const textActions = createMemo(() =>
    props.presentation.actions.filter((action) => action.kind === "text"),
  );
  const attachmentActions = createMemo(() =>
    props.presentation.actions.filter(
      (action) => action.kind === "image" || action.kind === "file",
    ),
  );
  const buttonActions = createMemo(() =>
    props.presentation.actions.filter((action) => action.kind === "button"),
  );
  const fieldActions = createMemo(() =>
    props.presentation.actions.filter((action) => action.kind !== "button"),
  );
  /** Host-owned task decision; labels and colours come from Deepsand, never the agent. */
  const taskReview = () => props.presentation.taskReview;

  function setValue(action: PresentationActionView, value: string) {
    setValues((current) => ({ ...current, [action.id]: value }));
  }

  function actionFor(fieldId: string): PresentationActionView | undefined {
    return props.presentation.actions.find((action) => action.id === fieldId);
  }

  /** The paths already attached to an image field, one per line. */
  function imagePaths(fieldId: string): string[] {
    return (values()[fieldId] ?? "")
      .split("\n")
      .map((path) => path.trim())
      .filter(Boolean);
  }

  function fileBaseName(path: string): string {
    return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
  }

  function isImagePath(path: string): boolean {
    const name = path.split(/[\\/]/).pop() ?? path;
    const extension = name.split(".").pop()?.toLowerCase() ?? "";
    return IMAGE_EXTENSIONS.has(extension);
  }

  function isImageFile(file: File): boolean {
    return file.type.startsWith("image/") || isImagePath(file.name);
  }

  /**
   * A file's bytes as base64, in chunks.
   *
   * `String.fromCharCode(...bytes)` on a whole screenshot is a stack overflow; the terminal
   * uses the same chunking for the same reason.
   */
  async function fileToBase64(file: File): Promise<string> {
    const bytes = new Uint8Array(await file.arrayBuffer());
    let binary = "";
    const CHUNK = 0x8000;
    for (let at = 0; at < bytes.length; at += CHUNK) {
      binary += String.fromCharCode(...bytes.subarray(at, at + CHUNK));
    }
    return btoa(binary);
  }

  function reportAttachmentProblems(problems: string[]) {
    if (problems.length === 0) return;
    toast("warn", t("terminal.someAttachFailed"), problems.join("\n"));
  }

  /** Insert the sandbox paths where the field expects them, rather than submitting anything. */
  function appendPaths(fieldId: string, paths: string[]) {
    if (paths.length === 0) return;
    const action = actionFor(fieldId);
    if (!action || action.kind === "button") return;
    setValues((current) => {
      const existing = current[fieldId] ?? "";
      if (action.kind === "image" || action.kind === "file") {
        const list = existing
          .split("\n")
          .map((path) => path.trim())
          .filter(Boolean);
        for (const path of paths) {
          if (!list.includes(path)) list.push(path);
        }
        return { ...current, [fieldId]: list.slice(0, 12).join("\n") };
      }
      const separator = existing && !/\s$/.test(existing) ? (action.multiline ? "\n" : " ") : "";
      return { ...current, [fieldId]: `${existing}${separator}${paths.join(" ")}` };
    });
  }

  function removeImagePath(fieldId: string, path: string) {
    setValues((current) => {
      const remaining = (current[fieldId] ?? "")
        .split("\n")
        .map((entry) => entry.trim())
        .filter((entry) => entry && entry !== path);
      return { ...current, [fieldId]: remaining.join("\n") };
    });
  }

  /** Which field is under a Tauri drag event, in CSS pixels. */
  function fieldAt(x: number, y: number): string | null {
    const scale = window.devicePixelRatio || 1;
    const element = document.elementFromPoint(x / scale, y / scale);
    const field = element?.closest<HTMLElement>("[data-presentation-field]");
    return field?.dataset.presentationField ?? null;
  }

  async function attachPathsToField(fieldId: string, paths: string[]) {
    const action = actionFor(fieldId);
    if (!action || paths.length === 0 || attachingField()) return;
    setAttachingField(fieldId);
    setDropField(null);
    try {
      const view = await api.attachPaths(props.presentation.projectId, paths, false);
      let inserted = view.paths;
      let outside = view.outside;
      let large = view.large;
      if (action.kind === "image") {
        // The picker's `accept` attribute cannot filter an OS path drop, so the file filter is
        // applied to the host's answer. Folders go through the grant/copy dialog below even for
        // an image field: the operator explicitly dropped one.
        const images = inserted.filter(isImagePath);
        const outsideImages = outside.filter(isImagePath);
        const largeImages = large.filter((file) => isImagePath(file.path));
        if (
          images.length !== inserted.length ||
          outsideImages.length !== outside.length ||
          largeImages.length !== large.length
        ) {
          toast("warn", t("presentation.imageOnly"));
        }
        inserted = images;
        outside = outsideImages;
        large = largeImages;
      }
      appendPaths(fieldId, inserted);
      reportAttachmentProblems(view.problems);
      if (outside.length > 0 || large.length > 0) {
        const pending = Array.from(new Set([...outside, ...large.map((file) => file.path)]));
        setOutsideDrop({
          fieldId,
          paths: pending,
          outside,
          large,
          remember: false,
        });
      }
      if (view.folders.length > 0) {
        setFolderDrop({ fieldId, paths: view.folders });
      }
    } catch (error) {
      toast("error", t("terminal.couldNotAttach"), describeError(error));
    } finally {
      setAttachingField(null);
    }
  }

  async function attachFilesToField(fieldId: string, files: File[]) {
    const action = actionFor(fieldId);
    if (!action || files.length === 0 || attachingField()) return;
    setAttachingField(fieldId);
    const paths: string[] = [];
    const problems: string[] = [];
    try {
      for (const file of files) {
        if (action.kind === "image" && !isImageFile(file)) {
          problems.push(t("presentation.imageOnly"));
          continue;
        }
        if (file.size > ATTACH_LIMIT_BYTES) {
          problems.push(
            t("terminal.attachTooLarge", {
              name: file.name || "image",
              size: Math.round(file.size / (1024 * 1024)),
              limit: ATTACH_LIMIT_BYTES / (1024 * 1024),
            }),
          );
          continue;
        }
        try {
          const view = await api.attachBytes(
            props.presentation.projectId,
            file.name || "image",
            await fileToBase64(file),
          );
          paths.push(...view.paths);
          problems.push(...view.problems);
        } catch (error) {
          problems.push(describeError(error));
        }
      }
      appendPaths(fieldId, paths);
      reportAttachmentProblems(problems);
    } finally {
      setAttachingField(null);
    }
  }

  /** The operator confirmed the outside warning and/or the large-file warning. */
  async function confirmOutsideDrop() {
    const pending = outsideDrop();
    if (!pending) return;
    setAttachingField(pending.fieldId);
    try {
      const settings = store.settings;
      if (pending.remember && settings?.warn_on_outside_drops) {
        await api.setSettings({ ...settings, warn_on_outside_drops: false });
        await refreshSettings();
      }
      // Both confirmations travel together: the dialog showed both questions and the operator
      // answered both by pressing its one primary button.
      const view = await api.attachPaths(
        props.presentation.projectId,
        pending.paths,
        true,
        true,
      );
      appendPaths(pending.fieldId, view.paths);
      reportAttachmentProblems(view.problems);
      setOutsideDrop(null);
    } catch (error) {
      toast("error", t("terminal.couldNotAttach"), describeError(error));
    } finally {
      setAttachingField(null);
    }
  }

  function moveSlide(delta: number) {
    const count = slideCount();
    if (count < 2) return;
    setSlide((current) => (current + delta + count) % count);
  }

  function toggleFullscreen() {
    const next = !fullscreen();
    setFullscreen(next);
    rememberFullscreen(props.presentation.kind, next);
  }

  createEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        if (menuOpen()) {
          setMenuOpen(false);
        } else if (fullscreen()) {
          setFullscreen(false);
          rememberFullscreen(props.presentation.kind, false);
        }
        return;
      }
      if (slideCount() < 2 || menuOpen()) return;
      const target = event.target as HTMLElement | null;
      if (target?.closest("input, textarea, select")) return;
      if (event.key === "ArrowLeft") {
        event.preventDefault();
        moveSlide(-1);
      } else if (event.key === "ArrowRight") {
        event.preventDefault();
        moveSlide(1);
      }
    };
    document.addEventListener("keydown", onKey);
    onCleanup(() => document.removeEventListener("keydown", onKey));
  });

  /**
   * Stop the turn that is waiting on this popup.
   *
   * This is deliberately not `answer("closed")`: a closed answer lets the model continue with
   * the result. The backend closes the request and sends Esc to the agent, so the turn itself
   * is interrupted.
   */
  async function terminateAgent() {
    const presentation = props.presentation;
    if (!presentation || busy()) return;
    setMenuOpen(false);
    setBusy(true);
    try {
      await api.terminateAgentFlow(presentation.projectId, presentation.id);
      toast(
        "ok",
        t("presentation.terminatedTitle"),
        t("presentation.terminatedBody"),
      );
    } catch (error) {
      toast(
        "error",
        t("presentation.couldNotTerminate"),
        describeError(error),
      );
    } finally {
      setBusy(false);
    }
  }

  async function answer(
    status: "submitted" | "closed" | "blocked",
    actionId?: string,
    taskReviewOutcome?: "complete" | "not_complete",
  ) {
    // The successful answer removes this presentation from the store, and that can happen
    // before the command's promise settles. Capture what the toast needs first: reading
    // `props.presentation` after the await is reading a component that has been unmounted.
    const presentation = props.presentation;
    if (!presentation || busy()) return;
    const imageIndex =
      status === "submitted" && presentation.kind === "image" && slideCount() > 1
        ? slide()
        : null;
    rememberFullscreen(presentation.kind, fullscreen());
    setBusy(true);
    try {
      await api.answerPresentation({
        requestId: presentation.id,
        status,
        actionId: actionId ?? null,
        values: status === "submitted" ? values() : {},
        imageIndex,
        taskReview: status === "submitted" ? (taskReviewOutcome ?? null) : null,
      });
      if (status === "blocked") {
        toast(
          "ok",
          t("presentation.blockedTitle"),
          t("presentation.blockedBody", { project: presentation.projectName }),
        );
      }
    } catch (error) {
      toast("error", t("presentation.couldNotAnswer"), describeError(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      class="presentation-layer"
      classList={{ "presentation-layer-full": fullscreen() }}
    >
      <section
        class="presentation-card"
        classList={{ "presentation-card-full": fullscreen() }}
        role="dialog"
        aria-modal="true"
        aria-label={props.presentation.title}
      >
        <div class="presentation-head">
          <div class="presentation-heading">
            <span class="presentation-eyebrow">{t("presentation.generatedBy")}</span>
            <h3>{props.presentation.title}</h3>
            <Show when={props.presentation.note}>
              <p class="muted small presentation-note">{props.presentation.note}</p>
            </Show>
            <Show when={props.presentation.deferred}>
              <p class="muted small presentation-note">{t("common.fromEarlierSession")}</p>
            </Show>
          </div>
          <div class="presentation-head-actions">
            <div
              class="presentation-more"
              ref={(node) => {
                menuRef = node;
              }}
            >
              <button
                class="presentation-tool"
                type="button"
                aria-label={t("presentation.moreActions")}
                aria-haspopup="menu"
                aria-expanded={menuOpen()}
                title={t("presentation.moreActions")}
                disabled={busy()}
                onClick={() => setMenuOpen((open) => !open)}
              >
                …
              </button>
              <Show when={menuOpen()}>
                <div class="presentation-menu" role="menu">
                  <button
                    class="presentation-menu-item"
                    type="button"
                    role="menuitem"
                    disabled={busy()}
                    title={t("presentation.terminateTitle")}
                    onClick={() => {
                      setMenuOpen(false);
                      void terminateAgent();
                    }}
                  >
                    {t("presentation.terminate")}
                  </button>
                  <button
                    class="presentation-menu-item"
                    type="button"
                    role="menuitem"
                    disabled={busy()}
                    title={t("presentation.blockTitle", {
                      kind:
                        props.presentation.kind === "html"
                          ? t("presentation.kindHtml")
                          : t("presentation.kindImage"),
                    })}
                    onClick={() => {
                      setMenuOpen(false);
                      void answer("blocked");
                    }}
                  >
                    {t("presentation.block")}
                  </button>
                </div>
              </Show>
            </div>
            <button
              class="presentation-tool"
              type="button"
              aria-label={
                fullscreen() ? t("presentation.exitFullscreen") : t("presentation.fullscreen")
              }
              title={
                fullscreen() ? t("presentation.exitFullscreen") : t("presentation.fullscreen")
              }
              disabled={busy()}
              onClick={toggleFullscreen}
            >
              <Show when={fullscreen()} fallback={<FullscreenIcon />}>
                <ExitFullscreenIcon />
              </Show>
            </button>
            <button
              class="presentation-tool presentation-close"
              type="button"
              aria-label={t("presentation.closeTitle")}
              title={t("presentation.closeTitle")}
              disabled={busy()}
              onClick={() => void answer("closed")}
            >
              ×
            </button>
          </div>
        </div>

        <div class="presentation-body">
          <div class="presentation-surface">
            <Show when={props.presentation.kind === "html"}>
              <iframe
                class="presentation-frame"
                title={props.presentation.title}
                sandbox=""
                referrerpolicy="no-referrer"
                srcdoc={props.presentation.document ?? ""}
              />
              <p class="hint presentation-static-note">{t("presentation.staticNote")}</p>
            </Show>

            <Show when={props.presentation.kind === "image"}>
              <figure
                class="presentation-figure"
                classList={{ "presentation-carousel": slideCount() > 1 }}
                aria-roledescription={slideCount() > 1 ? "carousel" : undefined}
              >
                <div class="presentation-slide-stage">
                  <Show when={slideCount() > 1}>
                    <button
                      class="presentation-slide-nav presentation-slide-prev"
                      type="button"
                      aria-label={t("presentation.previousImage")}
                      title={t("presentation.previousImage")}
                      disabled={busy()}
                      onClick={() => moveSlide(-1)}
                    >
                      ‹
                    </button>
                  </Show>
                  <img
                    class="presentation-image"
                    src={currentSlide()?.dataUrl ?? ""}
                    alt={currentSlide()?.alt ?? ""}
                  />
                  <Show when={slideCount() > 1}>
                    <button
                      class="presentation-slide-nav presentation-slide-next"
                      type="button"
                      aria-label={t("presentation.nextImage")}
                      title={t("presentation.nextImage")}
                      disabled={busy()}
                      onClick={() => moveSlide(1)}
                    >
                      ›
                    </button>
                    <span class="presentation-slide-count" aria-live="polite">
                      {t("presentation.imagePosition", {
                        current: slide() + 1,
                        total: slideCount(),
                      })}
                    </span>
                  </Show>
                </div>
                <Show when={currentSlide()?.caption}>
                  <figcaption class="muted small">{currentSlide()!.caption}</figcaption>
                </Show>
                <Show when={slideCount() > 1}>
                  <div class="presentation-dots">
                    <For each={slides()}>
                      {(_, index) => (
                        <button
                          class="presentation-dot"
                          classList={{ "presentation-dot-active": slide() === index() }}
                          type="button"
                          aria-label={t("presentation.imageNumber", { number: index() + 1 })}
                          title={t("presentation.imageNumber", { number: index() + 1 })}
                          disabled={busy()}
                          onClick={() => setSlide(index())}
                        />
                      )}
                    </For>
                  </div>
                </Show>
              </figure>
            </Show>
          </div>

          <Show when={fieldActions().length > 0}>
            <div class="presentation-fields">
              <For each={textActions()}>
                {(action) => (
                  <label
                    class="field presentation-drop-field"
                    classList={{
                      "presentation-drop-target": dropField() === action.id,
                      "presentation-attaching": attachingField() === action.id,
                    }}
                    data-presentation-field={action.id}
                    onDragOver={(event) => event.preventDefault()}
                    onDrop={(event) => {
                      event.preventDefault();
                      event.stopPropagation();
                      const files = Array.from(event.dataTransfer?.files ?? []);
                      if (files.length > 0) void attachFilesToField(action.id, files);
                    }}
                  >
                    <span>{action.label}</span>
                    <Show
                      when={action.multiline}
                      fallback={
                        <input
                          type="text"
                          placeholder={action.placeholder ?? ""}
                          value={values()[action.id] ?? ""}
                          onInput={(event) => setValue(action, event.currentTarget.value)}
                        />
                      }
                    >
                      <textarea
                        rows="3"
                        placeholder={action.placeholder ?? ""}
                        value={values()[action.id] ?? ""}
                        onInput={(event) => setValue(action, event.currentTarget.value)}
                      />
                    </Show>
                    <Show when={attachingField() === action.id}>
                      <span class="hint">{t("terminal.attaching")}</span>
                    </Show>
                  </label>
                )}
              </For>

              <For each={attachmentActions()}>
                {(action) => {
                  let picker: HTMLInputElement | undefined;
                  return (
                    <div
                      class="field presentation-image-field"
                      classList={{
                        "presentation-drop-target": dropField() === action.id,
                        "presentation-attaching": attachingField() === action.id,
                      }}
                      data-presentation-field={action.id}
                      onDragOver={(event) => event.preventDefault()}
                      onDrop={(event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        const files = Array.from(event.dataTransfer?.files ?? []);
                        if (files.length > 0) void attachFilesToField(action.id, files);
                      }}
                    >
                      <span>{action.label}</span>
                      <input
                        ref={(element) => {
                          picker = element;
                        }}
                        class="presentation-file-input"
                        type="file"
                        accept={
                          action.kind === "image"
                            ? "image/png,image/jpeg,image/gif,image/webp"
                            : undefined
                        }
                        multiple
                        disabled={busy() || attachingField() === action.id}
                        onChange={(event) => {
                          const files = Array.from(event.currentTarget.files ?? []);
                          event.currentTarget.value = "";
                          if (files.length > 0) void attachFilesToField(action.id, files);
                        }}
                      />
                      <button
                        class="btn btn-sm presentation-image-picker"
                        type="button"
                        disabled={busy() || attachingField() === action.id}
                        onClick={() => picker?.click()}
                      >
                        {attachingField() === action.id
                          ? t("terminal.attaching")
                          : (action.placeholder ||
                            t(
                              action.kind === "image"
                                ? "presentation.imageChoose"
                                : "presentation.fileChoose",
                            ))}
                      </button>
                      <Show when={imagePaths(action.id).length > 0}>
                        <ul class="presentation-image-list">
                          <For each={imagePaths(action.id)}>
                            {(path) => (
                              <li>
                                <span class="mono" title={path}>
                                  {fileBaseName(path)}
                                </span>
                                <button
                                  class="presentation-image-remove"
                                  type="button"
                                  aria-label={t("presentation.removeImage", {
                                    name: fileBaseName(path),
                                  })}
                                  title={t("presentation.removeImage", {
                                    name: fileBaseName(path),
                                  })}
                                  disabled={busy()}
                                  onClick={() => removeImagePath(action.id, path)}
                                >
                                  ×
                                </button>
                              </li>
                            )}
                          </For>
                        </ul>
                      </Show>
                      <span class="hint">
                        {action.kind === "image"
                          ? t("presentation.imageDrop")
                          : t("presentation.fileDrop")}{" "}
                        {action.kind === "image"
                          ? t("presentation.imageFieldHint")
                          : t("presentation.fileFieldHint")}
                      </span>
                    </div>
                  );
                }}
              </For>

              <p class="hint">{t("presentation.dragHint")}</p>
              <Show when={textActions().length > 0}>
                <p class="hint">{t("presentation.inputWarning")}</p>
              </Show>
            </div>
          </Show>

          <Show
            when={
              buttonActions().length > 0 ||
              (fieldActions().length > 0 && !taskReview())
            }
          >
            <div class="presentation-actions">
              <For each={buttonActions()}>
                {(action) => (
                  <button
                    class="btn btn-primary"
                    disabled={busy()}
                    onClick={() => void answer("submitted", action.id)}
                  >
                    {action.label}
                  </button>
                )}
              </For>
              <Show when={buttonActions().length === 0 && fieldActions().length > 0}>
                <button
                  class="btn btn-primary"
                  disabled={busy()}
                  onClick={() => void answer("submitted", "submit")}
                >
                  {t("presentation.send")}
                </button>
              </Show>
            </div>
          </Show>

          <Show when={taskReview()}>
            {(review) => (
              <div class="presentation-task-review">
                <div class="presentation-task-review-head">
                  <span class="presentation-task-review-label">
                    {t("presentation.taskReviewTitle")}
                  </span>
                  <span class="presentation-task-review-task" title={review().taskTitle}>
                    {review().taskTitle}
                  </span>
                </div>
                <span class="hint">{t("presentation.taskReviewHint")}</span>
                <div class="presentation-task-review-actions">
                  <button
                    class="btn presentation-task-complete"
                    type="button"
                    disabled={busy()}
                    onClick={() => void answer("submitted", undefined, "complete")}
                  >
                    {t("presentation.taskComplete")}
                  </button>
                  <button
                    class="btn presentation-task-incomplete"
                    type="button"
                    disabled={busy()}
                    onClick={() => void answer("submitted", undefined, "not_complete")}
                  >
                    {t("presentation.taskNotComplete")}
                  </button>
                </div>
              </div>
            )}
          </Show>
        </div>
      </section>

      {/* The same confirmation the terminal uses for a dropped file outside every permitted
          directory and for a file large enough to warn about. Nothing has been copied when
          this opens; declining costs nothing. */}
      <Show when={outsideDrop()}>
        {(pending) => (
          <Modal
            title={pending().outside.length > 0 ? t("drop.title") : t("large.title")}
            subtitle={props.presentation.projectName}
            onClose={() => setOutsideDrop(null)}
            footer={
              <>
                <button
                  class="btn btn-ghost"
                  disabled={attachingField() === pending().fieldId}
                  onClick={() => setOutsideDrop(null)}
                >
                  {t("common.cancel")}
                </button>
                <button
                  class="btn btn-primary"
                  disabled={attachingField() === pending().fieldId}
                  onClick={() => void confirmOutsideDrop()}
                >
                  {attachingField() === pending().fieldId
                    ? t("common.applying")
                    : pending().outside.length > 0
                      ? t("drop.confirm")
                      : t("large.confirm")}
                </button>
              </>
            }
          >
            <div class="stack">
              <Show when={pending().outside.length > 0}>
                <div class="callout callout-warn">{t("drop.risk")}</div>
                <div class="field">
                  <label>{t("drop.files")}</label>
                  <For each={pending().outside}>
                    {(path) => <div class="request-path mono">{path}</div>}
                  </For>
                </div>
              </Show>
              <Show when={pending().large.length > 0}>
                <div class="callout callout-warn">{t("large.body")}</div>
                <div class="field">
                  <label>{t("drop.files")}</label>
                  <For each={pending().large}>
                    {(file) => (
                      <div class="request-path mono">
                        {t("large.fileLine", {
                          name: fileBaseName(file.path),
                          size: Math.max(1, Math.round(file.sizeBytes / (1024 * 1024))),
                        })}
                      </div>
                    )}
                  </For>
                </div>
              </Show>
              <Show when={pending().outside.length > 0}>
                <label class="row-inline small">
                  <input
                    type="checkbox"
                    checked={pending().remember}
                    onChange={(event) =>
                      setOutsideDrop({ ...pending(), remember: event.currentTarget.checked })
                    }
                  />
                  {t("drop.remember")}
                </label>
                <Show when={pending().large.length === 0}>
                  <span class="hint">
                    {t("drop.tempHint", { path: "/tmp/deepsand-incoming" })}
                  </span>
                </Show>
              </Show>
              <Show when={pending().large.length > 0}>
                <span class="hint">{t("large.detail")}</span>
              </Show>
            </div>
          </Modal>
        )}
      </Show>

      <Show when={folderDrop()}>
        {(pending) => (
          <FolderDropDialog
            projectId={props.presentation.projectId}
            paths={pending().paths}
            onInsert={(paths) => appendPaths(pending().fieldId, paths)}
            onClose={() => setFolderDrop(null)}
          />
        )}
      </Show>
    </div>
  );
}

function FullscreenIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" width="16" height="16">
      <path
        d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </svg>
  );
}

function ExitFullscreenIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" width="16" height="16">
      <path
        d="M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5"
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </svg>
  );
}
