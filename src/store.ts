/**
 * Application store.
 *
 * A single reactive object holds everything the UI reads. Events from the Rust
 * side mutate it; commands read from it. Keeping the wiring in one place means
 * no component has to know how anything is fetched.
 */

import { createStore } from "solid-js/store";
import type {
  AppInfo,
  AppSettings,
  BlockedEgressView,
  GrantView,
  HostHealth,
  PermissionRequestView,
  PresentationView,
  ProjectView,
  RejectedRequestView,
  TaskView,
  TaskSuggestionView,
  AgentsView,
} from "./lib/types";
import * as api from "./lib/api";
import { decodeBase64 } from "./lib/format";
import { installSoundActivity, playSound } from "./lib/sounds";
import { t } from "./i18n";

/**
 * Something a toast can offer to do, besides being read.
 *
 * The label is translated by the caller, like every other toast string, and `run` is the
 * whole action: the toast has no idea what it does. A rejected promise is not swallowed --
 * the box that raised it says what happened, and the button stays live, because `install_impl`
 * puts the pending update back after a failure so a transient disconnect can be retried.
 */
export interface ToastAction {
  label: string;
  run: () => Promise<void>;
}

export interface Toast {
  id: number;
  kind: "info" | "ok" | "warn" | "error";
  title: string;
  body?: string;
  action?: ToastAction;
}

interface Store {
  ready: boolean;
  /**
   * Presentations the selected project's agent is waiting on.
   *
   * Kept separate from `requests`: these are not permission decisions and are rendered by the
   * presentation panel rather than a dialog. The sandbox is held while one is open, exactly as
   * it is for a dialog, because the agent must not act before the operator answers.
   */
  presentations: PresentationView[];
  fatal: string | null;
  startupNotice: string | null;
  info: AppInfo | null;
  settings: AppSettings | null;
  /**
   * The host's Windows build and recent freeze evidence, or null until asked.
   *
   * Fetched after the first paint, beside the Docker status: it spawns two console utilities.
   */
  hostHealth: HostHealth | null;
  projects: ProjectView[];
  selectedId: string | null;
  /** The selected project's task queue. Kept with its project id so a late answer cannot leak across projects. */
  tasks: TaskView[];
  tasksProjectId: string | null;
  /** Agent-proposed task sets waiting for the operator's non-blocking popup. */
  taskSuggestions: TaskSuggestionView[];
  taskSuggestionsProjectId: string | null;
  /** The selected project's agent tree snapshot, or null before the CLI publishes one. */
  agents: AgentsView | null;
  agentsProjectId: string | null;
  /** Bumped on every agents://changed notification so open transcript panes re-read. */
  agentsRevision: number;
  grants: GrantView[];
  requests: PermissionRequestView[];
  rejected: RejectedRequestView[];
  blockedEgress: BlockedEgressView[];
  audit: string[];
  buildLog: string[];
  building: boolean;
  /// The image a launch is waiting for a build of, or null. Held apart from `building` so a
  /// wait can never leave the progress bar unable to close.
  buildWait: string | null;
  /**
   * Bumped whenever the operator's own DeepCode settings file changes on disk.
   *
   * A counter rather than a copy of the file: the answers that depend on it -- what "Defer to
   * Config" resolves to, whether the thinking switch is deferring -- are the backend's to give,
   * and a view that has already loaded re-reads them when this moves. It exists because the app
   * used to read that file once at startup and keep showing that answer, so a model changed in
   * the editor did not reach the window until it was restarted.
   */
  configRevision: number;
  /**
   * The project whose session is being started, restarted or stopped right now, if any.
   *
   * This lives here rather than in each button because two buttons did own a copy of it and
   * disagreed: the header's and the terminal's each had a local signal, so a run that failed
   * could leave one greyed out for good while the other was fine. One project, one answer.
   */
  sessionBusy: string | null;
  /**
   * The image being built, and how far along it is.
   *
   * `null` progress means the build has not reported a step yet, which is different
   * from zero: the bar is indeterminate in that case rather than claiming to be
   * stalled at the start.
   */
  buildImage: string | null;
  buildProgress: { step: number; total: number } | null;
  toasts: Toast[];
  /** Terminal output queued while a project is not on screen. */
  sessionErrors: Record<string, string>;
}

