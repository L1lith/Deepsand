/**
 * The application shell.
 *
 * Layout: a project sidebar, a header with the sandbox controls, and three tabs
 * (terminal, permissions, activity). Permission requests are surfaced as a modal
 * regardless of which tab is open, because they are time-boxed by the model's
 * own tool-call timeout.
 */

import { createEffect, createMemo, createSignal, For, on, onCleanup, onMount, Show } from "solid-js";
import * as api from "./lib/api";
import { baseName, formatBytes } from "./lib/format";
import { dockerDetail, networkLabel, type ProjectDiskUsage } from "./lib/types";
import { hasChosenLanguage, t } from "./i18n";
import {
  bootstrap,
  cancelBuild,
  describeError,
  moveProject,
  dockerIsNotAnswering,
  refreshProjectData,
  restartDocker,
  restartDockerAction,
  revealProjectDir,
  startDocker,
  selectProject,
  selectedProject,
  startFailureHandledByBuildEvent,
  sessionOperation,
  store,
  toast,
  wireEvents,
} from "./store";
import { ActivityPanel } from "./components/ActivityPanel";
import { PresentationPanel } from "./components/PresentationPanel";
import { EffortSwitch, ModelSelect, ToolsPanel } from "./components/ToolsPanel";
import { SecretsPanel } from "./components/SecretsPanel";
import { BuildProgress } from "./components/BuildProgress";
import { DeepSeekPricingBadge } from "./components/DeepSeekPricingBadge";
import { PermissionsPanel } from "./components/PermissionsPanel";
import { TerminalPane } from "./components/TerminalPane";
import { RestartDockerControl } from "./components/RestartDocker";
import { LinkContextMenu } from "./components/LinkMenu";
import { LanguageOnboarding } from "./components/LanguagePicker";
import {
  HostWarningDialog,
  NewProjectDialog,
  PermissionDialog,
  ProjectSettingsDialog,
  RenameProjectDialog,
  SettingsDialog,
  Toasts,
} from "./components/Dialogs";

type Tab = "terminal" | "permissions" | "tools" | "secrets" | "activity";

/**
 * The sidebar's hidden state, remembered per window.
 *
 * A UI preference rather than a project setting: it belongs to this window, and putting it in
 * the state file would make every launch wait on the backend to know where to put the sidebar.
 * Storage can be denied; the answer is then simply "shown".
 */
const SIDEBAR_HIDDEN_KEY = "deepsand.sidebar.hidden";

function sidebarStartsHidden(): boolean {
  try {
    return window.localStorage.getItem(SIDEBAR_HIDDEN_KEY) === "1";
  } catch {
    return false;
  }
}

/**
 * The one sidebar control, in the two places it is needed.
 *
 * In the project header it is a flex item beside the title, so the two share a line and a
 * vertical centre and neither can drift when the header wraps. With no project there is no
 * header, so it floats in the same corner of the main area instead.
 */
function SidebarToggle(props: { hidden: boolean; floating?: boolean; onToggle: () => void }) {
  return (
    <button
      class="btn btn-ghost btn-sm sidebar-toggle"
      classList={{ "sidebar-toggle-floating": props.floating }}
      aria-label={props.hidden ? t("app.showSidebar") : t("app.hideSidebar")}
      aria-expanded={!props.hidden}
      aria-controls="project-sidebar"
      title={props.hidden ? t("app.showSidebarTitle") : t("app.hideSidebarTitle")}
      onClick={props.onToggle}
    >
      <span aria-hidden="true">☰</span>
    </button>
  );
}

/** The sidebar's power control: a real exit, not a window hide. */
function PowerIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" width="16" height="16">
      <path
        d="M12 3v9M6.2 6.2a8 8 0 1 0 11.6 0"
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
        stroke-linecap="round"
      />
    </svg>
  );
}

