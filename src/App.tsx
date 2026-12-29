/**
 * The application shell.
 *
 * Layout: a project sidebar, a header with the sandbox controls, and three tabs
 * (terminal, permissions, activity). Permission requests are surfaced as a modal
 * regardless of which tab is open, because they are time-boxed by the model's
 * own tool-call timeout.
 */

import {
  createEffect,
  createMemo,
  createSignal,
  For,
  on,
  onCleanup,
  onMount,
  Show,
  untrack,
} from "solid-js";
import * as api from "./lib/api";
import { baseName, formatBytes } from "./lib/format";
import { dockerDetail, networkLabel, type ProjectDiskUsage } from "./lib/types";
import { hasChosenLanguage, t } from "./i18n";
import {
  activeTheme,
  applyTheme,
  applyThemeMotion,
  applyVaporwaveScene,
  resolveThemeAnimationSpeed,
  themeMotion,
  vaporwaveScene,
} from "./lib/theme";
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
import { TasksPanel } from "./components/TasksPanel";
import { AgentsPanel } from "./components/AgentsPanel";
import { TaskSuggestionsPanel } from "./components/TaskSuggestionsPanel";
import { BuildProgress } from "./components/BuildProgress";
import { DeepSeekPricingBadge } from "./components/DeepSeekPricingBadge";
import { PermissionsPanel } from "./components/PermissionsPanel";
import { TerminalPane } from "./components/TerminalPane";
import { DinoRunner } from "./components/DinoRunner";
import { VaporwaveScene } from "./components/VaporwaveScene";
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

type Tab = "terminal" | "agents" | "tasks" | "permissions" | "tools" | "secrets" | "activity";

const TAB_IDS: Tab[] = [
  "terminal",
  "agents",
  "tasks",
  "permissions",
  "tools",
  "secrets",
  "activity",
];
/** Terminal stays pinned; every other tab can be closed and reopened. */
const CLOSABLE_TABS = new Set<Tab>([
  "agents",
  "tasks",
  "permissions",
  "tools",
  "secrets",
  "activity",
]);
/** Activity is closed by default on a project with no saved tab layout. */
const DEFAULT_OPEN_TABS: Tab[] = ["terminal", "agents", "tasks", "permissions", "tools", "secrets"];
const TABS_STORAGE_PREFIX = "deepsand.tabs.";

/**
 * Decorative Frutiger Aero bubbles.
 *
 * Only CSS makes these visible (in the aero theme). Negative delays start each bubble
 * somewhere along its rise, so the window does not open on an empty backdrop.
 */
const AERO_BUBBLES: { left: number; size: number; duration: number; delay: number }[] = [
  { left: 4, size: 22, duration: 26, delay: 4 },
  { left: 10, size: 46, duration: 34, delay: 16 },
  { left: 17, size: 14, duration: 22, delay: 9 },
  { left: 24, size: 60, duration: 40, delay: 25 },
  { left: 32, size: 28, duration: 28, delay: 2 },
  { left: 39, size: 18, duration: 24, delay: 13 },
  { left: 47, size: 52, duration: 36, delay: 20 },
  { left: 55, size: 24, duration: 27, delay: 6 },
  { left: 62, size: 38, duration: 32, delay: 18 },
  { left: 69, size: 16, duration: 23, delay: 11 },
  { left: 76, size: 66, duration: 42, delay: 28 },
  { left: 83, size: 30, duration: 29, delay: 7 },
  { left: 89, size: 20, duration: 25, delay: 15 },
  { left: 95, size: 44, duration: 35, delay: 22 },
  { left: 14, size: 34, duration: 31, delay: 30 },
  { left: 58, size: 12, duration: 20, delay: 5 },
];

interface ProjectTabs {
  open: Tab[];
  order: Tab[];
  active: Tab;
}

/**
 * The per-project tab layout, remembered in localStorage like the sidebar width.
 *
 * The stored value is sanitised against the current tab list, so a tab removed in a later build
 * cannot leave a dead entry. A project with no stored layout gets the defaults above, which is
 * what keeps the Activity tab closed for a new project.
 */