const [store, setStore] = createStore<Store>({
  ready: false,
  fatal: null,
  startupNotice: null,
  info: null,
  settings: null,
  hostHealth: null,
  projects: [],
  selectedId: null,
  tasks: [],
  tasksProjectId: null,
  taskSuggestions: [],
  taskSuggestionsProjectId: null,
  agents: null,
  agentsProjectId: null,
  agentsRevision: 0,
  grants: [],
  requests: [],
  presentations: [],
  rejected: [],
  blockedEgress: [],
  audit: [],
  buildLog: [],
  building: false,
  buildWait: null,
  configRevision: 0,
  sessionBusy: null,
  buildImage: null,
  buildProgress: null,
  toasts: [],
  sessionErrors: {},
});

export { store };

let toastSeq = 0;

export function toast(
  kind: Toast["kind"],
  title: string,
  body?: string,
  action?: ToastAction,
) {
  // An error box stays until it is closed, so an identical one already on screen says the
  // same thing twice. This is a backstop for duplicated delivery paths; the start path also
  // keeps foreground errors and background `SESSION_STATUS` errors from both firing.
  if (kind === "error") {
    const existing = store.toasts.find(
      (entry) =>
        entry.kind === "error" &&
        entry.title === title &&
        (entry.body ?? "") === (body ?? ""),
    );
    if (existing) return existing.id;
  }
  const id = ++toastSeq;
  setStore("toasts", (list) => [...list, { id, kind, title, body, action }]);
  if (kind === "error" || kind === "warn") {
    // Written down as well as shown. The box can be dismissed by a stray click and dies with
    // the window, which is how a message worth keeping went missing.
    void api.logUiEvent(kind, body ? `${title}\n${body}` : title);
  }
  // A box with something to press does not time out. Six seconds is enough to read a
  // sentence and not enough to decide to replace the running app, and a button that
  // disappears while it is being considered is worse than no button.
  if (kind !== "error" && !action) {
    window.setTimeout(() => dismissToast(id), 6000);
  }
  return id;
}

export function dismissToast(id: number) {
  setStore("toasts", (list) => list.filter((entry) => entry.id !== id));
}

/* ------------------------------------------------------------------------- */
/* Derived helpers                                                            */
/* ------------------------------------------------------------------------- */

export function selectedProject(): ProjectView | undefined {
  const id = store.selectedId;
  if (!id) return undefined;
  return store.projects.find((project) => project.id === id);
}

/** The oldest presentation waiting for this project, or nothing. */
export function presentationFor(projectId: string | null | undefined): PresentationView | undefined {
  if (!projectId) return undefined;
  return store.presentations
    .filter((presentation) => presentation.projectId === projectId)
    .sort((a, b) => a.receivedAtMs - b.receivedAtMs)[0];
}

/** Human-readable explanation for a thrown command error. */
export function describeError(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}

/* ------------------------------------------------------------------------- */
/* Loading                                                                    */
/* ------------------------------------------------------------------------- */

export async function bootstrap() {
  try {
    // In parallel, because these are four independent local calls and awaiting them in
    // sequence made the window's first paint the sum of their latencies rather than the
    // slowest one.
    const [info, notice] = await Promise.all([api.appInfo(), api.startupError()]);
    setStore({ info, settings: info.settings });
    if (notice) {
      setStore("startupNotice", notice);
      void api.logUiEvent("warn", `startup notice: ${notice}`);
    }
    await Promise.all([refreshProjects(), refreshRequests()]);
    setStore("ready", true);
    // Then Docker. Not awaited: the app is usable now, and a probe is three CLI calls, so
    // the status strip fills in when it answers instead of holding up the window.
    void refreshDockerStatus();
    // And the host's own compatibility record, for the launch warning. Also not awaited:
    // it spawns two console utilities and the window is already usable.
    void refreshHostHealth();
  } catch (error) {
    const text = describeError(error);
    setStore({ fatal: text, ready: true });
    // The window could not start. There is nowhere else for this to be read.
    void api.logUiEvent("error", `the window could not start: ${text}`);
  }
}

/**
 * Ask the backend about Docker, and put the answer where the status strip reads it.
 *
 * Separate from `bootstrap` on purpose: this is the slow part of starting up and none of
 * the first paint depends on it. A failure leaves `docker` as null, which the strip renders
 * as "checking" -- the honest state, rather than claiming the daemon is unreachable when
 * what failed was the question.
 */
