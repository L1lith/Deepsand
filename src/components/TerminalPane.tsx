/**
 * The terminal pane.
 *
 * A real xterm.js terminal wired to the PTY that the Rust side keeps inside the
 * container. Two details matter for a full-screen TUI:
 *
 *  * Output arrives base64-encoded and is written as a `Uint8Array`, so the
 *    byte stream is never mangled by UTF-8 decoding at a chunk boundary.
 *  * xterm.js answers terminal queries such as ConPTY's cursor-position request
 *    itself, which is what lets the container's TUI initialise at all.
 */

import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show, untrack } from "solid-js";
import type { JSX } from "solid-js";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import { SearchAddon } from "@xterm/addon-search";
import { WebLinksAddon } from "@xterm/addon-web-links";
import "@xterm/xterm/css/xterm.css";
import * as api from "../lib/api";
import {
  attachFreeTerminal,
  attachTerminal,
  describeError,
  dockerIsNotAnswering,
  refreshSettings,
  restartDocker,
  restartDockerAction,
  selectedProject,
  sessionOperation,
  startFailureHandledByBuildEvent,
  store,
  toast,
} from "../store";
import { t } from "../i18n";
import { dockerDetail, type AttachmentLargeFile } from "../lib/types";
import { RestartDockerControl } from "./RestartDocker";
import { Modal } from "./Dialogs";
import { FolderDropDialog } from "./FolderDropDialog";
import { activeTheme, terminalTheme } from "../lib/theme";

/**
 * The pane's colours come from the active app theme.
 *
 * A copy is assigned on every re-attach as well as at construction, and again whenever the
 * operator changes theme. `reset()` clears the buffer and the parser but *not* the theme:
 * `OSC 10`/`11`/`12` change the theme in place, and a default colour is not something a
 * program resets, so a terminal that was recoloured stayed recoloured for the rest of the
 * process. The backend now filters those sequences before they can arrive (see
 * `TerminalGuard`), and this is what recovers a pane that was recoloured anyway -- switch
 * project, or stop and start, and the colours come back without
 * restarting the app.
 */

/**
 * Highlight colours for the terminal find bar.
 *
 * The addon requires the two overview-ruler colours even though this terminal has no overview
 * ruler; providing them keeps the decoration call honest instead of casting the options.
 */
const SEARCH_DECORATIONS = {
  matchBackground: "#2f3650",
  activeMatchBackground: "#4d6bfe",
  matchOverviewRuler: "#4d6bfe",
  activeMatchColorOverviewRuler: "#ffc857",
};

/** Input types that do not take typed text, so typing should not be aimed at them. */
const NON_TEXT_INPUT_TYPES = new Set([
  "checkbox",
  "radio",
  "button",
  "submit",
  "reset",
  "file",
  "image",
  "range",
  "color",
  "hidden",
]);

/**
 * Whether this element is a text-entry control that should receive typed keys itself.
 *
 * The terminal's own helper textarea is deliberately excluded: that *is* the terminal, and a
 * key aimed at it must go through xterm rather than be relayed a second time.
 */
function isTextEntryElement(element: Element | null): boolean {
  if (!(element instanceof HTMLElement)) return false;
  if (element.classList.contains("xterm-helper-textarea")) return false;
  if (element.isContentEditable) return true;
  if (element instanceof HTMLTextAreaElement) return !element.disabled;
  if (element instanceof HTMLSelectElement) return !element.disabled;
  if (element instanceof HTMLInputElement) {
    return !element.disabled && !NON_TEXT_INPUT_TYPES.has(element.type);
  }
  const role = element.getAttribute("role");
  return role === "textbox" || role === "searchbox" || role === "combobox";
}

/** Whether Space/Enter already mean "press this control" for the focused element. */
function isActivatableElement(element: Element | null): boolean {
  if (!(element instanceof HTMLElement)) return false;
  if (element.matches("button, a[href], summary")) return true;
  if (element instanceof HTMLInputElement) {
    return ["checkbox", "radio", "button", "submit", "reset"].includes(element.type);
  }
  return element.getAttribute("role") === "button";
}