function loadProjectTabs(projectId: string): ProjectTabs {
  const fallback = (): ProjectTabs => ({
    open: [...DEFAULT_OPEN_TABS],
    order: [...TAB_IDS],
    active: "terminal",
  });
  try {
    const raw = window.localStorage.getItem(`${TABS_STORAGE_PREFIX}${projectId}`);
    if (!raw) return fallback();
    const parsed = JSON.parse(raw) as Partial<ProjectTabs> | null;
    if (!parsed || typeof parsed !== "object") return fallback();
    const known = new Set<string>(TAB_IDS);
    const orderRaw = Array.isArray(parsed.order)
      ? parsed.order.filter((id): id is Tab => typeof id === "string" && known.has(id))
      : [];
    const order = Array.from(new Set(orderRaw));
    for (const id of TAB_IDS) if (!order.includes(id)) order.push(id);
    const openRaw = Array.isArray(parsed.open)
      ? parsed.open.filter(
          (id): id is Tab =>
            typeof id === "string" && known.has(id) && (id === "terminal" || CLOSABLE_TABS.has(id)),
        )
      : DEFAULT_OPEN_TABS;
    const open = Array.from(new Set(openRaw));
    if (!open.includes("terminal")) open.unshift("terminal");
    const active =
      typeof parsed.active === "string" && open.includes(parsed.active as Tab)
        ? (parsed.active as Tab)
        : "terminal";
    return { open, order, active };
  } catch {
    return fallback();
  }
}

function saveProjectTabs(projectId: string, tabs: ProjectTabs) {
  try {
    window.localStorage.setItem(`${TABS_STORAGE_PREFIX}${projectId}`, JSON.stringify(tabs));
  } catch {
    /* a view preference that cannot be stored is not an error */
  }
}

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

/** The Agents tab's optional live terminal dock, remembered per window like the sidebar. */
const AGENTS_TERMINAL_DOCK_KEY = "deepsand.agents.terminalDock";

function agentsTerminalStartsOpen(): boolean {
  try {
    return window.localStorage.getItem(AGENTS_TERMINAL_DOCK_KEY) === "1";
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

/**
 * The settings gear, shared by the expanded sidebar and the collapsed bottom-left dock.
 *
 * Path from Tabler Icons `settings-filled` (MIT), as published on Wikimedia Commons
 * (File:Tabler-icons_settings-filled.svg). Filled rather than stroked so it stays crisp
 * and even at the small sidebar size.
 */
function SettingsIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" width="16" height="16" fill="currentColor">
      <path
        stroke="none"
        fill="currentColor"
        d="M14.647 4.081a.724 .724 0 0 0 1.08 .448c2.439 -1.485 5.23 1.305 3.745 3.744a.724 .724 0 0 0 .447 1.08c2.775 .673 2.775 4.62 0 5.294a.724 .724 0 0 0 -.448 1.08c1.485 2.439 -1.305 5.23 -3.744 3.745a.724 .724 0 0 0 -1.08 .447c-.673 2.775 -4.62 2.775 -5.294 0a.724 .724 0 0 0 -1.08 -.448c-2.439 1.485 -5.23 -1.305 -3.745 -3.744a.724 .724 0 0 0 -.447 -1.08c-2.775 -.673 -2.775 -4.62 0 -5.294a.724 .724 0 0 0 .448 -1.08c-1.485 -2.439 1.305 -5.23 3.744 -3.745a.722 .722 0 0 0 1.08 -.447c.673 -2.775 4.62 -2.775 5.294 0zm-2.647 4.919a3 3 0 1 0 0 6a3 3 0 0 0 0 -6z"
      />
    </svg>
  );
}