let dockerRetry: number | null = null;

/**
 * Ask the backend for the host's Windows build and recent freeze evidence.
 *
 * The launch warning reads this. A failure is silent: the warning is a courtesy, and
 * `deepsandctl doctor` plus the log remain the places the detail survives.
 */
export async function refreshHostHealth() {
  try {
    setStore("hostHealth", await api.hostHealth());
  } catch {
    setStore("hostHealth", null);
  }
}

/**
 * Ask the backend about Docker, and put the answer where the status strip reads it.
 *
 * Separate from `bootstrap` on purpose: this is the slow part of starting up and none of the
 * first paint depends on it.
 *
 * A "no" is not an answer to keep. Docker Desktop is routinely still starting when the window
 * opens, and a probe taken then answers "the daemon is not reachable" -- which the app then
 * went on saying for the rest of the session, with Docker plainly running, because nothing
 * asked again. So while the answer is no, it keeps asking, until it is yes.
 */
export async function refreshDockerStatus() {
  try {
    const docker = await api.dockerStatus();
    setStore("info", "docker", docker);
    // "Asleep for idleness" is a settled answer, not a failure to retry: the next Run or the
    // Start button wakes it, and polling a daemon the app itself stopped would be noise.
    if (docker.available || docker.idle_sleep) {
      if (dockerRetry !== null) {
        window.clearTimeout(dockerRetry);
        dockerRetry = null;
      }
    } else {
      scheduleDockerRetry();
    }
  } catch {
    // The question failed rather than answering. Ask again: `info.docker` keeps whatever it
    // said last, which is the honest state of knowledge.
    scheduleDockerRetry();
  }
}

/** Look again in a moment, unless a look is already scheduled. */
function scheduleDockerRetry() {
  if (dockerRetry !== null) return;
  dockerRetry = window.setTimeout(() => {
    dockerRetry = null;
    void refreshDockerStatus();
  }, 10_000);
}

/**
 * Restart Docker's engine — including the WSL process it runs in — and refresh what the window
 * knows about it.
 *
 * One implementation for the two surfaces that offer it (the status strip and the project
 * pane's callout). Throws with the backend's own message when the runtime does not come back;
 * a caller that had a launch in flight decides for itself whether to retry it, because only
 * the caller knows that.
 */
export async function restartDocker(): Promise<void> {
  await api.restartDockerRuntime();
  // The backend has already dropped its `runtime_wedged` verdict, so this is what turns the
  // status strip back to "Docker <version>" rather than leaving it on the refusal.
  await refreshDockerStatus();
}

/**
 * Start a stopped Docker Desktop.
 *
 * Separate from `restartDocker` because the host runs a different plan: a start runs
 * `docker desktop start` and nothing else, while a restart stops Docker Desktop and ends the
 * WSL distro its engine runs in. The caller chooses from what the status strip knows; neither
 * function decides for itself, so a wedged Desktop is restarted rather than merely started.
 */
export async function startDocker(): Promise<void> {
  await api.startDockerRuntime();
  await refreshDockerStatus();
}

/**
 * Is this failure Docker failing to answer, rather than something about the project?
 *
 * The sharing probe's silence says "did not answer within 15s", a start-path leash timeout says
 * "gave no answer within", and `docker_status` says "container runtime is not answering". They
 * all mean the same thing: restarting the engine is the only in-app action, and retrying the
 * mount is not. The distinction matters because an error box that offers "try again" for a
 * wedged file-sharing layer teaches the operator to press a button that cannot work.
 */
export function dockerIsNotAnswering(error: unknown): boolean {
  const text = describeError(error);
  return (
    text.includes("did not answer within") ||
    text.includes("gave no answer within") ||
    text.includes("did not answer after it was started") ||
    text.includes("file sharing not responding") ||
    text.includes("container runtime is not answering")
  );
}

/**
 * Whether a failed start is already explained by the runtime image build failure toast.
 *
 * A Run waiting for a build receives the detailed build error through `BUILD_DONE`, then the
 * start command rejects with a shorter "image was not built" sentence. Showing both boxes
 * reports one failure twice; the build box has the useful detail, so the start caller stays
 * quiet for this case.
 */