export function TerminalPane(props: { collapsedActions?: JSX.Element }) {
  let host!: HTMLDivElement;
  let term: Terminal | undefined;
  let fit: FitAddon | undefined;
  let searchAddon: SearchAddon | undefined;
  let searchResultsSub: { dispose(): void } | undefined;
  let searchInput: HTMLInputElement | undefined;
  /** The element that had focus before Ctrl+F opened the search bar. */
  let focusBeforeSearch: HTMLElement | null = null;
  // The button state lives in the store now: the header's Run and this one both act on the
  // same project, and when each kept its own copy a failed run could leave this one greyed
  // out for good while the header's was fine. `project.starting` also covers starts the buttons
  // did not initiate, such as the automatic restart after an unexpected exit.
  const busy = () => store.sessionBusy === project()?.id || project()?.starting === true;

  const project = () => selectedProject();

  /** Which of the two terminals in this pane is showing. */
  type TerminalMode = "agent" | "shell";
  const [mode, setMode] = createSignal<TerminalMode>("agent");
  /** True while a plain shell is open in this project's sandbox. */
  const [freeRunning, setFreeRunning] = createSignal(false);
  /** True while the backend is opening a plain shell. */
  const [freeStarting, setFreeStarting] = createSignal(false);

  /** The terminal find bar, toggled by Ctrl+F. */
  const [searchOpen, setSearchOpen] = createSignal(false);
  const [searchQuery, setSearchQuery] = createSignal("");
  const [searchResults, setSearchResults] = createSignal({ index: -1, count: 0 });

  /** True while a dragged file is over the terminal. */
  const [dropping, setDropping] = createSignal(false);
  /** Middle-click autoscroll anchor, relative to the terminal wrapper; null when off. */
  const [autoScroll, setAutoScroll] = createSignal<{ x: number; y: number } | null>(null);
  /** True while something is being copied into the sandbox. */
  const [attaching, setAttaching] = createSignal(false);
  /**
   * Dropped files that need the operator's confirmation first: outside the project's permitted
   * directories, large enough to warn about, or both.
   *
   * They are held here rather than copied: the operator gets to see what is at stake and how
   * large the files are first, and saying no leaves nothing behind. `remember` is the dialog's
   * "don't warn me again" for the outside warning only.
   */
  const [outsideDrop, setOutsideDrop] = createSignal<{
    paths: string[];
    outside: string[];
    large: AttachmentLargeFile[];
    remember: boolean;
  } | null>(null);
  /** Dropped folders waiting for the grant-versus-copy decision. */
  const [folderDrop, setFolderDrop] = createSignal<string[] | null>(null);
  /**
   * True while the "start now" button is starting on the no-tools image.
   *
   * Local rather than `sessionBusy`, because during a build `sessionBusy` already belongs to
   * the Run that is waiting for that build. The skip is a different operation that deliberately
   * takes over from it.
   */
  const [skipping, setSkipping] = createSignal(false);
  /**
   * True while the first keystroke into an idle-paused sandbox is thawing it.
   *
   * The backend does not write the byte until `docker unpause` answers, so this is the window
   * in which the operator's input is being held on purpose rather than delivered. Showing it
   * is what makes "nothing was swallowed" visible instead of a terminal that looks stuck.
   */
  const [waking, setWaking] = createSignal(false);
  let wakingWrites = 0;

  /**
   * What the always-present bar under the terminal says.
   *
   * The bar's height must not depend on which mode is showing; only this text and the controls
   * change. A shell that is closed is a neutral state, not an error: the operator can open it
   * again without restarting the agent.
   */
  const terminalStatusText = () => {
    const current = project();
    if (!current) return "";
    if (waking()) return t("terminal.resuming", { name: current.containerName });
    if (current.idlePaused) return t("terminal.containerIdle", { name: current.containerName });
    if ((current.pendingRequests ?? 0) > 0) {
      return t("terminal.containerHeld", { name: current.containerName });
    }
    if (!current.running) return t("terminal.notRunning", { name: current.name });
    if (mode() === "shell") {
      if (freeStarting()) return t("terminal.shellStarting", { name: current.containerName });
      if (freeRunning()) return t("terminal.shellRunning", { name: current.containerName });
      return t("terminal.shellClosed");
    }
    return t("terminal.containerRunning", { name: current.containerName });
  };

  /**
   * Put text into the CLI's prompt as text.
   *
   * Not bracketed paste, and not xterm's paste either: this terminal is a ConPTY, and the
   * console host consumes the `ESC[200~` / `ESC[201~` markers and the CRs between them. A
   * block sent that way reaches the CLI as one concatenated line -- pasted `alpha\nbeta\ngamma`
   * arrives as `alphabetagamma` -- or, with different timing, as one submit per line.
   *
   * What does survive is LF: the CLI's dispatcher splits control bytes out of a read and maps
   * LF to Ctrl+J, which inserts a newline instead of submitting. So the block is normalised to
   * LF and written as text, with the control characters the CLI's own paste path strips and
   * tabs expanded the way it expands them. It also no longer depends on the terminal's copy of
   * the bracketed-paste mode, which can be missing for a pane that attached late.
   */
  function pasteText(text: string) {
    if (!term || !text) return;
    const normalized = text
      .replace(/\r\n?/g, "\n")
      .replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]/g, "")
      .replace(/\t/g, "    ");
    if (normalized) term.input(normalized);
  }

  /** Whether the terminal pane is the visible tab, rather than a hidden host. */
  function terminalPaneIsVisible(): boolean {
    return !!host && !host.closest(".tab-host-hidden");
  }

  /** Whether a dialog or presentation is laid over the window and owns the keyboard. */
  function overlayOwnsKeyboard(): boolean {
    return document.querySelector(".scrim, .presentation-layer, .folder-drop-layer") !== null;
  }

  /** Run one find, or clear the search selection when the query is empty. */
  function findInTerminal(
    query: string,
    direction: "next" | "previous",
    incremental: boolean,
  ) {
    if (!searchAddon) return;
    if (!query) {
      searchAddon.clearDecorations();
      term?.clearSelection();
      setSearchResults({ index: -1, count: 0 });
      return;
    }
    // The addon reads its colours from `options.decorations`; spreading them at the top
    // level leaves `decorations` undefined, so it neither highlights matches nor fires
    // `onDidChangeResults` -- and the counter then says "No matches" for every query.
    const options = { decorations: SEARCH_DECORATIONS, incremental };
    if (direction === "next") {
      searchAddon.findNext(query, options);
    } else {
      searchAddon.findPrevious(query, { ...options, incremental: false });
    }
  }

  function searchCountLabel(): string {
    if (!searchOpen() || !searchQuery()) return "";
    const { index, count } = searchResults();
    if (count <= 0) return t("terminal.searchEmpty");
    return t("terminal.searchCount", {
      current: index >= 0 ? index + 1 : count,
      total: count,
    });
  }

  /** Open the find bar, remembering where focus was so closing can put it back. */
  function openSearch() {
    if (searchOpen()) return;
    const active = document.activeElement;
    focusBeforeSearch =
      active instanceof HTMLElement &&
      active !== document.body &&
      active !== document.documentElement
        ? active
        : null;
    setSearchOpen(true);
    // Solid updates the DOM synchronously for a signal write, so this usually takes focus
    // immediately; the microtask retries in case the input mounts a tick later.
    searchInput?.focus();
    searchInput?.select();
    queueMicrotask(() => {
      if (document.activeElement !== searchInput) {
        searchInput?.focus();
        searchInput?.select();
      }
      if (searchQuery()) findInTerminal(searchQuery(), "next", false);
    });
  }

  /**
   * Close the find bar and restore focus to where it was before opening, if that element still
   * exists; otherwise focus the terminal, which is the one place a keystroke is always useful.
   */
  function closeSearch(restoreFocus = true) {
    if (!searchOpen()) return;
    setSearchOpen(false);
    searchAddon?.clearDecorations();
    term?.clearSelection();
    setSearchResults({ index: -1, count: 0 });
    const previous = focusBeforeSearch;
    focusBeforeSearch = null;
    if (!restoreFocus) return;
    queueMicrotask(() => {
      if (previous && previous.isConnected) {
        previous.focus({ preventScroll: true });
        if (document.activeElement === previous) return;
      }
      term?.focus();
    });
  }

  function toggleSearch() {
    if (searchOpen()) closeSearch();
    else openSearch();
  }

  onMount(() => {
    term = new Terminal({
      fontFamily:
        'ui-monospace, "SF Mono", "Cascadia Mono", "JetBrains Mono", Menlo, Consolas, monospace',
      fontSize: 13,
      lineHeight: 1.25,
      cursorBlink: true,
      scrollback: 8000,
      allowProposedApi: true,
      // Frutiger Aero leaves the terminal background transparent so the theme's bubbles
      // and backdrop show through; the opaque themes still paint their own background.
      allowTransparency: true,
      theme: terminalTheme(activeTheme()),
    });
    fit = new FitAddon();
    term.loadAddon(fit);
    term.loadAddon(new WebLinksAddon());
    term.open(host);
    searchAddon = new SearchAddon();
    term.loadAddon(searchAddon);
    searchResultsSub = searchAddon.onDidChangeResults((result) => {
      setSearchResults({ index: result.resultIndex, count: result.resultCount });
    });

    // Fit on the next frame, not inline. `onMount` runs while the element exists but
    // may not have its final box yet, and a fit against a box that is too tall leaves
    // xterm believing the whole buffer already fits on screen: the scrollback exists,
    // the wheel does nothing, and resizing anything fixes it. Measuring after layout is
    // what makes the wheel work the first time.
    const firstFit = window.requestAnimationFrame(() => safeFit());

    // Keystrokes go straight to the container.
    const dataSub = term.onData((data) => {
      const current = project();
      if (!current) return;
      // A pending dialog also freezes the sandbox, but typing cannot clear that reason.
      const wasIdle = current.idlePaused && current.pendingRequests === 0;
      if (wasIdle) {
        wakingWrites += 1;
        setWaking(true);
      }
      const write =
        mode() === "shell"
          ? api.writeToFreeShell(current.id, data)
          : api.writeToSession(current.id, data);
      write
        .catch((error) => {
          // Losing a keystroke when the terminal has just exited is expected.
          if (!/no sandbox is running|no plain shell is open/i.test(describeError(error))) {
            toast("warn", t("terminal.couldNotSendInput"), describeError(error));
          }
        })
        .finally(() => {
          if (!wasIdle) return;
          wakingWrites = Math.max(0, wakingWrites - 1);
          if (wakingWrites === 0) setWaking(false);
        });
    });

    // Keep the PTY the same size as the pane. The observer covers the pane's own box
    // changing; the window listener covers the case the observer cannot see, such as
    // the pane being hidden and shown again while the window itself is resized.
    //
    // Both go through one frame's worth of coalescing rather than fitting inside the observer's
    // callback: the observer can fire several times for a single layout, and a fit performed
    // inside that callback is itself a layout change being reported back to it.
    let fitFrame: number | undefined;
    const scheduleFit = () => {
      if (fitFrame !== undefined) return;
      fitFrame = window.requestAnimationFrame(() => {
        fitFrame = undefined;
        safeFit();
      });
    };
    const observer = new ResizeObserver(() => scheduleFit());
    observer.observe(host);
    const onWindowResize = () => scheduleFit();
    window.addEventListener("resize", onWindowResize);

    // Ctrl+V is taken over at the keystroke, not only at the paste event.
    //
    // The CLI inside the sandbox binds Ctrl+V to its own paste-a-picture feature, and it sees
    // the keystroke long before any paste event means anything to it -- which is why plain text
    // pasting is what breaks there. Stopping the keystroke here keeps it out of the PTY
    // entirely, and the clipboard is read here instead: text goes in through xterm's own paste,
    // so bracketed paste and the CLI's input box still behave, while an image or a file is
    // copied into the sandbox and its path typed, which is what the CLI can actually read.
    // Counted rather than flagged: two pastes in quick succession are two separate waits.
    let pending = 0;

    /**
     * Copy the terminal's selection the way an ordinary application does.
     *
     * No selection is a no-op, not an interrupt: that is the point of taking Ctrl+C away from
     * the PTY. The clipboard write is the same call the rest of the window uses.
     */
    async function copySelection() {
      const text = term?.getSelection() ?? "";
      if (!text) return;
      try {
        await navigator.clipboard.writeText(text);
      } catch (error) {
        toast("warn", t("terminal.couldNotCopy"), describeError(error));
      }
    }

    const onKeyDown = (event: KeyboardEvent) => {
      const key = event.key.toLowerCase();

      // Ctrl+Delete and Ctrl+Backspace delete a word. ConPTY does not reliably carry the
      // Ctrl modifier on Delete through to the container, so send the readline/DeepCode
      // bindings that already mean word delete: Alt+D (forward) and Ctrl+W (backward). The
      // DeepCode patch also understands CSI 3;5~ for terminals that preserve the modifier.
      if (event.ctrlKey && !event.altKey && !event.metaKey && key === "delete") {
        event.preventDefault();
        event.stopPropagation();
        term?.input("\x1bd");
        return;
      }
      if (event.ctrlKey && !event.altKey && !event.metaKey && key === "backspace") {
        event.preventDefault();
        event.stopPropagation();
        term?.input("\x17");
        return;
      }

      // The plain shell is a plain terminal: Ctrl+C is SIGINT, and Ctrl+Shift+C is the
      // terminal's conventional copy. The agent's remapping below exists because the CLI
      // binds Ctrl+C, and must not follow the operator into a shell where it would make
      // interrupting a command impossible.
      if (mode() === "shell") {
        if (event.ctrlKey && !event.altKey && !event.metaKey && key === "c") {
          event.preventDefault();
          event.stopPropagation();
          if (event.shiftKey) void copySelection();
          else term?.input("\x03");
        }
        return;
      }

      // Ctrl+C is copy here, never the interrupt. A terminal normally sends 0x03, which is
      // why it stopped the running process; the operator's muscle memory for Ctrl+C is the
      // platform's copy command, so that is what it does now. Ctrl+Shift+C is included on
      // purpose -- it is the terminal's conventional copy shortcut and xterm does not map it
      // to the PTY anyway.
      if (event.ctrlKey && !event.altKey && key === "c") {
        event.preventDefault();
        event.stopPropagation();
        void copySelection();
        return;
      }

      // Ctrl+T takes Ctrl+C's old job: the current Ctrl+C behaviour is preserved here so a
      // runaway process can still be interrupted. Only the plain keystroke, so Ctrl+Shift+T
      // keeps whatever meaning the platform gives it.
      if (event.ctrlKey && !event.altKey && !event.shiftKey && !event.metaKey && key === "t") {
        event.preventDefault();
        event.stopPropagation();
        // Through xterm's own input path, which is the one Ctrl+C used: the same onData
        // handler writes it to the session, and bracketed-paste/mode handling stays in one place.
        term?.input("\x03");
        return;
      }

      // Shift+Enter is a newline, not a submit.
      //
      // A terminal cannot put "shift" into the byte Enter sends, so xterm sends the same CR
      // for both and the CLI submits. The obvious encoding, CSI-u shift+return, is recognised
      // by the CLI only when it is the whole read -- and ConPTY coalesces it with the text just
      // typed, so in practice it is never alone: `abc` + the sequence in one read comes out as
      // `abcdef`, with no newline anywhere. Ctrl+J is the same newline in the same input box,
      // and the CLI's dispatcher splits control bytes out of a batch before parsing, so a bare
      // LF survives being glued to the preceding text. This is the Ctrl+J path, sent as the
      // byte a terminal would send for it.
      if (key === "enter" && event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey) {
        event.preventDefault();
        event.stopPropagation();
        term?.input("\n");
        return;
      }

      const isPaste =
        ((event.ctrlKey || event.metaKey) && !event.altKey && key === "v") ||
        (event.shiftKey && event.key === "Insert");
      if (!isPaste) return;
      // Stopped, but deliberately not cancelled.
      //
      // Stopping it keeps the keystroke out of the PTY, which is the whole point: the CLI
      // binds Ctrl+V to its own paste-a-picture feature, and that binding is what breaks
      // pasting text. Cancelling it would also cancel the browser's own paste event, and that
      // event is the one route to the clipboard that needs no permission and no prompt -- it
      // carries text, images and files alike. So the keystroke is stopped and the paste event
      // is left to arrive.
      event.stopPropagation();
      pending += 1;
      const ticket = pending;
      window.setTimeout(() => {
        // Only if no paste event turned up. Some payloads -- a bare bitmap with no file behind
        // it, on some builds -- do not come through as an event, and for those the clipboard
        // has to be read directly, which is what asks for the permission. Offering the prompt
        // in that case is right; offering it on every paste was the mistake.
        if (pending === ticket) void pasteClipboard();
      }, 250);
    };
    host.addEventListener("keydown", onKeyDown, true);

    /**
     * Window-level keyboard routing for the terminal.
     *
     * Ctrl+F toggles the find bar, whether focus is in the terminal or somewhere else in the
     * main view. Separately, typing while focus is on something that is not a text input aims
     * the keystroke at the terminal: focus moves to xterm and the character is delivered to
     * the PTY. A key aimed at another text input (the search bar, a settings field, a
     * presentation textarea) is left alone so it reaches that input untouched.
     */
    const onWindowKeyDown = (event: KeyboardEvent) => {
      if (
        event.ctrlKey &&
        !event.altKey &&
        !event.metaKey &&
        !event.shiftKey &&
        event.key.toLowerCase() === "f"
      ) {
        if (!terminalPaneIsVisible() || overlayOwnsKeyboard()) return;
        event.preventDefault();
        event.stopPropagation();
        toggleSearch();
        return;
      }
      if (event.isComposing) return;
      const active = document.activeElement;
      // The terminal itself (its helper textarea, accessibility tree, or scrollbar) owns its
      // keys; xterm already handles them, and relaying would send the key twice.
      if (active instanceof Node && host.contains(active)) return;
      // Another text input is focused: leave the event alone so the key reaches it.
      if (isTextEntryElement(active)) return;
      if (!terminalPaneIsVisible() || overlayOwnsKeyboard()) return;
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      const key = event.key;
      const printable = key.length === 1;
      const isBackspace = key === "Backspace";
      const isDelete = key === "Delete";
      const isEnter = key === "Enter";
      if (!printable && !isBackspace && !isDelete && !isEnter) return;
      // Space and Enter already mean "press this control" on a focused button or link.
      if ((key === " " || isEnter) && isActivatableElement(active)) return;
      // Only relay to a terminal that can take input; otherwise a click on a non-input
      // surface followed by typing would raise a toast for every character.
      const current = project();
      const canType = mode() === "shell" ? freeRunning() : current?.running === true;
      if (!canType) return;
      event.preventDefault();
      event.stopPropagation();
      term?.focus();
      term?.input(
        isBackspace ? "\x7f" : isDelete ? "\x1b[3~" : isEnter ? "\r" : key,
      );
    };
    window.addEventListener("keydown", onWindowKeyDown, true);

    // The paste event itself: the context menu's Paste, and any route the browser handles for
    // us rather than for the key handler. Files are attached; text goes through xterm's paste.
    const onPaste = (event: ClipboardEvent) => {
      // Answered by an event, so the fallback above stays quiet.
      pending += 1;
      const files = Array.from(event.clipboardData?.items ?? [])
        .filter((item) => item.kind === "file")
        .map((item) => item.getAsFile())
        .filter((file): file is File => file !== null);
      if (files.length > 0) {
        event.preventDefault();
        event.stopPropagation();
        void attachFiles(files);
        return;
      }
      // Text too, for the routes that do not go through the key handler: the context menu's
      // Paste, and any keyboard route the webview handles itself. Left unhandled it reaches
      // the CLI's own Ctrl+V binding, which is the thing that breaks it.
      const text = event.clipboardData?.getData("text/plain") ?? "";
      if (!text) return;
      event.preventDefault();
      event.stopPropagation();
      pasteText(text);
    };
    host.addEventListener("paste", onPaste, true);

    // Middle-click autoscroll, browser/Windows style: the click pins an anchor and moving the
    // mouse above or below it scrolls the terminal viewport. The event is intercepted in the
    // capture phase so xterm never receives the middle button and cannot start a selection or
    // paste; any later click, Escape or blur stops it.
    let autoScrollFrame = 0;
    let autoScrollPointer = { x: 0, y: 0 };
    let autoScrollAnchor = 0;
    let autoScrollAccumulator = 0;

    function stopAutoScroll() {
      if (autoScrollFrame) window.cancelAnimationFrame(autoScrollFrame);
      autoScrollFrame = 0;
      autoScrollAccumulator = 0;
      setAutoScroll(null);
    }

    function tickAutoScroll() {
      autoScrollFrame = 0;
      if (!autoScroll() || !term) return;
      const delta = autoScrollPointer.y - autoScrollAnchor;
      const deadZone = 10;
      if (Math.abs(delta) > deadZone) {
        const direction = delta > 0 ? 1 : -1;
        const speed = Math.min(3, 0.25 + (Math.abs(delta) - deadZone) / 120);
        autoScrollAccumulator += direction * speed;
        const lines = Math.trunc(autoScrollAccumulator);
        if (lines !== 0) {
          term.scrollLines(lines);
          autoScrollAccumulator -= lines;
        }
      } else {
        autoScrollAccumulator = 0;
      }
      autoScrollFrame = window.requestAnimationFrame(tickAutoScroll);
    }

    function startAutoScroll(clientX: number, clientY: number) {
      const wrap = host.closest(".terminal-wrap") ?? host;
      const rect = wrap.getBoundingClientRect();
      autoScrollPointer = { x: clientX, y: clientY };
      autoScrollAnchor = clientY;
      autoScrollAccumulator = 0;
      setAutoScroll({ x: clientX - rect.left, y: clientY - rect.top });
      autoScrollFrame = window.requestAnimationFrame(tickAutoScroll);
    }

    const onAutoScrollMouseDown = (event: MouseEvent) => {
      if (event.button === 1) {
        const rect = host.getBoundingClientRect();
        const inside =
          event.clientX >= rect.left &&
          event.clientX <= rect.right &&
          event.clientY >= rect.top &&
          event.clientY <= rect.bottom;
        if (inside) {
          event.preventDefault();
          event.stopPropagation();
          if (autoScroll()) stopAutoScroll();
          else startAutoScroll(event.clientX, event.clientY);
          return;
        }
      }
      if (autoScroll()) stopAutoScroll();
    };
    const onAutoScrollMouseMove = (event: MouseEvent) => {
      if (!autoScroll()) return;
      autoScrollPointer = { x: event.clientX, y: event.clientY };
    };
    const onAutoScrollKey = (event: KeyboardEvent) => {
      if (!autoScroll() || event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      stopAutoScroll();
    };
    const onAutoScrollBlur = () => stopAutoScroll();
    window.addEventListener("mousedown", onAutoScrollMouseDown, true);
    window.addEventListener("mousemove", onAutoScrollMouseMove, true);
    window.addEventListener("keydown", onAutoScrollKey, true);
    window.addEventListener("blur", onAutoScrollBlur);

    // Dropped files: Tauri hands over the paths, so the pane has to say whether the drop landed
    // on it. Positions arrive in physical pixels, which is why they are scaled before being
    // compared with a layout rectangle. A drop only belongs to the terminal when the pointer is
    // over the terminal surface itself and no other drop target -- a task attachment zone, or a
    // modal layer -- owns the point.
    const dropBelongsToAnotherTarget = (x: number, y: number): boolean => {
      if (overlayOwnsKeyboard()) return true;
      const element = document.elementFromPoint(x, y);
      return Boolean(element?.closest("[data-drop-owner]"));
    };
    let unlistenDrop: (() => void) | undefined;
    void api
      .onDragDrop((payload) => {
        if (payload.kind === "leave") {
          setDropping(false);
          return;
        }
        const wrap = host.closest(".terminal-wrap") ?? host;
        const rect = wrap.getBoundingClientRect();
        const scale = window.devicePixelRatio || 1;
        const x = payload.x / scale;
        const y = payload.y / scale;
        const inside =
          x >= rect.left &&
          x <= rect.right &&
          y >= rect.top &&
          y <= rect.bottom &&
          !dropBelongsToAnotherTarget(x, y);
        if (payload.kind === "over") {
          setDropping(inside);
          return;
        }
        setDropping(false);
        if (!inside) return;
        void attachDroppedPaths(payload.paths);
      })
      .then((unlisten) => {
        unlistenDrop = unlisten;
      })
      .catch(() => {
        /* A platform without drag-and-drop is not a reason to fail to mount. */
      });

    // The shell has its own exit event. It is not the agent's exit: a closed shell must not
    // make the project look stopped, and a dead container may close both at once.
    let unlistenFreeExit: (() => void) | undefined;
    void api
      .onFreeTerminalExit((payload) => {
        if (payload.projectId !== project()?.id) return;
        setFreeRunning(false);
        if (payload.expected) return;
        if (mode() === "shell") {
          term?.writeln(
            `\x1b[2m${t("terminal.shellExited", { code: payload.code })}\x1b[0m`,
          );
        }
      })
      .then((unlisten) => {
        unlistenFreeExit = unlisten;
      })
      .catch(() => {
        /* The window going away while a shell exits is not an error. */
      });

    onCleanup(() => {
      window.cancelAnimationFrame(firstFit);
      if (fitFrame !== undefined) window.cancelAnimationFrame(fitFrame);
      if (settle !== undefined) window.clearTimeout(settle);
      stopAutoScroll();
      window.removeEventListener("mousedown", onAutoScrollMouseDown, true);
      window.removeEventListener("mousemove", onAutoScrollMouseMove, true);
      window.removeEventListener("keydown", onAutoScrollKey, true);
      window.removeEventListener("blur", onAutoScrollBlur);
      window.removeEventListener("resize", onWindowResize);
      window.removeEventListener("keydown", onWindowKeyDown, true);
      host.removeEventListener("paste", onPaste, true);
      host.removeEventListener("keydown", onKeyDown, true);
      unlistenDrop?.();
      unlistenFreeExit?.();
      observer.disconnect();
      dataSub.dispose();
      searchResultsSub?.dispose();
      term?.dispose();
    });
  });

  /**
   * How long a resize has to stop changing before the sandbox is told about it.
   *
   * Dragging a window edge fires the observer for every pixel, and each fit used to send its
   * own resize. Those arrive out of order, so the PTY could be left at the width of some
   * intermediate frame while the pane showed the final one -- and the sandbox then wrapped
   * its output at a column the pane did not have, which is what made the text unreadable
   * after shrinking the window.
   */
  const RESIZE_SETTLE_MS = 120;
  let settle: number | undefined;
  /** A fit changes layout, and the observer is watching that layout; this breaks the re-entry. */
  let fitting = false;

  /**
   * Match the pane's box: xterm straight away, the sandbox once the box stops moving.
   *
   * Both halves do nothing when there is nothing to do, which is the point. A `fit()` against a
   * box that has not changed still resizes and repaints xterm, and telling the sandbox a size it
   * already has is not a no-op either: a full-screen TUI redraws everything it has when the
   * terminal changes size. Re-fitting on every observer callback in that state is a redraw loop,
   * and it looks like the session scrolling itself over and over -- too fast to read, and
   * impossible to scroll up in, because the output never stops long enough for the viewport to
   * stay where it was put.
   */
  function safeFit() {
    if (!fit || !term || !host) return;
    // A hidden pane has no box, and fitting to zero produces a one-row terminal that
    // then has to be corrected. Doing nothing is correct: the resize observer fires
    // when the pane is shown again.
    if (host.clientWidth === 0 || host.clientHeight === 0) return;

    const proposed = fit.proposeDimensions();
    // xterm has not measured its character cell yet; there is no answer to act on.
    if (!proposed) return;

    if (proposed.rows !== term.rows || proposed.cols !== term.cols) {
      if (!fitting) {
        fitting = true;
        try {
          // Fitting straight away keeps the pane's own wrapping matched to its box while the
          // drag is happening; only the size the sandbox hears about waits for the drag to stop.
          fit.fit();
        } catch {
          /* the pane can be zero-sized during layout; nothing to do */
        } finally {
          fitting = false;
        }
      }
    }

    if (settle !== undefined) window.clearTimeout(settle);
    settle = window.setTimeout(settleResize, RESIZE_SETTLE_MS);
  }

  /**
   * Tell the sandbox the size the pane settled on.
   *
   * Sending a repeat is what this must not do -- see `safeFit` -- but the sandbox still has to be
   * told once per genuine change, including after a restart, when the terminal it is talking to
   * is a new one: the PTY is created at whatever size the start used, not this pane's.
   */
  function settleResize() {
    settle = undefined;
    if (!fit || !term || !host) return;
    if (host.clientWidth === 0 || host.clientHeight === 0) return;

    let changed = false;
    try {
      const proposed = fit.proposeDimensions();
      if (proposed && (proposed.rows !== term.rows || proposed.cols !== term.cols)) {
        fit.fit();
        changed = true;
      }
    } catch {
      /* the pane can be zero-sized during layout; nothing to do */
      return;
    }
    if (changed) {
      // Painting the whole viewport again clears the half-wrapped lines a shrink leaves
      // behind: xterm keeps them until something asks it to draw that part of the buffer.
      term.refresh(0, Math.max(0, term.rows - 1));
    }
    const current = project();
    if (!current) return;
    // The backend drops a size the terminal already has, so this is one call per settle even
    // when nothing moved -- and a call that costs a compare when it is a repeat.
    const resize =
      mode() === "shell"
        ? api.resizeFreeShell(current.id, term.rows, term.cols)
        : api.resizeSession(current.id, term.rows, term.cols);
    void resize.catch(() => undefined);
  }

  /**
   * Make the terminal that is becoming visible paint itself again.
   *
   * `resetKeepingInputModes` erases xterm's copy, but the process inside the PTY still believes
   * its last frame is on screen. A shell redraws its prompt on SIGWINCH and Ink re-renders its
   * whole frame on the same signal; changing the width by one column and restoring it is a real
   * resize both times (the backend deliberately drops a repeat), so this is not the duplicate
   * resize that used to leave a pane repainting forever. The final size is exactly the pane's.
   */
  async function nudgeRepaint(projectId: string, target: TerminalMode) {
    if (!term) return;
    const rows = term.rows;
    const width = term.cols;
    if (rows < 1 || width < 1) return;
    const nudged = width > 1 ? width - 1 : width + 1;
    const resize =
      target === "shell"
        ? api.resizeFreeShell
        : api.resizeSession;
    try {
      await resize(projectId, rows, nudged);
      await new Promise<void>((resolve) => window.setTimeout(resolve, 60));
      // Read the current size again: the operator may have resized the window during the nudge.
      // Restoring the captured width would then leave the PTY at the old size.
      if (term) await resize(projectId, term.rows, term.cols);
    } catch {
      // No shell is open yet, or the session is between restarts. The next real output or fit
      // will paint; a failed nudge is not an operator-facing error.
    }
  }

  /**
   * Clear the pane without losing the modes the program set.
   *
   * `reset()` clears the DEC private modes along with the buffer and the parser. The program on
   * the other side of the PTY asks for those once, when its prompt mounts, and cannot be asked
   * again from here -- so a reset in the middle of a session silently turns them off, and the
   * loss stays invisible until input is next encoded differently. Bracketed paste is the one
   * that matters most: with it off xterm sends every pasted newline as Enter, so a pasted block
   * arrives as one submitted message per line. Focus reporting is the other input-shaping mode
   * the CLI asks for. Both are restored as xterm's own state; nothing is sent to the sandbox.
   */
  function resetKeepingInputModes() {
    if (!term) return;
    const bracketedPaste = term.modes.bracketedPasteMode;
    const sendFocus = term.modes.sendFocusMode;
    term.reset();
    if (bracketedPaste) term.write("\x1b[?2004h");
    if (sendFocus) term.write("\x1b[?1004h");
  }

  /**
   * How many of the build's lines have been written to the terminal.
   *
   * The build log used to live only in the Activity tab's panel, which is the wrong place to be
   * looking when you have just pressed Run and a terminal is what you are watching. These are
   * the same lines, written before the PTY exists; when it does, its output carries on below
   * them, so the whole thing reads as one session: the tools, then DeepCode.
   */
  let mirrored = 0;
  let mirroring = false;

  createEffect(() => {
    const lines = store.buildLog;
    const building = store.building;

    if (!building) {
      // The next build starts its log over; so does the count of what has been shown.
      if (lines.length === 0) {
        mirrored = 0;
        mirroring = false;
      }
      return;
    }
    if (!term) return;
    if (lines.length < mirrored) mirrored = 0;

    if (!mirroring) {
      // A previous run's scrollback is not what this is about, and the tools being installed are
      // the only thing worth reading until they are done. The input modes are kept: a rebuild
      // can start while a session is still attached, and the CLI will not ask for them again.
      resetKeepingInputModes();
      term.writeln(`\x1b[2m${t("terminal.toolsTerminalLine")}\x1b[0m`);
      mirrored = 0;
      mirroring = true;
    }
    for (let index = mirrored; index < lines.length; index += 1) {
      // Dim: this is the install talking, not the agent.
      term.writeln(`\x1b[2m${lines[index] ?? ""}\x1b[0m`);
    }
    mirrored = lines.length;
  });

  /**
   * The selected project's id, as a value that only changes on a real switch.
   *
   * This used to be read straight from `project()`, which tracks the whole `projects` array.
   * That array is replaced on every `refreshProjects()`, and a refresh arrives on ordinary
   * events -- a session status change, a broker answer, a container sweep, Docker coming back.
   * So a routine refresh re-ran the effect below, and `term.reset()` wiped the screen behind a
   * TUI that was still running. Ink tracks how many lines it has written and moves the cursor
   * up that many on the next frame; with the buffer cleared underneath it that arithmetic lands
   * in the wrong place, and every repaint scrolls instead of overwriting. From the outside that
   * is the session scrolling itself over and over, too fast to read.
   *
   * A memo compares with `===`, so a new array holding the same selected project keeps the same
   * id and does not notify the effect: that is not a project switch and must not touch the
   * terminal.
   */
  const selectedProjectId = createMemo(() => project()?.id);

  // Recolour xterm in place when the theme changes; this is a palette change, not a reset.
  createEffect(() => {
    const theme = activeTheme();
    if (!term) return;
    term.options.theme = terminalTheme(theme);
  });

  createEffect(() => {
    const projectId = selectedProjectId();
    const activeMode = mode();
    if (!term) return;
    // Put the theme back before the buffer is used again. `reset()` does not do it, and a
    // pane recoloured by a sequence from before this guard existed would otherwise stay
    // recoloured. Assigning the theme is what makes Stop/Run and a project switch a way
    // back, rather than an app restart.
    term.options.theme = terminalTheme(activeTheme());
    // Keep the modes on a switch too: the project being switched to may already have a CLI
    // running, and it asked for bracketed paste on a screen this reset is about to erase.
    resetKeepingInputModes();
    // A new terminal buffer has nothing to do with the old search; close the find bar without
    // stealing focus back to whatever was focused before it was opened.
    setSearchOpen(false);
    setSearchQuery("");
    setSearchResults({ index: -1, count: 0 });
    searchAddon?.clearDecorations();
    focusBeforeSearch = null;
    if (!projectId) return;

    const detach =
      activeMode === "shell"
        ? attachFreeTerminal(projectId, (bytes) => term?.write(bytes))
        : attachTerminal(projectId, (bytes) => term?.write(bytes));
    onCleanup(detach);

    // A session that was already running asked for the input modes before this pane could
    // hear it: a resume on launch, or a terminal that was reset after the CLI started. The
    // program cannot ask twice, and bracketed paste is the one that decides whether a pasted
    // block is one insertion or one Enter per line. `untrack` keeps this from becoming a
    // dependency on the project list -- that is what made every refresh reset the pane.
    if (untrack(() => project()?.running ?? false)) {
      term.write("\x1b[?2004h");
      if (activeMode === "agent") term.write("\x1b[?1004h");
    }

    // The reset erased xterm's copy, so the process must be asked to paint again. A TUI
    // re-renders on SIGWINCH and readline redraws its prompt; `nudgeRepaint` performs a real
    // one-column resize and restores the exact size afterwards. Calling `safeFit` alone was a
    // no-op whenever the pane had not changed size -- which is every mode switch -- and left
    // the returning agent as a blank cursor.
    window.setTimeout(() => {
      safeFit();
      void nudgeRepaint(projectId, activeMode);
    }, 30);
  });

  // A shell belongs to a project, not to the component. Re-read whether one is already open
  // when the selected project changes, so switching back to a project does not lose it.
  createEffect(() => {
    const projectId = selectedProjectId();
    if (!projectId) {
      setFreeRunning(false);
      return;
    }
    void api
      .freeShellStatus(projectId)
      .then((status) => setFreeRunning(status.running))
      .catch(() => setFreeRunning(false));
  });

  /** Switch the pane between the agent and the project's plain shell. */
  function switchMode(next: TerminalMode) {
    if (mode() === next) return;
    setMode(next);
    if (next === "shell" && untrack(() => project()?.running ?? false)) {
      void ensureFreeShell(true);
    }
    window.setTimeout(() => safeFit(), 30);
  }

  /**
   * Open the plain shell if it is not already open.
   *
   * `start_free_shell` is idempotent, but two calls before the first answers would both spawn a
   * `docker exec`; `freeStarting` is the one gate for this component.
   */
  async function ensureFreeShell(force = false) {
    const current = project();
    if (!current || freeStarting() || (!force && (!current.running || freeRunning()))) return;
    setFreeStarting(true);
    try {
      const status = await api.startFreeShell(current.id);
      setFreeRunning(status.running);
      if (!status.running) {
        toast("warn", t("terminal.shellFailed"), t("terminal.shellClosed"));
      }
      window.setTimeout(() => safeFit(), 120);
    } catch (error) {
      toast("error", t("terminal.shellFailed"), describeError(error));
    } finally {
      setFreeStarting(false);
    }
  }

  /**
   * Report a failed start, with an action when the failure was Docker not answering.
   *
   * `restartDockerAction` is the same restart-and-retry the callout offers; attaching it to the
   * error box means the operator does not have to find the callout on a tab they may have left.
   */
  function toastStartFailure(error: unknown, current: { id: string; name: string }) {
    if (startFailureHandledByBuildEvent(error)) return;
    const body = describeError(error);
    toast(
      "error",
      t("terminal.startFailed"),
      body,
      dockerIsNotAnswering(error)
        ? restartDockerAction(current.id, current.name, () =>
            window.setTimeout(() => safeFit(), 120),
          )
        : undefined,
    );
  }

  async function run() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        const status = await api.startSession(current.id, true);
        // A start that was waiting for a build can be superseded by "Start now without
        // tools". It returns the current status rather than an error; saying "Started" for
        // a sandbox this attempt did not start would be a lie.
        if (status.running) {
          toast("ok", t("app.started", { name: current.name }));
          window.setTimeout(() => {
            safeFit();
            if (mode() === "shell") void ensureFreeShell(true);
          }, 160);
        }
      } catch (error) {
        toastStartFailure(error, current);
      }
    });
  }

  /**
   * Start now, with the tools built behind the session rather than in front of it.
   *
   * The same shape as `run`, deliberately: the button state, the toast and the fit all have to
   * behave the same way, and a second path that skipped one of them is how a button ends up
   * looking broken.
   */
  async function runWithoutTools() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        const status = await api.startSessionWithoutTools(current.id);
        if (status.running) {
          toast("ok", t("terminal.startingBackground", { name: current.name }), t("terminal.installingInBackground"));
          window.setTimeout(() => {
            safeFit();
            if (mode() === "shell") void ensureFreeShell(true);
          }, 160);
        }
      } catch (error) {
        toastStartFailure(error, current);
      }
    });
  }

  /**
   * Keep the build, but do not make the operator wait for it.
   *
   * Deliberately outside `sessionOperation`: the busy state belongs to the Run that is waiting
   * for the build, and that Run is exactly what this takes over from. The backend's start clock
   * makes the waiting Run return without starting a second sandbox, and the build it started
   * keeps going, so its tools are copied in when they are ready.
   */
  async function skipToolBuild() {
    const current = project();
    if (!current || skipping()) return;
    setSkipping(true);
    try {
      const status = await api.startSessionWithoutTools(current.id);
      if (status.running) {
        toast(
          "ok",
          t("terminal.startingBackground", { name: current.name }),
          t("terminal.toolsCopiedWhenReady"),
        );
        window.setTimeout(() => {
          safeFit();
          if (mode() === "shell") void ensureFreeShell(true);
        }, 160);
      }
    } catch (error) {
      toastStartFailure(error, current);
    } finally {
      setSkipping(false);
    }
  }

  async function stop() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        await api.stopSession(current.id);
        setFreeRunning(false);
      } catch (error) {
        toast("error", t("terminal.stopped"), describeError(error));
      }
    });
  }

  /**
   * Restart Docker's engine — including the WSL2 distro it runs in — and start the project
   * again.
   *
   * The last resort for a wedged runtime, and the reason it is worth a button: `docker create`
   * and `docker cp` keep answering while `docker start` hangs, so nothing done to the
   * *containers* can help; only restarting the engine can. That ends every container on this
   * machine, so it happens only after the operator confirms, and it re-runs the launch they
   * were trying to do rather than leaving them to press Run again.
   */
  async function restartDockerAndRetry() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        await restartDocker();
        await api.startSession(current.id, true);
        toast("ok", t("terminal.restartedDocker", { name: current.name }));
        window.setTimeout(() => safeFit(), 120);
      } catch (error) {
        if (!startFailureHandledByBuildEvent(error)) {
          toast("error", t("app.couldNotRestartDocker"), describeError(error));
        }
      }
    });
  }

  /* ----------------------------------------------------------------------- */
  /* Attachments                                                             */
  /* ----------------------------------------------------------------------- */

  /** Matches the backend's limit, so the refusal is immediate rather than after a long read. */
  const ATTACH_LIMIT_BYTES = 25 * 1024 * 1024;

  /**
   * A file's bytes as base64, in chunks.
   *
   * `String.fromCharCode(...bytes)` on a whole screenshot is a stack overflow, which is a
   * memorable way to fail to paste a picture.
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

  function reportProblems(problems: string[]) {
    if (problems.length === 0) return;
    toast("warn", t("terminal.someAttachFailed"), problems.join("\n"));
  }

  /** Type the paths into the session, the same way typing would. */
  function insertPaths(paths: string[]) {
    const current = project();
    if (!current || paths.length === 0) return;
    // A trailing space so typing carries on after it, and no quoting: this goes into the CLI's
    // input box, not into a shell.
    void api
      .writeToSession(current.id, `${paths.join(" ")} `)
      .catch((error) => toast("error", t("terminal.couldNotTypePath"), describeError(error)));
  }

  /**
   * Read the clipboard and put it into the session.
   *
   * Text goes through `pasteText`, which sends the block as LF-terminated text: this terminal
   * is a ConPTY, which does not carry the bracketed-paste markers through, so a marker-based
   * paste arrives as one line or as one submit per line. A screenshot arrives as bytes with no
   * path at all, so it becomes a file named for its type, is copied into the sandbox, and its
   * sandbox path is typed.
   */
  async function pasteClipboard() {
    const current = project();
    if (!current) return;
    try {
      const items = await navigator.clipboard.read();
      const files: File[] = [];
      let text = "";
      for (const item of items) {
        const imageType = item.types.find((type) => type.startsWith("image/"));
        if (imageType) {
          const blob = await item.getType(imageType);
          const extension = imageType.split("/")[1] || "png";
          files.push(new File([blob], `pasted-image.${extension}`, { type: imageType }));
          continue;
        }
        if (item.types.includes("text/plain")) {
          text += await (await item.getType("text/plain")).text();
        }
      }
      if (files.length > 0) {
        await attachFiles(files);
        return;
      }
      if (text) {
        pasteText(text);
        return;
      }
      toast(
        "warn",
        t("terminal.nothingToPaste"),
        t("terminal.nothingToPasteBody"),
      );
    } catch (error) {
      console.warn("the clipboard could not be read", error);
      // A refusal is a question the operator has to answer, not a fault: saying "could not
      // paste" for it left them with nothing to act on when the answer was one click away.
      const refused =
        error instanceof DOMException &&
        (error.name === "NotAllowedError" || error.name === "SecurityError");
      if (refused) {
        toast(
          "warn",
          t("terminal.clipboardPermission"),
          t("terminal.clipboardPermissionBody"),
        );
        return;
      }
      toast(
        "warn",
        t("terminal.couldNotReadClipboard"),
        t("terminal.couldNotReadClipboardBody"),
      );
    }
  }

  /**
   * Put clipboard files inside the sandbox and type where they went.
   *
   * A pasted image arrives with no path of its own -- the webview hands over bytes and a
   * guess at a name -- so the bytes are copied in through the app, which is the only thing here
   * that talks to Docker. The path typed back is the sandbox's, because that is what the CLI
   * and the agent can read.
   */
  async function attachFiles(files: File[]) {
    const current = project();
    if (!current || attaching()) return;
    setAttaching(true);
    const paths: string[] = [];
    const problems: string[] = [];
    try {
      for (const file of files) {
        const name = file.name || "pasted";
        if (file.size > ATTACH_LIMIT_BYTES) {
          problems.push(
            t("terminal.attachTooLarge", {
              name,
              size: Math.round(file.size / (1024 * 1024)),
              limit: ATTACH_LIMIT_BYTES / (1024 * 1024),
            }),
          );
          continue;
        }
        try {
          const view = await api.attachBytes(current.id, name, await fileToBase64(file));
          paths.push(...view.paths);
          problems.push(...view.problems);
        } catch (error) {
          problems.push(describeError(error));
        }
      }
      insertPaths(paths);
      reportProblems(problems);
    } finally {
      setAttaching(false);
    }
  }

  /**
   * Attach dropped paths.
   *
   * What the sandbox can already see -- the workspace or a granted directory -- is typed in
   * as its mount path. Anything from outside is not copied on the first call: the host
   * returns it separately, and this asks before anything is written anywhere.
   */
  async function attachDroppedPaths(paths: string[]) {
    const current = project();
    if (!current || paths.length === 0 || attaching()) return;
    setAttaching(true);
    try {
      const view = await api.attachPaths(current.id, paths, false);
      insertPaths(view.paths);
      reportProblems(view.problems);
      if (view.outside.length > 0 || view.large.length > 0) {
        // One dialog for both questions: a large file from outside is confirmed once, not
        // twice, and a mixed drop collects every file that is waiting.
        const pending = Array.from(
          new Set([...view.outside, ...view.large.map((file) => file.path)]),
        );
        setOutsideDrop({
          paths: pending,
          outside: view.outside,
          large: view.large,
          remember: false,
        });
      }
      if (view.folders.length > 0) setFolderDrop(view.folders);
    } catch (error) {
      toast("error", t("terminal.couldNotAttach"), describeError(error));
    } finally {
      setAttaching(false);
    }
  }

  /** The operator confirmed the outside warning and/or the large-file warning. */
  async function confirmOutsideDrop() {
    const pending = outsideDrop();
    const current = project();
    if (!pending || !current) return;
    setAttaching(true);
    try {
      const settings = store.settings;
      // Never saved from a partial object: `set_settings` takes the whole document, so
      // spreading `null` here would write a defaulted one over the operator's configuration.
      if (pending.remember && settings?.warn_on_outside_drops) {
        // The toggle is a global setting, not a property of this drop: it says "I know what
        // this means", and should hold for the next project too.
        await api.setSettings({ ...settings, warn_on_outside_drops: false });
        await refreshSettings();
      }
      // Both confirmations travel together: the dialog showed both questions and the operator
      // answered both by pressing its one primary button.
      const view = await api.attachPaths(current.id, pending.paths, true, true);
      insertPaths(view.paths);
      reportProblems(view.problems);
      setOutsideDrop(null);
    } catch (error) {
      toast("error", t("terminal.couldNotAttach"), describeError(error));
    } finally {
      setAttaching(false);
    }
  }

  return (
    <div class="panel-flush">
      <div class="terminal-wrap" classList={{ "terminal-dropping": dropping() }}>
        <div class="terminal-host" ref={host} />
        <Show when={autoScroll()}>
          {(point) => (
            <div
              class="terminal-autoscroll-indicator"
              style={{ left: `${point().x}px`, top: `${point().y}px` }}
              aria-label={t("terminal.autoscrollHint")}
              title={t("terminal.autoscrollHint")}
            >
              <span aria-hidden="true">↕</span>
            </div>
          )}
        </Show>
        <Show when={!project()?.running}>
          <div class="terminal-overlay">
            <Show
              when={project()}
              fallback={
                <>
                  <h3>{t("terminal.noProject")}</h3>
                  <p>{t("terminal.createProject")}</p>
                </>
              }
            >
              {(current) => (
                <>
                  <h3>{t("terminal.notRunning", { name: current().name })}</h3>
                  <Show when={!current().workspaceExists}>
                    <div class="callout callout-danger">
                      {t("terminal.workspaceMissing", { path: current().rootDir })}
                    </div>
                  </Show>
                  {/* Only once the answer is in: this used to fire during the first
                      moments of every launch, when the question had not been asked. */}
                  <Show when={store.info?.docker && !store.info.docker.available}>
                    <Show
                      when={store.info?.docker?.stopped || store.info?.docker?.idle_sleep}
                      fallback={
                        <div class="callout callout-danger">
                          <p>
                            {store.info?.docker?.detail
                              ? dockerDetail(store.info.docker.detail)
                              : t("terminal.dockerUnreachable")}
                          </p>
                          {/* Only Docker Desktop can be restarted this way. The daemon being
                              wedged is the state this shows, and `docker create` answering
                              while `docker start` hangs is precisely the one a container-only
                              fix cannot reach. */}
                          <Show
                            when={store.info?.docker?.desktop}
                            fallback={<p class="hint">{t("terminal.startDocker")}</p>}
                          >
                            <RestartDockerControl
                              busy={busy()}
                              confirmLabel={t("terminal.restartDockerAndRetry")}
                              onConfirm={() => void restartDockerAndRetry()}
                            />
                          </Show>
                        </div>
                      }
                    >
                      {/* Stopped or asleep is not an error; the Run button below starts it. */}
                      <p class="hint">
                        {store.info?.docker?.stopped
                          ? t("terminal.dockerStopped")
                          : dockerDetail(store.info?.docker?.detail ?? "")}
                      </p>
                    </Show>
                  </Show>
                  <Show
                    when={store.info?.docker?.available && !store.info.docker.image_present}
                  >
                    <div class="callout callout-warn">
                      {t("terminal.imageNotBuilt", { image: store.info?.settings.image ?? "" })}
                    </div>
                  </Show>
                  <Show when={mode() === "shell"}>
                    <p class="hint">
                      {t("terminal.shellNeedsSandbox", { name: current().name })}
                    </p>
                  </Show>
                  <p>
                    {t("terminal.runsInside", {
                      rootDir: current().rootDir,
                      extra:
                        current().grantCount > 0
                          ? t(
                              current().grantCount === 1
                                ? "terminal.sharedDirectory"
                                : "terminal.sharedDirectories",
                              { count: current().grantCount },
                            )
                          : "",
                    })}
                  </p>
                  <Show
                    when={!store.building}
                    fallback={
                      <>
                        <p class="hint">{t("terminal.installingTools")}</p>
                        <button
                          class="btn"
                          disabled={skipping()}
                          title={t("terminal.startNowTitle")}
                          onClick={() => void skipToolBuild()}
                        >
                          {skipping() ? t("common.starting") : t("terminal.startNowWithoutTools")}
                        </button>
                      </>
                    }
                  >
                    <button class="btn btn-primary" disabled={busy()} onClick={() => void run()}>
                      {/* A disabled button that says nothing is indistinguishable from a broken
                          one, which is what this looked like while it waited for an answer that
                          never came. */}
                      {busy() ? t("common.starting") : t("terminal.runProject")}
                    </button>
                    <button
                      class="btn"
                      disabled={busy()}
                      title={t("terminal.startWithoutToolsTitle")}
                      onClick={() => void runWithoutTools()}
                    >
                      {t("terminal.startWithoutTools")}
                    </button>
                  </Show>
                </>
              )}
            </Show>
          </div>
        </Show>

        {/* The terminal find bar. Absolute so opening it does not change the terminal's rows or
            send a SIGWINCH to whatever TUI is drawing; it floats over the top-right corner. */}
        <Show when={searchOpen()}>
          <div class="terminal-search" role="search">
            <input
              ref={(element) => {
                searchInput = element;
              }}
              class="terminal-search-input"
              type="text"
              spellcheck={false}
              autocomplete="off"
              aria-label={t("terminal.searchPlaceholder")}
              placeholder={t("terminal.searchPlaceholder")}
              value={searchQuery()}
              onInput={(event) => {
                const value = event.currentTarget.value;
                setSearchQuery(value);
                findInTerminal(value, "next", true);
              }}
              onKeyDown={(event) => {
                if (event.key === "Escape") {
                  event.preventDefault();
                  event.stopPropagation();
                  closeSearch();
                  return;
                }
                if (event.key === "Enter") {
                  event.preventDefault();
                  event.stopPropagation();
                  findInTerminal(searchQuery(), event.shiftKey ? "previous" : "next", false);
                }
              }}
            />
            <span class="terminal-search-count" aria-live="polite">
              {searchCountLabel()}
            </span>
            <button
              type="button"
              class="terminal-search-btn"
              disabled={!searchQuery()}
              aria-label={t("terminal.searchPrevious")}
              title={t("terminal.searchPrevious")}
              onClick={() => findInTerminal(searchQuery(), "previous", false)}
            >
              ↑
            </button>
            <button
              type="button"
              class="terminal-search-btn"
              disabled={!searchQuery()}
              aria-label={t("terminal.searchNext")}
              title={t("terminal.searchNext")}
              onClick={() => findInTerminal(searchQuery(), "next", false)}
            >
              ↓
            </button>
            <button
              type="button"
              class="terminal-search-btn"
              aria-label={t("terminal.searchClose")}
              title={t("terminal.searchClose")}
              onClick={() => closeSearch()}
            >
              ×
            </button>
          </div>
        </Show>
      </div>
      <Show when={dropping() || attaching()}>
        <div class="terminal-drop-hint">{attaching() ? t("terminal.attaching") : t("terminal.dropToAttach")}</div>
      </Show>

      {/*
       * Always rendered, and therefore always the same height.
       *
       * This bar used to exist only while the session was running. It appeared *after* the PTY
       * had been created, took 45px away from the terminal (three rows at the default font
       * size), and left the TUI drawing a three-rows-too-tall frame in a pane that had just
       * shrunk -- every repaint scrolled instead of overwriting. The fix is not to remove the
       * information: it is to make its footprint independent of `running`, so the pane has the
       * same box before and after a start. The stopped state gets the same bar with a Run, the
       * running state the container name and a Stop. The text is `nowrap` + ellipsis so a
       * longer translation cannot wrap the bar into a second line and change the height again.
       */}
      <div
        class="queue-note"
        classList={{ "queue-note-idle": project()?.idlePaused === true || waking() }}
      >
        <Show when={props.collapsedActions}>
          <div class="queue-note-leading">{props.collapsedActions}</div>
        </Show>
        <span
          class="queue-note-status"
          title={
            waking()
              ? undefined
              : project()?.running && (project()?.pendingRequests ?? 0) > 0
                ? t("terminal.heldTitle")
                : project()?.idlePaused
                  ? t("terminal.idleTitle")
                  : undefined
          }
        >
          {terminalStatusText()}
        </span>
        <div class="row-inline">
          <div class="terminal-mode" role="group" aria-label={t("terminal.modeHint")}>
            <button
              class="btn btn-sm"
              classList={{ "terminal-mode-on": mode() === "agent" }}
              disabled={!project()}
              onClick={() => switchMode("agent")}
            >
              {t("terminal.modeAgent")}
            </button>
            <button
              class="btn btn-sm"
              classList={{ "terminal-mode-on": mode() === "shell" }}
              disabled={!project()}
              onClick={() => switchMode("shell")}
            >
              {t("terminal.modeShell")}
            </button>
          </div>
          <Show when={mode() === "shell" && project()?.running && !freeRunning()}>
            <button
              class="btn btn-sm"
              disabled={freeStarting()}
              onClick={() => void ensureFreeShell()}
            >
              {freeStarting() ? t("common.starting") : t("terminal.openShell")}
            </button>
          </Show>
          <Show
            when={project()?.running}
            fallback={
              <button class="btn btn-sm btn-primary" disabled={busy()} onClick={() => void run()}>
                {busy() ? t("common.starting") : t("app.run")}
              </button>
            }
          >
            <button class="btn btn-sm" disabled={busy()} onClick={() => void stop()}>
              {busy() ? t("common.stopping") : t("app.stop")}
            </button>
          </Show>
        </div>
      </div>

      {/* The operator dropped files that need a decision before the host copies them: outside
          the project's folders, large enough to warn about, or both. Nothing has been copied
          yet, and saying no leaves nothing behind. */}
      <Show when={outsideDrop()}>
        {(pending) => (
          <Modal
            title={pending().outside.length > 0 ? t("drop.title") : t("large.title")}
            subtitle={project()?.name ?? ""}
            onClose={() => setOutsideDrop(null)}
            footer={
              <>
                <button class="btn btn-ghost" disabled={attaching()} onClick={() => setOutsideDrop(null)}>
                  {t("common.cancel")}
                </button>
                <button class="btn btn-primary" disabled={attaching()} onClick={() => void confirmOutsideDrop()}>
                  {attaching()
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
                          name: file.path.split(/[\\/]/).filter(Boolean).pop() ?? file.path,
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
                  <span class="hint">{t("drop.tempHint", { path: "/tmp/deepsand-incoming" })}</span>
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
        {(paths) => (
          <FolderDropDialog
            projectId={project()?.id ?? ""}
            paths={paths()}
            onInsert={insertPaths}
            onClose={() => setFolderDrop(null)}
          />
        )}
      </Show>
    </div>
  );
}
