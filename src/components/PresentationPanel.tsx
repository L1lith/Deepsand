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
import type { PresentationActionView, PresentationView } from "../lib/types";
import { describeError, presentationFor, selectedProject, toast } from "../store";
import { t } from "../i18n";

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
  const buttonActions = createMemo(() =>
    props.presentation.actions.filter((action) => action.kind === "button"),
  );

  function setValue(action: PresentationActionView, value: string) {
    setValues((current) => ({ ...current, [action.id]: value }));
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

  async function answer(status: "submitted" | "closed" | "blocked", actionId?: string) {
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

          <Show when={textActions().length > 0}>
            <div class="presentation-fields">
              <For each={textActions()}>
                {(action) => (
                  <label class="field">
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
                  </label>
                )}
              </For>
              <p class="hint">{t("presentation.inputWarning")}</p>
            </div>
          </Show>

          <Show when={buttonActions().length > 0 || textActions().length > 0}>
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
              <Show when={buttonActions().length === 0 && textActions().length > 0}>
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
        </div>
      </section>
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