export function startFailureHandledByBuildEvent(error: unknown): boolean {
  const text = describeError(error);
  return (
    text.startsWith("the runtime image for this project") &&
    (text.includes("could not be built") || text.includes("was not built")) &&
    !text.includes("still being built")
  );
}

/**
 * The action a refused start offers when the refusal was Docker not answering.
 *
 * This is the same restart-and-retry the terminal's callout offers, put on the error box itself:
 * the operator should not have to find another tab to reach the only thing that can help. The
 * retry can fail for the same reason -- a Docker Desktop restart that did not take, or a wedge
 * that survived it -- so the new failure is reported with the action again rather than as a dead
 * end.
 */
export function restartDockerAction(
  projectId: string,
  projectName: string,
  onStarted?: () => void,
): ToastAction {
  return {
    label: t("terminal.restartDockerAndRetry"),
    run: async () => {
      await sessionOperation(projectId, async () => {
        try {
          await restartDocker();
        } catch (error) {
          toast("error", t("app.couldNotRestartDocker"), describeError(error));
          return;
        }
        try {
          await api.startSession(projectId, true);
          toast("ok", t("terminal.restartedDocker", { name: projectName }));
          onStarted?.();
        } catch (error) {
          if (startFailureHandledByBuildEvent(error)) return;
          const body = describeError(error);
          toast(
            "error",
            t("terminal.startFailed"),
            body,
            dockerIsNotAnswering(error)
              ? restartDockerAction(projectId, projectName, onStarted)
              : undefined,
          );
        }
      });
    },
  };
}

export async function refreshProjects() {
  const projects = await api.listProjects();
  setStore("projects", projects);
  // Keep a valid selection: fall back to the first project.
  if (!store.selectedId || !projects.some((p) => p.id === store.selectedId)) {
    setStore("selectedId", projects.length > 0 ? projects[0].id : null);
    if (projects.length > 0) await refreshProjectData(projects[0].id);
    else {
      setStore({
        grants: [],
        audit: [],
        tasks: [],
        tasksProjectId: null,
        taskSuggestions: [],
        taskSuggestionsProjectId: null,
        agents: null,
        agentsProjectId: null,
        agentsRevision: 0,
      });
    }
  }
}

export async function selectProject(projectId: string) {
  setStore({
    selectedId: projectId,
    tasks: [],
    tasksProjectId: projectId,
    taskSuggestions: [],
    taskSuggestionsProjectId: projectId,
    agents: null,
    agentsProjectId: projectId,
    agentsRevision: 0,
  });
  await refreshProjectData(projectId);
}

/**
 * Move a project to an index in the sidebar.
 *
 * Optimistic: the row lands where it was dropped at once, then the store's own answer replaces
 * the list, so the drawn order is always the order the store holds. A refusal re-reads the list
 * rather than leaving the guess standing.
 */
export async function moveProject(projectId: string, toIndex: number): Promise<void> {
  const from = store.projects.findIndex((entry) => entry.id === projectId);
  if (from >= 0 && from !== toIndex) {
    setStore("projects", (list) => {
      const next = [...list];
      const [moved] = next.splice(from, 1);
      next.splice(Math.min(Math.max(toIndex, 0), next.length), 0, moved);
      return next;
    });
  }
  try {
    setStore("projects", await api.moveProject(projectId, toIndex));
  } catch (error) {
    toast("error", t("toast.reorderFailedTitle"), describeError(error));
    await refreshProjects();
  }
}

/**
 * Change a project's sidebar label.
 *
 * The backend returns the updated project, and only that row is replaced: the order, the
 * selection and every other row stay exactly where they were.
 */
export async function renameProject(projectId: string, name: string): Promise<ProjectView> {
  const updated = await api.renameProject(projectId, name);
  setStore("projects", (list) =>
    list.map((entry) => (entry.id === updated.id ? updated : entry)),
  );
  return updated;
}

/** Open a project's working directory in the machine's file manager. */
export async function revealProjectDir(projectId: string): Promise<void> {
  try {
    await api.revealProjectDir(projectId);
  } catch (error) {
    toast("error", t("toast.revealProjectFailed"), describeError(error));
  }
}