export default function App() {
  const [tab, setTab] = createSignal<Tab>("terminal");
  const [openTabs, setOpenTabs] = createSignal<Tab[]>([...DEFAULT_OPEN_TABS]);
  const [tabOrder, setTabOrder] = createSignal<Tab[]>([...TAB_IDS]);
  const [tabMenu, setTabMenu] = createSignal<{ tab: Tab; x: number; y: number } | null>(null);
  const [reopenOpen, setReopenOpen] = createSignal(false);
  const [tabDragId, setTabDragId] = createSignal<Tab | null>(null);
  const [tabDrop, setTabDrop] = createSignal<{ tab: Tab; after: boolean } | null>(null);
  let reopenRef: HTMLDivElement | undefined;
  let tabDragEndedAt = 0;
  let tabsHydratedFor: string | null = null;
  /** Whether the Agents tab shows the live terminal dock beside its transcript panes. */
  const [agentsTerminalDock, setAgentsTerminalDock] = createSignal(agentsTerminalStartsOpen());
  const setAgentsTerminal = (open: boolean) => {
    setAgentsTerminalDock(open);
    try {
      window.localStorage.setItem(AGENTS_TERMINAL_DOCK_KEY, open ? "1" : "0");
    } catch {
      /* a view preference that cannot be stored is not an error */
    }
  };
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
  // The sidebar's controls exist both in the sidebar and in the collapsed dock (the hidden
  // terminal pane may still hold one copy), so outside-click detection checks every live copy.
  const powerRefs = new Set<HTMLDivElement>();

  // The theme is a document attribute; the stylesheet owns the colours, and TerminalPane
  // watches the same signal for its xterm palette. Theme motion is the same kind of value.
  createEffect(() => {
    const theme = store.settings?.theme;
    const animations = store.settings?.theme_animations ?? true;
    const speed = resolveThemeAnimationSpeed(store.settings, theme);
    const vaporwave = store.settings?.vaporwave;
    // While the Settings dialog is open it previews theme and motion changes immediately.
    // A save that was already in flight can briefly report older values; letting those reach
    // the document would undo the live preview until the next save lands. The store read
    // above still registers the dependency, so the saved values apply once the dialog closes.
    if (untrack(showSettings)) return;
    if (theme) applyTheme(theme);
    applyThemeMotion(animations, speed);
    applyVaporwaveScene(vaporwave);
  });

  createEffect(() => {
    if (!powerOpen()) return;
    const close = (event: PointerEvent) => {
      const inside = Array.from(powerRefs).some((ref) => ref.contains(event.target as Node));
      if (!inside) setPowerOpen(false);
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

  // Per-project tabs: load the saved layout when the selected project changes, and save every
  // later change. The layout is a view preference, so it lives in localStorage beside the
  // sidebar and Agents dock state rather than in the state file.
  createEffect(() => {
    const projectId = project()?.id;
    if (!projectId) {
      tabsHydratedFor = null;
      return;
    }
    const stored = loadProjectTabs(projectId);
    setTabOrder(stored.order);
    setOpenTabs(stored.open);
    setTab(stored.active);
    tabsHydratedFor = projectId;
  });

  createEffect(() => {
    const projectId = project()?.id;
    if (!projectId || tabsHydratedFor !== projectId) return;
    saveProjectTabs(projectId, {
      open: openTabs(),
      order: tabOrder(),
      active: tab(),
    });
  });

  // A tab menu and the reopen menu close on a click elsewhere.
  createEffect(() => {
    if (!reopenOpen()) return;
    const close = (event: PointerEvent) => {
      if (reopenRef && !reopenRef.contains(event.target as Node)) setReopenOpen(false);
    };
    document.addEventListener("pointerdown", close);
    onCleanup(() => document.removeEventListener("pointerdown", close));
  });

  const visibleTabs = createMemo(() =>
    tabOrder().filter((id) => id === "terminal" || openTabs().includes(id)),
  );
  const closedTabs = createMemo(() =>
    tabOrder().filter((id) => CLOSABLE_TABS.has(id) && !openTabs().includes(id)),
  );

  function tabLabel(id: Tab): string {
    switch (id) {
      case "terminal":
        return t("app.tabTerminal");
      case "agents":
        return t("app.tabAgents");
      case "tasks":
        return t("app.tabTasks");
      case "permissions":
        return t("app.tabPermissions");
      case "tools":
        return t("app.tabTools");
      case "secrets":
        return t("app.tabSecrets");
      case "activity":
        return t("app.tabActivity");
    }
  }

  function tabBadges(id: Tab) {
    const current = project();
    if (!current) return null;
    switch (id) {
      case "agents":
        return (
          <Show
            when={
              store.agentsProjectId === current.id &&
              (store.agents?.agents.filter((agent) => Boolean(agent.attention)).length ?? 0) > 0
            }
          >
            <span class="tab-badge">
              {store.agents?.agents.filter((agent) => Boolean(agent.attention)).length ?? 0}
            </span>
          </Show>
        );
      case "tasks":
        return (
          <Show
            when={
              store.tasksProjectId === current.id &&
              store.tasks.some((task) => task.status !== "done")
            }
          >
            <span class="tab-badge">
              {store.tasks.filter((task) => task.status !== "done").length}
            </span>
          </Show>
        );
      case "permissions":
        return (
          <Show when={current.grantCount > 0}>
            <span class="tab-badge">{current.grantCount}</span>
          </Show>
        );
      case "activity":
        return (
          <Show when={store.requests.length > 0}>
            <span class="count">{store.requests.length}</span>
          </Show>
        );
      default:
        return null;
    }
  }

  function selectTab(id: Tab) {
    if (performance.now() - tabDragEndedAt < 250) return;
    if (id !== "terminal" && !openTabs().includes(id)) return;
    setTab(id);
    setReopenOpen(false);
  }

  function closeTab(id: Tab) {
    if (!CLOSABLE_TABS.has(id)) return;
    const visible = visibleTabs();
    const index = visible.indexOf(id);
    const nextOpen = openTabs().filter((entry) => entry !== id);
    setOpenTabs(nextOpen);
    if (tab() === id) {
      const candidates = visible.filter((entry) => entry !== id);
      const replacement =
        candidates[Math.min(index, Math.max(0, candidates.length - 1))] ??
        candidates[0] ??
        "terminal";
      setTab(replacement);
    }
    setTabMenu(null);
  }

  function reopenTab(id: Tab) {
    if (!CLOSABLE_TABS.has(id)) return;
    setOpenTabs((current) => (current.includes(id) ? current : [...current, id]));
    setTabOrder((order) => (order.includes(id) ? order : [...order, id]));
    setTab(id);
    setReopenOpen(false);
  }

  function beginTabDrag(event: PointerEvent, id: Tab) {
    if (event.button !== 0) return;
    if ((event.target as HTMLElement).closest(".tab-close")) return;
    const startX = event.clientX;
    const startY = event.clientY;
    let dragging = false;

    const dropAt = (x: number, y: number): { tab: Tab; after: boolean } | null => {
      const element = document
        .elementFromPoint(x, y)
        ?.closest<HTMLElement>("[data-tab-id]");
      const target = element?.dataset.tabId as Tab | undefined;
      if (!element || !target || target === id) return null;
      const rect = element.getBoundingClientRect();
      return { tab: target, after: x > rect.left + rect.width / 2 };
    };

    const onMove = (move: PointerEvent) => {
      if (!dragging) {
        if (Math.abs(move.clientX - startX) < 5 && Math.abs(move.clientY - startY) < 5) {
          return;
        }
        dragging = true;
        setTabDragId(id);
        setReopenOpen(false);
        setTabMenu(null);
      }
      setTabDrop(dropAt(move.clientX, move.clientY));
    };

    const cleanup = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
    };
    const onUp = (up: PointerEvent) => {
      cleanup();
      const landing = dragging ? dropAt(up.clientX, up.clientY) : null;
      if (dragging) {
        tabDragEndedAt = performance.now();
        if (landing && landing.tab !== id) {
          setTabOrder((order) => {
            if (!order.includes(id) || !order.includes(landing.tab)) return order;
            const without = order.filter((entry) => entry !== id);
            const targetIndex = without.indexOf(landing.tab);
            if (targetIndex < 0) return order;
            const at = targetIndex + (landing.after ? 1 : 0);
            return [...without.slice(0, at), id, ...without.slice(at)];
          });
        }
      }
      setTabDragId(null);
      setTabDrop(null);
    };
    const onCancel = () => {
      cleanup();
      setTabDragId(null);
      setTabDrop(null);
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
  }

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
      if (event.key !== "Escape") return;
      setMenu(null);
      setTabMenu(null);
      setReopenOpen(false);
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

  /**
   * The sidebar's settings and power controls. Only one instance is mounted at a time: in the
   * expanded sidebar, or compact inside the bottom-left bar when the sidebar is hidden. Compact
   * keeps the glyphs and drops the settings label.
   */
  function sidebarActions(compact: boolean) {
    return (
      <div class="sidebar-actions" classList={{ "sidebar-actions-compact": compact }}>
        <button
          class="btn btn-ghost btn-sm sidebar-settings-button"
          type="button"
          title={t("app.settings")}
          aria-label={t("app.settings")}
          onClick={() => setShowSettings(true)}
        >
          <SettingsIcon />
          <Show when={!compact}>
            <span class="sidebar-settings-label">{t("app.settings")}</span>
          </Show>
        </button>
        <div
          class="sidebar-power"
          ref={(node) => {
            if (node) powerRefs.add(node);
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
    );
  }

  /** Whether the live terminal is on screen, on its own tab or as the Agents dock. */
  const terminalPaneVisible = () =>
    tab() === "terminal" || (tab() === "agents" && agentsTerminalDock());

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
        {/* Decorative only: each theme's layer sits behind every pane, and turning theme
            animations off removes the elements from the DOM entirely. */}
        <Show when={activeTheme() === "aero" && themeMotion().enabled}>
          <div class="aero-bubbles" aria-hidden="true">
            <For each={AERO_BUBBLES}>
              {(bubble) => (
                <span
                  class="aero-bubble"
                  style={{
                    left: `${bubble.left}%`,
                    width: `${bubble.size}px`,
                    height: `${bubble.size}px`,
                    "animation-duration": `${bubble.duration / themeMotion().speed}s`,
                    "animation-delay": `-${bubble.delay / themeMotion().speed}s`,
                  }}
                />
              )}
            </For>
          </div>
        </Show>
        <Show when={activeTheme() === "dino" && themeMotion().enabled}>
          <DinoRunner />
        </Show>
        <Show when={activeTheme() === "vaporwave" && themeMotion().enabled}>
          <VaporwaveScene
            palette={vaporwaveScene().palette}
            bpm={vaporwaveScene().bpm}
            scanlines={vaporwaveScene().scanlines}
            speed={themeMotion().speed}
          />
        </Show>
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
            <Show when={!sidebarHidden()}>{sidebarActions(false)}</Show>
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
                    <For each={visibleTabs()}>
                      {(id) => (
                        <div
                          class="tab"
                          classList={{
                            "tab-dragging": tabDragId() === id,
                            "tab-drop-before":
                              tabDrop()?.tab === id && tabDrop()?.after === false,
                            "tab-drop-after":
                              tabDrop()?.tab === id && tabDrop()?.after === true,
                          }}
                          role="tab"
                          tabIndex={0}
                          aria-selected={tab() === id}
                          data-tab-id={id}
                          onClick={() => selectTab(id)}
                          onKeyDown={(event) => {
                            if (event.key === "Enter" || event.key === " ") {
                              event.preventDefault();
                              selectTab(id);
                            }
                          }}
                          onPointerDown={(event) => beginTabDrag(event, id)}
                          onContextMenu={(event) => {
                            if (!CLOSABLE_TABS.has(id)) return;
                            event.preventDefault();
                            setTabMenu({
                              tab: id,
                              x: Math.min(event.clientX, window.innerWidth - 160),
                              y: Math.min(event.clientY, window.innerHeight - 60),
                            });
                          }}
                        >
                          <span class="tab-label">{tabLabel(id)}</span>
                          {tabBadges(id)}
                          <Show when={CLOSABLE_TABS.has(id)}>
                            <button
                              class="tab-close"
                              type="button"
                              aria-label={t("tabs.closeTab", { tab: tabLabel(id) })}
                              title={t("tabs.close")}
                              onClick={(event) => {
                                event.stopPropagation();
                                closeTab(id);
                              }}
                            >
                              ×
                            </button>
                          </Show>
                        </div>
                      )}
                    </For>
                    <div
                      class="tab-reopen-wrap"
                      ref={(node) => {
                        reopenRef = node;
                      }}
                    >
                      <button
                        class="tab-reopen"
                        type="button"
                        aria-label={t("tabs.reopen")}
                        title={t("tabs.reopen")}
                        aria-haspopup="menu"
                        aria-expanded={reopenOpen()}
                        onClick={() => {
                          setTabMenu(null);
                          setReopenOpen((open) => !open);
                        }}
                      >
                        ⋯
                      </button>
                      <Show when={reopenOpen()}>
                        <div class="tab-reopen-menu" role="menu">
                          <Show
                            when={closedTabs().length > 0}
                            fallback={<div class="tab-reopen-empty">{t("tabs.allOpen")}</div>}
                          >
                            <For each={closedTabs()}>
                              {(id) => (
                                <button
                                  class="tab-reopen-item"
                                  type="button"
                                  role="menuitem"
                                  onClick={() => reopenTab(id)}
                                >
                                  {tabLabel(id)}
                                </button>
                              )}
                            </For>
                          </Show>
                        </div>
                      </Show>
                    </div>
                  </nav>

                  {/* The terminal stays mounted while another tab is showing, and is
                      hidden rather than unmounted. Recreating it per tab switch threw away
                      the scrollback and re-measured the pane mid-layout, which is what made
                      the terminal refuse to scroll until something resized it. Hidden, the
                      buffer survives and the pane re-fits when it is shown again. The Agents
                      tab can show the same single terminal as a dock, never a second PTY. */}
                  <div
                    class="tab-content"
                    classList={{
                      "tab-content-agents": tab() === "agents",
                      "tab-content-agents-dock":
                        tab() === "agents" && agentsTerminalDock(),
                    }}
                  >
                    <div
                      class="tab-host"
                      classList={{
                        "tab-host-hidden":
                          tab() !== "terminal" &&
                          !(tab() === "agents" && agentsTerminalDock()),
                      }}
                    >
                      <TerminalPane
                        collapsedActions={sidebarHidden() ? sidebarActions(true) : undefined}
                      />
                    </div>
                    <Show when={tab() === "agents"}>
                      <AgentsPanel
                        terminalOpen={agentsTerminalDock()}
                        onToggleTerminal={() => setAgentsTerminal(!agentsTerminalDock())}
                        onOpenTerminal={() => setAgentsTerminal(true)}
                      />
                    </Show>
                    <Show when={tab() === "tasks"}>
                      <TasksPanel />
                    </Show>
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
                  </div>
                  <Show when={sidebarHidden() && !terminalPaneVisible()}>
                    <div class="collapsed-sidebar-dock">{sidebarActions(true)}</div>
                  </Show>
                  <PresentationPanel />
                </div>
              </>
            )}
          </Show>
        </main>
      </div>

      {/* -------------------------------------------------------------- */}
      <TaskSuggestionsPanel />
      <Show when={tabMenu()}>
        {(open) => (
          <>
            <div
              class="context-backdrop"
              onClick={() => setTabMenu(null)}
              onContextMenu={(event) => {
                event.preventDefault();
                setTabMenu(null);
              }}
            />
            <div class="context-menu" style={{ left: `${open().x}px`, top: `${open().y}px` }}>
              <button
                class="context-item"
                onClick={() => {
                  const target = open().tab;
                  setTabMenu(null);
                  closeTab(target);
                }}
              >
                {t("tabs.close")}
              </button>
            </div>
          </>
        )}
      </Show>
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