export default function App() {
  const [tab, setTab] = createSignal<Tab>("terminal");
  const [showNewProject, setShowNewProject] = createSignal(false);
  const [showSettings, setShowSettings] = createSignal(false);
  const [showProjectSettings, setShowProjectSettings] = createSignal(false);
  /**
   * The host-compatibility warning: `store.hostHealth` is fetched after the first paint, so
   * this starts false and becomes true when the answer says the Windows build is below Docker
   * Desktop's minimum. "Don't show this again" is stored in settings; closing with Continue
   * only dismisses it for this launch.
   */
  const [hostWarningClosed, setHostWarningClosed] = createSignal(false);
  const showHostWarning = () =>
    !hostWarningClosed() &&
    store.settings?.warn_on_unsupported_windows !== false &&
    store.hostHealth?.dockerDesktopSupported === false;
  /** The project being dragged, and the row it is over, so the drop shows before it lands. */
  const [dragId, setDragId] = createSignal<string | null>(null);
  /** The row under the pointer, and which side the dragged project would land on it. */
  const [over, setOver] = createSignal<{ id: string; below: boolean } | null>(null);
  /** The right-click menu: which project it is about, and where the pointer opened it. */
  const [menu, setMenu] = createSignal<{ projectId: string; x: number; y: number } | null>(null);
  /** Whether the host's `code` command is on PATH; the menu offers Open with Code only then. */
  const [codeAvailable, setCodeAvailable] = createSignal(false);
  /** The project whose sidebar label is being edited, if any. */
  const [renaming, setRenaming] = createSignal<string | null>(null);
  const renamingProject = () => store.projects.find((entry) => entry.id === renaming()) ?? null;
  /** Whether the project sidebar is slid out of the way. */
  const [sidebarHidden, setSidebarHidden] = createSignal(sidebarStartsHidden());
  /** The power menu at the bottom of the sidebar. */
  const [powerOpen, setPowerOpen] = createSignal(false);
  let powerRef: HTMLDivElement | undefined;

  createEffect(() => {
    if (!powerOpen()) return;
    const close = (event: PointerEvent) => {
      if (powerRef && !powerRef.contains(event.target as Node)) setPowerOpen(false);
    };
    document.addEventListener("pointerdown", close);
    onCleanup(() => document.removeEventListener("pointerdown", close));
  });

  function quitToDesktop() {
    setPowerOpen(false);
    // The process exits before this can resolve; there is nothing useful to show if it does not.
    void api.quitToDesktop();
  }

  /**
   * Hide the window but keep the app running.
   *
   * The backend installs the tray icon before hiding, so a failure leaves the window where
   * the operator can see it rather than stranding it. The menu closes first so the window
   * does not disappear from under an open popup.
   */
  function minimizeToTray() {
    setPowerOpen(false);
    void api.minimizeToTray().catch((error) => {
      toast("error", t("app.couldNotMinimizeToTray"), describeError(error));
    });
  }

  function toggleSidebar() {
    const hidden = !sidebarHidden();
    setSidebarHidden(hidden);
    try {
      window.localStorage.setItem(SIDEBAR_HIDDEN_KEY, hidden ? "1" : "0");
    } catch {
      // The preference still applies to this session; it just will not be remembered.
    }
  }

  const project = () => selectedProject();
  // The same state the terminal's button reads, so the two cannot disagree about whether a
  // run is in flight -- which they did, and that is why one of them could be left greyed out.
  // `project.starting` covers the starts no button asked for: the automatic restart and the
  // resume-on-launch hold the backend's start lock while `sessionBusy` is still null.
  const busy = () => store.sessionBusy === project()?.id || project()?.starting === true;

  /**
   * The selected project's folder size.
   *
   * `undefined` means a walk is in flight, `null` means there is nothing honest to show, and
   * the object is the answer. It is not part of `ProjectView`: that list is refreshed often,
   * and walking every project on every refresh would be absurd.
   */
  const [disk, setDisk] = createSignal<ProjectDiskUsage | null | undefined>(undefined);

  // Re-measure when the selection changes, and when the sandbox starts or stops -- the moments
  // a build or a cleanup is most likely to have changed the folder. A string dependency means a
  // routine project-list refresh does not re-walk it.
  createEffect(
    on(
      () => `${project()?.id ?? ""}:${project()?.running ? "running" : "stopped"}`,
      () => {
        const current = project();
        if (!current || !current.workspaceExists) {
          setDisk(null);
          return;
        }
        setDisk(undefined);
        const measuredFor = current.id;
        void api
          .projectDiskUsage(measuredFor)
          .then((usage) => {
            // The operator may have switched projects while the walk was running; a late answer
            // for the old one must not replace the new one's number.
            if (project()?.id === measuredFor) setDisk(usage);
          })
          .catch(() => {
            // Not a reason to break the header; the command already logged the failure.
            if (project()?.id === measuredFor) setDisk(null);
          });
      },
    ),
  );

  /** What the disk badge says; empty when there is nothing honest to show. */
  const diskLabel = () => {
    const usage = disk();
    if (usage === undefined) return t("app.diskMeasuring");
    if (usage === null) return "";
    return `${usage.complete ? "" : "≥ "}${t("app.onDisk", { size: formatBytes(usage.bytes) })}`;
  };

  const diskTitle = () => {
    const usage = disk();
    if (usage === undefined) return t("app.diskMeasuringTitle");
    if (usage && !usage.complete) {
      return t("app.diskTitlePartial");
    }
    return t("app.diskTitle");
  };

  /**
   * A Docker start or restart, from the status strip or the power menu.
   *
   * Local rather than `sessionBusy`, because this is not a project's session -- the strip is
   * global. No launch is retried from here either: starting a project nobody asked to start
   * would be a surprise, and the project pane's own control is where a refused launch is
   * retried.
   */
  const [dockerBusy, setDockerBusy] = createSignal(false);

  /**
   * Whether the Docker action should restart rather than start.
   *
   * A daemon that answers is running, so it is restarted. So is a Desktop whose probe reached
   * far enough to know it is Desktop (`desktop` is also true for the remembered-wedge state,
   * where the daemon answers `version` but cannot start a container): that is the machine a
   * start would not repair. Everything else -- the first probe still in flight, or a stopped
   * Desktop with no daemon to ask -- is a start.
   */
  const dockerActionRestarts = () => {
    const docker = store.info?.docker;
    // A Desktop this app stopped for idleness, or one that is simply stopped/offline, needs a
    // start rather than a restart. `desktop` may still be true because the UI process is open;
    // `stopped` is the state that decides the verb.
    if (docker?.idle_sleep === true || docker?.stopped === true) return false;
    return docker?.available === true || docker?.desktop === true;
  };
  /**
   * Whether this machine is a Docker Desktop machine, as far as the window can tell.
   *
   * Unknown (the first probe has not answered) still offers the action, because a stopped
   * Desktop is exactly when the operator reaches for it. A daemon that answered and said it
   * is *not* Desktop is the one case where showing "Restart Docker Desktop" would be a lie.
   */
  const dockerMenuVisible = () => {
    const docker = store.info?.docker;
    return !docker || !docker.available || docker.desktop;
  };
  const dockerMenuLabel = () =>
    dockerActionRestarts() ? t("app.restartDockerDesktop") : t("app.startDockerDesktop");

  async function restartDockerFromStatus(starting = false) {
    if (dockerBusy()) return;
    setDockerBusy(true);
    try {
      if (starting) await startDocker();
      else await restartDocker();
      toast("ok", t("app.dockerBack"));
    } catch (error) {
      toast(
        "error",
        starting ? t("app.couldNotStartDocker") : t("app.couldNotRestartDocker"),
        describeError(error),
      );
    } finally {
      setDockerBusy(false);
    }
  }

  /** The power menu's Docker item: start a stopped Desktop, restart one that is running. */
  function dockerFromPowerMenu() {
    const starting = !dockerActionRestarts();
    setPowerOpen(false);
    void restartDockerFromStatus(starting);
  }

  // The oldest outstanding request is the one on screen; the rest queue behind.
  const activeRequest = createMemo(() => {
    const sorted = [...store.requests].sort((a, b) => a.surfacedAtMs - b.surfacedAtMs);
    return sorted[0];
  });

  onMount(() => {
    void bootstrap();
    refreshCodeAvailability();
    let dispose: (() => void) | undefined;
    void wireEvents().then((fn) => {
      dispose = fn;
    });
    // Escape closes the project menu, the same key that dismisses everything else. A click
    // anywhere closes it too; see the backdrop.
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") setMenu(null);
    };
    window.addEventListener("keydown", onKey);
    onCleanup(() => {
      dispose?.();
      window.removeEventListener("keydown", onKey);
    });
  });

  async function run() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        const status = await api.startSession(current.id, true);
        // A start waiting for a build returns the current status when a newer start
        // supersedes it; it did not start a sandbox, so it must not say that it did.
        if (status.running) {
          toast("ok", t("app.started", { name: current.name }));
          setTab("terminal");
        }
      } catch (error) {
        if (startFailureHandledByBuildEvent(error)) return;
        const body = describeError(error);
        toast(
          "error",
          t("app.couldNotStartSandbox"),
          body,
          // A sharing-probe timeout is Docker Desktop not answering, and no amount of pressing
          // Run again will fix it. Put the restart-and-retry where the error is, not only on the
          // terminal tab the operator may not be looking at.
          dockerIsNotAnswering(error)
            ? restartDockerAction(current.id, current.name, () => setTab("terminal"))
            : undefined,
        );
      }
    });
  }

  async function stop() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        await api.stopSession(current.id);
      } catch (error) {
        toast("error", t("app.couldNotStopSandbox"), describeError(error));
      }
    });
  }

  async function restart() {
    const current = project();
    if (!current) return;
    await sessionOperation(current.id, async () => {
      try {
        await api.restartSession(current.id);
        toast("ok", t("app.sandboxRestarted"), t("app.sandboxRestartedBody"));
      } catch (error) {
        toast("error", t("app.couldNotRestartSandbox"), describeError(error));
      }
    });
  }

  async function pick(projectId: string) {
    await selectProject(projectId);
    await refreshProjectData(projectId);
  }

  /**
   * When the last drag ended. The click that follows a drag is not a selection, and a timestamp
   * rather than a flag means a click that never arrives cannot swallow a later, real one.
   */
  let dragEndedAt = 0;
  /** The rows we drew, by project id, so a drag can ask which one a point is over. */
  const rowElements = new Map<string, HTMLElement>();

  /**
   * The index, in the list as it will be *after* the dragged row is lifted out, that puts it
   * where the pointer was released.
   */
  function landingIndex(dragged: string, target: string, below: boolean): number | null {
    const ids = store.projects.map((entry) => entry.id);
    const from = ids.indexOf(dragged);
    const to = ids.indexOf(target);
    if (from < 0 || to < 0 || from === to) return null;
    // `below` means "after the row it is over", and that is a different index depending on
    // which side the dragged row started on, because it is lifted out before it is put back.
    if (below) return from < to ? to : to + 1;
    return from < to ? to - 1 : to;
  }

  /**
   * Start dragging a project row, and follow the pointer until it is released.
   *
   * Pointer events rather than HTML5 drag-and-drop, and that is not a style choice: the window
   * has Tauri's own drag-and-drop turned on, which is what lets a file be dropped onto the
   * terminal -- and on Windows that is the same channel the webview needs in order to deliver
   * `dragstart`, so those events never arrive and a row simply would not drag. Pointer events
   * are delivered either way, so the reorder works and the file drop keeps working.
   */
  function beginDrag(event: PointerEvent, projectId: string) {
    // Primary button only; the secondary one opens the context menu.
    if (event.button !== 0) return;
    const target = event.currentTarget as HTMLElement;
    const startX = event.clientX;
    const startY = event.clientY;
    const pointerId = event.pointerId;
    let moved = false;

    /** The row under a point, and which half of it the point is in. */
    function rowAt(x: number, y: number): { id: string; below: boolean } | null {
      for (const [id, element] of rowElements) {
        if (!element.isConnected) {
          rowElements.delete(id);
          continue;
        }
        const box = element.getBoundingClientRect();
        if (x >= box.left && x <= box.right && y >= box.top && y <= box.bottom) {
          return { id, below: y > box.top + box.height / 2 };
        }
      }
      return null;
    }

    function detach() {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
    }

    function onMove(move: PointerEvent) {
      if (!moved) {
        // A few pixels of slack, so a click with a shaky hand is still a click.
        if (Math.abs(move.clientX - startX) < 4 && Math.abs(move.clientY - startY) < 4) return;
        moved = true;
        setDragId(projectId);
      }
      const row = rowAt(move.clientX, move.clientY);
      setOver(row && row.id !== projectId ? row : null);
    }

    function onUp(up: PointerEvent) {
      detach();
      setDragId(null);
      setOver(null);
      if (!moved) return;
      // Recorded here rather than when the threshold was crossed, so it marks the end of the
      // gesture the click handler will see.
      dragEndedAt = performance.now();
      const row = rowAt(up.clientX, up.clientY);
      if (!row || row.id === projectId) return;
      const landing = landingIndex(projectId, row.id, row.below);
      if (landing !== null) void moveProject(projectId, landing);
    }

    function onCancel() {
      detach();
      setDragId(null);
      setOver(null);
    }

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    // So the moves keep coming once the pointer has left the row it started on.
    try {
      target.setPointerCapture(pointerId);
    } catch {
      /* the window listeners above are what actually track the drag */
    }
  }

  function refreshCodeAvailability() {
    void api
      .codeCommandAvailable()
      .then(setCodeAvailable)
      .catch(() => setCodeAvailable(false));
  }

  function openRoot(projectId: string) {
    setMenu(null);
    void revealProjectDir(projectId);
  }

  function openInCode(projectId: string) {
    setMenu(null);
    void api.openProjectInCode(projectId).catch((error) => {
      toast("error", t("app.couldNotOpenWithCode"), describeError(error));
    });
  }

  function beginRenameProject(projectId: string) {
    setMenu(null);
    setRenaming(projectId);
  }

  return (
    <>
    <Show
      when={store.ready}
      fallback={
        <div class="empty" style={{ "margin-top": "40vh" }}>
          {t("app.starting")}
        </div>
      }
    >
      <div class="shell" classList={{ "sidebar-hidden": sidebarHidden() }}>
        {/* ------------------------------------------------------------ */}
        <aside class="sidebar" id="project-sidebar">
          <div class="sidebar-head">
            <div class="brand">
              <h1>Deepsand</h1>
              <span>v{store.info?.version ?? "?"}</span>
              {/* Which kind of build this is, beside the version, so a screenshot carries it too.
                  A local build shares one data directory with the installed app, and nothing else
                  on screen tells the two apart. */}
              <Show when={store.info?.dev}>
                <span class="dev-badge" title={t("app.devModeTitle")}>
                  {t("app.devMode")}
                </span>
              </Show>
            </div>
            <p class="brand-tagline">
              {t("app.tagline")}
            </p>
            <button class="btn btn-primary" style={{ width: "100%" }} onClick={() => setShowNewProject(true)}>
              {t("app.newProject")}
            </button>
          </div>

          <div class="project-list">
            <Show
              when={store.projects.length > 0}
              fallback={
                <div class="empty">
                  {t("app.noProjects")}
                  <br />
                  {t("app.noProjectsHint")}
                </div>
              }
            >
              <For each={store.projects}>
                {(entry) => (
                  <button
                    class="project-item"
                    classList={{
                      dragging: dragId() === entry.id,
                      "drop-above": over()?.id === entry.id && over()?.below === false,
                      "drop-below": over()?.id === entry.id && over()?.below === true,
                    }}
                    ref={(element: HTMLButtonElement) => {
                      rowElements.set(entry.id, element);
                    }}
                    aria-current={entry.id === store.selectedId}
                    onClick={() => {
                      // The pointer sequence that ends a drag can still end in a click, and that
                      // click is not a selection of the row that was just moved.
                      if (performance.now() - dragEndedAt < 250) return;
                      void pick(entry.id);
                    }}
                    onPointerDown={(event) => beginDrag(event, entry.id)}
                    onContextMenu={(event) => {
                      event.preventDefault();
                      // PATH can change while the app runs; ask again so installing VS Code
                      // does not require a restart, and removing it does not leave a dead entry.
                      refreshCodeAvailability();
                      // Clamped to the window, so right-clicking the bottom row does not open
                      // the menu off the edge of the screen.
                      setMenu({
                        projectId: entry.id,
                        x: Math.min(event.clientX, window.innerWidth - 200),
                        // Three possible entries; the VS Code row may appear after the
                        // availability check answers.
                        y: Math.min(event.clientY, window.innerHeight - 124),
                      });
                    }}
                  >
                    <div class="row">
                      <span class="name">{entry.name}</span>
                      <Show when={entry.running}>
                        <span class="badge badge-ok">
                          <span class="dot" /> {t("app.running")}
                        </span>
                      </Show>
                      <Show when={entry.pendingRequests > 0}>
                        <span class="badge badge-danger">{t("app.asking", { count: entry.pendingRequests })}</span>
                      </Show>
                      {/* Frozen for a decision or for idleness. The two are different promises:
                          a dialog is "held", an idle sandbox is "idle" and the next keystroke
                          wakes it. */}
                      <Show when={entry.paused}>
                        <span
                          class="badge badge-warn"
                          title={entry.idlePaused ? t("app.idleTitle") : undefined}
                        >
                          <span class="dot" /> {entry.idlePaused ? t("app.idle") : t("app.held")}
                        </span>
                      </Show>
                    </div>
                    <div class="path" title={entry.rootDir}>
                      {baseName(entry.rootDir)}
                    </div>
                  </button>
                )}
              </For>
            </Show>
          </div>

          <div class="sidebar-foot">
            <Show
              when={store.info?.docker}
              fallback={
                <span class="badge">
                  <span class="dot" /> {t("app.checkingDocker")}
                </span>
              }
            >
              {(docker) => (
                <Show
                  when={docker().available}
                  fallback={
                    <Show
                      when={docker().idle_sleep || docker().stopped}
                      fallback={
                        <>
                          <span class="badge badge-danger">
                            <span class="dot" /> {t("app.dockerUnreachable")}
                          </span>
                          <span class="faint">{dockerDetail(docker().detail)}</span>
                          {/* Only Docker Desktop can be restarted this way; a bare daemon is
                              the business of whatever supervises it. Nothing is retried from
                              here -- see `restartDockerFromStatus`. */}
                          <Show when={docker().desktop}>
                            <RestartDockerControl
                              compact
                              busy={dockerBusy()}
                              onConfirm={() => void restartDockerFromStatus()}
                            />
                          </Show>
                        </>
                      }
                    >
                      {/* Stopped or asleep because nothing has run: neutral, not an error. The
                          next Run starts Docker itself; the compact Start button remains for an
                          operator who wants to warm it up first. */}
                      <span class="badge">
                        <span class="dot" />{" "}
                        {docker().idle_sleep ? t("app.dockerAsleep") : t("app.dockerStopped")}
                      </span>
                      <Show when={docker().idle_sleep}>
                        <span class="faint">{dockerDetail(docker().detail)}</span>
                        <button
                          class="btn btn-sm"
                          disabled={dockerBusy()}
                          onClick={() => void restartDockerFromStatus(true)}
                        >
                          {t("app.startDockerDesktop")}
                        </button>
                      </Show>
                    </Show>
                  }
                >
                  <div class="row-inline">
                    <span class="badge badge-ok">
                      <span class="dot" /> {t("app.dockerVersion", { version: docker().server_version })}
                    </span>
                    <Show when={!docker().image_present}>
                      <span class="badge badge-warn">{t("app.imageMissing")}</span>
                    </Show>
                  </div>
                </Show>
              )}
            </Show>
            <div class="sidebar-actions">
              <button class="btn btn-ghost btn-sm" onClick={() => setShowSettings(true)}>
                {t("app.settings")}
              </button>
              <div
                class="sidebar-power"
                ref={(node) => {
                  powerRef = node;
                }}
              >
                <button
                  class="btn btn-ghost btn-sm sidebar-power-button"
                  type="button"
                  aria-label={t("app.powerMenu")}
                  aria-haspopup="menu"
                  aria-expanded={powerOpen()}
                  title={t("app.powerMenu")}
                  onClick={() => setPowerOpen((open) => !open)}
                >
                  <PowerIcon />
                </button>
                <Show when={powerOpen()}>
                  <div class="sidebar-power-menu" role="menu">
                    <Show when={dockerMenuVisible()}>
                      <button
                        class="sidebar-power-item sidebar-power-item-neutral"
                        type="button"
                        role="menuitem"
                        disabled={dockerBusy()}
                        onClick={dockerFromPowerMenu}
                      >
                        {dockerMenuLabel()}
                      </button>
                      <div class="sidebar-power-separator" role="separator" />
                    </Show>
                    <button
                      class="sidebar-power-item sidebar-power-item-neutral"
                      type="button"
                      role="menuitem"
                      onClick={minimizeToTray}
                    >
                      {t("app.minimizeToTray")}
                    </button>
                    <button
                      class="sidebar-power-item"
                      type="button"
                      role="menuitem"
                      onClick={quitToDesktop}
                    >
                      {t("app.quitToDesktop")}
                    </button>
                  </div>
                </Show>
              </div>
            </div>
          </div>
        </aside>

        {/* ------------------------------------------------------------ */}
        <main class="main">
          <Show
            when={project()}
            fallback={
              <>
                <SidebarToggle
                  floating
                  hidden={sidebarHidden()}
                  onToggle={toggleSidebar}
                />
                <div class="empty" style={{ "margin-top": "30vh" }}>
                  <h3>{t("app.noProjectSelected")}</h3>
                  <p class="muted">
                    {t("app.noProjectSelectedDetail")}
                  </p>
                </div>
              </>
            }
          >
            {(current) => (
              <>
                <header class="header">
                  <div class="header-top">
                    {/* A flex sibling of the title, so the two are centred on the same line
                        and stay that way when the header wraps at a different width. */}
                    <SidebarToggle hidden={sidebarHidden()} onToggle={toggleSidebar} />
                    <h2>{current().name}</h2>
                    <span class={current().running ? "badge badge-ok" : "badge"}>
                      <span class="dot" />
                      {current().running ? t("app.running") : t("app.stopped")}
                    </span>
                    <span class="badge badge-accent" title={networkLabel(current().network)}>
                      {networkLabel(current().network)}
                    </span>
                    <DeepSeekPricingBadge />
                    <span class="badge">{t("app.sharedCount", { count: current().grantCount })}</span>
                    {/* The folder's real size, not a guess from the project list: it is
                        measured when the selection changes and when the sandbox stops or
                        starts, which is when a build or a cleanup has changed it. */}
                    <Show when={diskLabel()}>
                      <span class="badge badge-disk" title={diskTitle()}>
                        {diskLabel()}
                      </span>
                    </Show>
                    <Show when={store.requests.length > 0}>
                      <span class="badge badge-danger">
                        {t(
                          store.requests.length === 1
                            ? "app.permissionRequest"
                            : "app.permissionRequests",
                          { count: store.requests.length },
                        )}
                      </span>
                    </Show>
                  </div>
                  {/* Its own row rather than a flex item that shares the title's line. At the
                      wider width the whole block used to fit beside the title, and because it
                      wraps internally it made that line 74px tall -- which centred the 32px
                      title halfway down it. A separate row keeps the first line exactly one
                      title high in both sidebar states. */}
                  <div class="header-actions">
                    {/* While tools are being installed there is no session to stop, but there
                        is a build to stop, and this is where an operator looks for it. */}
                    <Show when={store.building}>
                      <button class="btn" onClick={() => void cancelBuild()}>
                        {t("app.stopBuild")}
                      </button>
                    </Show>
                    {/* The model comes before the thinking intensity: it decides what is
                        doing the thinking. */}
                    <ModelSelect />
                    <EffortSwitch />
                    <Show
                      when={current().running}
                      fallback={
                        <button class="btn btn-primary" disabled={busy()} onClick={() => void run()}>
                          {busy() ? t("common.starting") : t("app.run")}
                        </button>
                      }
                    >
                      <button class="btn" disabled={busy()} onClick={() => void restart()}>
                        {t("app.restart")}
                      </button>
                      <button class="btn" disabled={busy()} onClick={() => void stop()}>
                        {t("app.stop")}
                      </button>
                    </Show>
                    <button class="btn btn-ghost" onClick={() => setShowProjectSettings(true)}>
                      {t("app.projectSettings")}
                    </button>
                  </div>
                  <div class="header-sub" title={current().rootDir}>
                    {current().rootDir} → /workspace
                  </div>
                </header>

                {/* The tabs and the active panel live in one positioned stack. A presentation
                    is an overlay on this stack rather than a block above the tabs: the
                    terminal keeps its exact box, so opening a preview cannot resize the PTY
                    behind it. */}
                <div class="main-stack">
                  {/* Above the tabs rather than inside one: a first Run builds the
                      image before the sandbox exists, so this is visible whichever tab
                      the operator happens to be on. */}
                  <BuildProgress />

                  <nav class="tabs">
                    <button
                      class="tab"
                      aria-selected={tab() === "terminal"}
                      onClick={() => setTab("terminal")}
                    >
                      {t("app.tabTerminal")}
                    </button>
                    <button
                      class="tab"
                      aria-selected={tab() === "permissions"}
                      onClick={() => setTab("permissions")}
                    >
                      {t("app.tabPermissions")}
                      <Show when={current().grantCount > 0}>
                        <span class="tab-badge">{current().grantCount}</span>
                      </Show>
                    </button>
                    <button class="tab" aria-selected={tab() === "tools"} onClick={() => setTab("tools")}>
                      {t("app.tabTools")}
                    </button>
                    <button
                      class="tab"
                      aria-selected={tab() === "secrets"}
                      onClick={() => setTab("secrets")}
                    >
                      {t("app.tabSecrets")}
                    </button>
                    <button class="tab" aria-selected={tab() === "activity"} onClick={() => setTab("activity")}>
                      {t("app.tabActivity")}
                      <Show when={store.requests.length > 0}>
                        <span class="count">{store.requests.length}</span>
                      </Show>
                    </button>
                  </nav>

                  {/* The terminal stays mounted while another tab is showing, and is
                      hidden rather than unmounted. Recreating it per tab switch threw away
                      the scrollback and re-measured the pane mid-layout, which is what made
                      the terminal refuse to scroll until something resized it. Hidden, the
                      buffer survives and the pane re-fits when it is shown again. */}
                  <div class="tab-host" classList={{ "tab-host-hidden": tab() !== "terminal" }}>
                    <TerminalPane />
                  </div>
                  <Show when={tab() === "tools"}>
                    <ToolsPanel />
                  </Show>
                  <Show when={tab() === "secrets"}>
                    <SecretsPanel />
                  </Show>
                  <Show when={tab() === "permissions"}>
                    <PermissionsPanel />
                  </Show>
                  <Show when={tab() === "activity"}>
                    <ActivityPanel />
                  </Show>
                  <PresentationPanel />
                </div>
              </>
            )}
          </Show>
        </main>
      </div>

      {/* -------------------------------------------------------------- */}
      <Show when={activeRequest()}>
        {(request) => (
          <PermissionDialog request={request()} queued={store.requests.length} />
        )}
      </Show>

      <Show when={showNewProject()}>
        <NewProjectDialog onClose={() => setShowNewProject(false)} />
      </Show>

      {/* The host warning is a courtesy, not a gate: the project can still run. It waits for
          `hostHealth`, which is fetched after the first paint, so it does not delay the window. */}
      <Show when={showHostWarning()}>
        <HostWarningDialog onClose={() => setHostWarningClosed(true)} />
      </Show>

      <Show when={showSettings() && store.settings}>
        <SettingsDialog settings={store.settings!} onClose={() => setShowSettings(false)} />
      </Show>

      <Show when={showProjectSettings() && project()}>
        <ProjectSettingsDialog project={project()!} onClose={() => setShowProjectSettings(false)} />
      </Show>

      <Show when={renamingProject()}>
        {(entry) => (
          <RenameProjectDialog project={entry()} onClose={() => setRenaming(null)} />
        )}
      </Show>

      <Show when={store.fatal}>
        {(message) => (
          <div class="scrim">
            <div class="modal">
              <div class="modal-head">
                <h2>{t("app.couldNotStart")}</h2>
              </div>
              <div class="modal-body">
                <pre class="output">{message()}</pre>
              </div>
            </div>
          </div>
        )}
      </Show>

      {/* The project right-click menu. The full-window backdrop behind it is what dismisses it
          on the next click anywhere -- including a right-click -- without a document listener
          that has to be torn down. */}
      <Show when={menu()}>
        {(open) => (
          <>
            <div
              class="context-backdrop"
              onClick={() => setMenu(null)}
              onContextMenu={(event) => {
                event.preventDefault();
                setMenu(null);
              }}
            />
            <div class="context-menu" style={{ left: `${open().x}px`, top: `${open().y}px` }}>
              <button class="context-item" onClick={() => openRoot(open().projectId)}>
                {t("app.openRoot")}
              </button>
              <Show when={codeAvailable()}>
                <button class="context-item" onClick={() => openInCode(open().projectId)}>
                  {t("app.openWithCode")}
                </button>
              </Show>
              <button
                class="context-item"
                onClick={() => beginRenameProject(open().projectId)}
              >
                {t("app.renameProject")}
              </button>
            </div>
          </>
        )}
      </Show>

      {/* Any link, anywhere: a right-click offers its address. Mounted beside the boxes
          because it is the same kind of thing -- an overlay that outlives whichever tab is
          open, and that must not depend on one. */}
      <LinkContextMenu />
      <Toasts />
    </Show>

    {/* The first-run selector sits above everything, including the fatal screen:
        there is no language chosen yet, and the prompt itself must be readable. */}
    <Show when={!hasChosenLanguage()}>
      <LanguageOnboarding />
    </Show>
    </>
  );
}