/** Open one shared directory in the machine's file manager. */
export async function revealGrantDir(projectId: string, grantId: string): Promise<void> {
  try {
    await api.revealGrantDir(projectId, grantId);
  } catch (error) {
    toast("error", t("toast.revealGrantFailed"), describeError(error));
  }
}

/** Drop a host from the "blocked" list once the operator has allowed it. */
export function clearBlockedEgress(host?: string) {
  if (!host) {
    setStore("blockedEgress", []);
    return;
  }
  setStore("blockedEgress", (list) => list.filter((entry) => entry.host !== host));
}

export async function refreshProjectData(projectId: string) {
  const [grants, audit, presentations, tasks, taskSuggestions, agents] = await Promise.all([
    api.listGrants(projectId),
    api.auditLog(projectId, 200),
    // A missing presentation list must not stop the Permissions tab loading; the panel is
    // an enhancement over the terminal, not a dependency of it.
    api.listPendingPresentations(projectId).catch(() => [] as PresentationView[]),
    api.listTasks(projectId).catch(() => [] as TaskView[]),
    api.listTaskSuggestions(projectId).catch(() => [] as TaskSuggestionView[]),
    api.listAgents(projectId).catch(() => null),
  ]);
  setStore({ grants, audit, presentations });
  // A late answer for a project the operator has already switched away from must not
  // put that project's tasks, suggestions or agents under the new heading.
  if (store.selectedId === projectId) {
    setStore({
      tasks,
      tasksProjectId: projectId,
      taskSuggestions,
      taskSuggestionsProjectId: projectId,
      agents,
      agentsProjectId: projectId,
    });
  }
}

/** Re-read the selected project's pending agent task suggestions. */
export async function refreshTaskSuggestions(projectId: string) {
  const taskSuggestions = await api
    .listTaskSuggestions(projectId)
    .catch(() => [] as TaskSuggestionView[]);
  if (store.selectedId !== projectId) return;
  setStore({ taskSuggestions, taskSuggestionsProjectId: projectId });
}

/** Re-read the selected project's agent tree and notify open transcript panes to refresh. */
export async function refreshAgents(projectId: string) {
  const agents = await api.listAgents(projectId).catch(() => null);
  if (store.selectedId !== projectId) return;
  setStore({
    agents,
    agentsProjectId: projectId,
    agentsRevision: store.agentsRevision + 1,
  });
}

/** Replace the selected project's task list with the answer a task command returned. */
export function applyTasks(projectId: string, tasks: TaskView[]) {
  if (store.selectedId === projectId) {
    setStore({ tasks, tasksProjectId: projectId });
  }
}

export async function refreshSettings() {
  const [settings, info] = await Promise.all([api.getSettings(), api.appInfo()]);
  // `app_info` deliberately carries no Docker status: probing for it there put three Docker
  // CLI calls in front of the window's first paint. So keep the one already known -- replacing
  // it with null puts the strip back to "Checking Docker…" every time settings are reloaded,
  // which is what the operator saw as the app losing track of a daemon that was running.
  setStore({ settings, info: { ...info, docker: store.info?.docker ?? info.docker } });
}

/**
 * Ask the build that is running to stop.
 *
 * The build's own verdict arrives through the usual events -- the failure says it was stopped
 * rather than reporting a break -- so this only has to send the request and say what happened
 * to it. Both the header and the progress bar call this, so there is one implementation of the
 * decision and two places to make it from.
 */
export async function cancelBuild() {
  try {
    const stopped = await api.cancelBuild(store.buildImage);
    if (stopped.length > 0) {
      toast("info", t("toast.cancelBuildTitle"), t("toast.cancelBuildBody"));
    } else {
      toast("warn", t("toast.nothingToStopTitle"), t("toast.nothingToStopBody"));
    }
  } catch (error) {
    toast("error", t("toast.cancelBuildFailed"), describeError(error));
  }
}

/**
 * How long an operation on a session may stay "in flight" before the button is let go.
 *
 * A first Run builds an image, which takes minutes, so this is not a timeout on the work --
 * it is a floor on how long the operator can be locked out. The backend answers in every case
 * it knows about; this is for the case it does not answer at all, and fifteen minutes of a
 * disabled button with no explanation is what that looks like from the outside.
 */
const SESSION_BUSY_CEILING_MS = 15 * 60 * 1000;
let sessionBusyTimer: number | null = null;

/**
 * Run an operation on a project's session, with the button state kept where every button reads
 * it, and released whether the answer is a success, a failure, or nothing at all.
 *
 * The last case is the one that was missing: `finally` releases the button when a promise
 * settles, which is every outcome except the promise never settling -- and a start that never
 * answered left the button greyed out for the rest of the session, with the only way back being
 * to restart the app.
 */
export async function sessionOperation(
  projectId: string,
  run: () => Promise<unknown>,
): Promise<void> {
  if (store.sessionBusy !== null) {
    // Only this project's buttons are disabled, so a click on another project's Run would
    // otherwise do nothing at all, which reads as a broken button rather than as a queue.
    toast(
      "warn",
      t("toast.sessionBusyTitle"),
      t("toast.sessionBusyBody"),
    );
    return;
  }
  setStore("sessionBusy", projectId);
  if (sessionBusyTimer !== null) window.clearTimeout(sessionBusyTimer);
  sessionBusyTimer = window.setTimeout(() => {
    sessionBusyTimer = null;
    if (store.sessionBusy !== projectId) return;
    setStore("sessionBusy", null);
    toast(
      "warn",
      t("toast.sessionHungTitle"),
      t("toast.sessionHungBody"),
    );
    void api.logUiEvent(
      "warn",
      `a session operation for ${projectId} did not answer within fifteen minutes`,
    );
  }, SESSION_BUSY_CEILING_MS);

  try {
    await run();
  } catch (error) {
    // A session operation that failed is exactly when the daemon's health may have changed, and the
    // only thing that shows the restart control is the status probe. Without this the window kept a
    // stale "Docker is fine" and a start that failed because the runtime stopped answering left an
    // error box with nothing to press beside it.
    void refreshDockerStatus();
    throw error;
  } finally {
    releaseSession(projectId);
  }
}

/** Let go of the button, for a project whose operation has finished or has been answered. */
export function releaseSession(projectId: string) {
  if (store.sessionBusy !== projectId) return;
  if (sessionBusyTimer !== null) {
    window.clearTimeout(sessionBusyTimer);
    sessionBusyTimer = null;
  }
  setStore("sessionBusy", null);
}

export async function refreshRequests() {
  const requests = await api.listPendingRequests();
  setStore("requests", requests);
}

/* ------------------------------------------------------------------------- */
/* Event wiring                                                               */
/* ------------------------------------------------------------------------- */

/** Register every backend listener. Returns a disposer. */
export async function wireEvents(): Promise<() => void> {
  installSoundActivity();
  const unlisteners = await Promise.all([
    api.onTerminalOutput((payload) => {
      const listeners = terminalSinks.get(payload.projectId);
      if (!listeners || listeners.size === 0) return;
      const bytes = decodeBase64(payload.data);
      for (const sink of listeners) sink(bytes);
    }),

    api.onFreeTerminalOutput((payload) => {
      const listeners = freeTerminalSinks.get(payload.projectId);
      if (!listeners || listeners.size === 0) return;
      const bytes = decodeBase64(payload.data);
      for (const sink of listeners) sink(bytes);
    }),

    api.onTerminalExit((payload) => {
      setStore("sessionErrors", payload.projectId, "");
      void refreshProjects();
      // A stop the operator asked for needs no announcement: the button already said it.
      if (payload.expected) return;
      if (payload.restarting) {
        toast(
          "info",
          t("toast.restartingDeepCodeTitle"),
          t("toast.restartingDeepCodeBody", { code: payload.code }),
        );
        return;
      }
      if (payload.gaveUp) {
        playSound(store.settings?.sound_effects, "session");
        toast(
          "error",
          t("toast.deepcodeKeepsExitingTitle"),
          t("toast.deepcodeKeepsExitingBody"),
        );
        return;
      }
      if (payload.code !== 0) {
        playSound(store.settings?.sound_effects, "session");
        toast("warn", t("toast.sandboxStoppedTitle"), t("toast.sandboxStoppedBody", { code: payload.code }));
      }
    }),

    api.onSessionStatus((payload) => {
      if (payload.status === "stopped") {
        // The session's pending set died with it. Hide its popups instead of leaving a dialog
        // that cannot be answered; the request files stay on disk and the next Run's broker
        // announces them again. A user answer removes those files, so this is not a re-open of
        // something already decided.
        setStore("presentations", (list) =>
          list.filter((entry) => entry.projectId !== payload.projectId),
        );
        setStore("requests", (list) =>
          list.filter((entry) => entry.projectId !== payload.projectId),
        );
      }
      void refreshProjects();
      // A background start -- the automatic restart after an unexpected exit, or the
      // resume-on-launch -- has no promise for the window to catch, so its failure arrives here.
      // Re-reading Docker is the same rule as a failed manual operation: the answer may have
      // changed, and the restart control is what the status probe draws.
      if (payload.error) {
        playSound(store.settings?.sound_effects, "session");
        const failed = store.projects.find((project) => project.id === payload.projectId);
        toast(
          "error",
          t("terminal.startFailed"),
          payload.error,
          dockerIsNotAnswering(payload.error)
            ? restartDockerAction(payload.projectId, failed?.name ?? payload.projectId)
            : undefined,
        );
        void refreshDockerStatus();
      }
    }),

    api.onBrokerRequest(async (request) => {
      const known = store.requests.some((entry) => entry.id === request.id);
      setStore("requests", (list) =>
        known ? list : [...list, request],
      );
      if (!known) playSound(store.settings?.sound_effects, "request");
      void refreshProjects();
    }),

    api.onPresentationRequest((presentation) => {
      const known = store.presentations.some((entry) => entry.id === presentation.id);
      setStore("presentations", (list) =>
        known ? list : [...list, presentation],
      );
      if (!known) playSound(store.settings?.sound_effects, "presentation");
    }),

    api.onPresentationResolved((payload) => {
      setStore("presentations", (list) =>
        list.filter((entry) => entry.id !== payload.requestId),
      );
    }),

    api.onBrokerResolved((payload) => {
      setStore("requests", (list) => list.filter((entry) => entry.id !== payload.requestId));
      void refreshProjects();
      if (payload.decision === "allow") {
        toast("ok", t("toast.accessGrantedTitle"), t("toast.accessGrantedBody"));
      }
    }),

    api.onBrokerRejected((payload) => {
      setStore("rejected", (list) => [...list.slice(-24), payload]);
    }),

    api.onEgressBlocked((payload) => {
      setStore("blockedEgress", (list) =>
        list.some((entry) => entry.host === payload.host) ? list : [...list.slice(-24), payload],
      );
      void refreshSettings();
    }),

    api.onBuildLog((payload) => {
      setStore("buildLog", (list) => [...list.slice(-600), payload.line]);
      // A build can start without the UI asking: `start_session` builds the image on
      // the first Run for a tool selection. So the log arriving is what marks a build
      // as in progress, not the button that used to be the only way to start one.
      if (!store.building) {
        setStore("building", true);
        setStore("buildProgress", null);
        setStore("buildImage", null);
      }
    }),

    api.onBuildWait((payload) => {
      setStore("buildWait", payload.image);
      if (payload.image) {
        setStore("buildImage", payload.image);
      }
    }),

    api.onBuildProgress((payload) => {
      setStore("building", true);
      setStore("buildImage", payload.image);
      setStore("buildProgress", { step: payload.step, total: payload.total });
    }),

    api.onBuildDone((payload) => {
      setStore("building", false);
      setStore("buildWait", null);
      setStore("buildProgress", null);
      setStore("buildImage", null);
      if (payload.ok) {
        playSound(store.settings?.sound_effects, "build");
        toast("ok", t("toast.imageBuiltTitle"));
        void refreshSettings();
      } else {
        playSound(store.settings?.sound_effects, "build");
        toast("error", t("toast.imageBuildFailedTitle"), payload.detail);
      }
    }),

    // The host's settings file is watched by the backend; this is the window being told to
    // re-read what depends on it.
    /**
     * A tool-version check found something. The window says so, because the alternative is a
     * cache quietly emptying itself and the next build taking minutes longer for no visible
     * reason.
     */
    api.onToolUpdatesChecked((report) => {
      const first = report.notes[0] ?? "some cached tools have moved on";
      toast(
        "info",
        t("toast.toolsOutOfDateTitle"),
        t("toast.toolsOutOfDateBody", { note: first }),
      );
    }),

    api.onHostConfigChanged(() => {
      setStore("configRevision", store.configRevision + 1);
      void api.logUiEvent("info", "the DeepCode settings file changed; re-read it");
    }),

    api.onAgentsChanged((payload) => {
      if (payload.projectId === store.selectedId) void refreshAgents(payload.projectId);
    }),

    api.onTaskSuggestionsChanged((payload) => {
      if (payload.projectId === store.selectedId) {
        void refreshTaskSuggestions(payload.projectId);
      }
    }),

    api.onStateChanged(() => {
      void refreshProjects();
      const current = store.selectedId;
      if (current) void refreshProjectData(current);
      // Docker appearing or disappearing is announced the same way, and the status shown to
      // the operator lives in `info`. This used to re-read it through `refreshSettings`, which
      // stopped carrying it when the probe moved off the startup path -- so the announcement
      // arrived and nothing was re-read. Ask for it directly.
      void refreshDockerStatus();
      void refreshSettings();
    }),
  ]);

  // Docker Desktop is usually started *because* the window said it was not running. Coming
  // back to the window is the moment to look again, rather than waiting up to ten seconds.
  const onFocus = () => {
    if (store.info?.docker?.available === false) void refreshDockerStatus();
  };
  window.addEventListener("focus", onFocus);

  // One quiet check for a newer Deepsand, a few seconds in so it does not compete with
  // the startup sweep and the Docker probe.
  //
  // Only a positive answer is worth interrupting for. A laptop that is offline, or a
  // GitHub that is rate-limiting, is not news -- and a toast saying "could not check for
  // updates" every launch is exactly the kind of noise that trains people to ignore
  // toasts. The Settings dialog shows that state when it is asked.
  //
  // The box carries the install itself, because the moment somebody decides they want the
  // new version is the moment they are reading that sentence, not after they have found
  // Settings. Installing replaces this binary and restarts the app, which stops whatever is
  // running -- so when something *is* running, that is said in the same box, before the click.
  window.setTimeout(() => {
    void api
      .checkForUpdates()
      .then((result) => {
        if (!result.update) return;
        const running = store.projects.filter((project) => project.running).length;
        const warning =
          running > 0
            ? t("settings.installWarning", {
                target:
                  running === 1
                    ? t("settings.theRunningSandbox")
                    : t("settings.allRunningSandboxes", { count: running }),
              })
            : null;
        toast(
          "info",
          t("toast.updateAvailableTitle", { version: result.update.version }),
          [t("toast.updateAvailableBody"), warning].filter(Boolean).join("\n\n"),
          {
            label: t("toast.updateInstallNow"),
            run: () => api.installUpdate(),
          },
        );
      })
      .catch(() => undefined);
  }, 5000);

  return () => {
    window.removeEventListener("focus", onFocus);
    for (const unlisten of unlisteners) {
      try {
        unlisten();
      } catch {
        /* the window may already be gone */
      }
    }
  };
}

/* ------------------------------------------------------------------------- */
/* Terminal fan-out                                                           */
/* ------------------------------------------------------------------------- */

type TerminalSink = (bytes: Uint8Array) => void;

/**
 * Terminal output is delivered by event with no buffering, so a terminal that
 * is not currently mounted would lose it. The pane registers a sink while it is
 * on screen; the Rust side keeps the PTY alive either way.
 */
const terminalSinks = new Map<string, Set<TerminalSink>>();
/** The same fan-out for the operator's plain shell; kept apart from the agent's stream. */
const freeTerminalSinks = new Map<string, Set<TerminalSink>>();

export function attachTerminal(projectId: string, sink: TerminalSink): () => void {
  let set = terminalSinks.get(projectId);
  if (!set) {
    set = new Set();
    terminalSinks.set(projectId, set);
  }
  set.add(sink);
  return () => {
    const current = terminalSinks.get(projectId);
    if (!current) return;
    current.delete(sink);
    if (current.size === 0) terminalSinks.delete(projectId);
  };
}

export function attachFreeTerminal(projectId: string, sink: TerminalSink): () => void {
  let set = freeTerminalSinks.get(projectId);
  if (!set) {
    set = new Set();
    freeTerminalSinks.set(projectId, set);
  }
  set.add(sink);
  return () => {
    const current = freeTerminalSinks.get(projectId);
    if (!current) return;
    current.delete(sink);
    if (current.size === 0) freeTerminalSinks.delete(projectId);
  };
}
