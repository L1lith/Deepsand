/**
 * The Agents tab: a tree of the main agent and its subagents, plus read-only transcript panes.
 *
 * DeepCode runs subagents as sessions in one CLI process, so only one of them can be the live
 * terminal at a time. This tab shows the whole tree at once; each pane renders a bounded recent
 * transcript published by the patched CLI, and Focus terminal asks the host to switch the live
 * CLI session. The TerminalPane stays a single instance mounted by the app shell.
 */

import { createEffect, createMemo, createSignal, For, on, onCleanup, Show } from "solid-js";
import * as api from "../lib/api";
import type { AgentFeedView, AgentNodeView, TaskView } from "../lib/types";
import { dateLocale, t } from "../i18n";
import { describeError, selectedProject, store, toast } from "../store";

const MAX_OPEN_PANES = 4;
const ACTIVE_STATUSES = new Set([
  "pending",
  "processing",
  "waiting_for_agent",
  "waiting_for_user",
  "ask_permission",
]);

function paneStorageKey(projectId: string): string {
  return `deepsand.agents.panes.${projectId}`;
}

function loadPanes(projectId: string): string[] {
  try {
    const raw = window.localStorage.getItem(paneStorageKey(projectId));
    const parsed = raw ? JSON.parse(raw) : null;
    if (Array.isArray(parsed) && parsed.every((entry) => typeof entry === "string")) {
      return parsed.slice(0, MAX_OPEN_PANES);
    }
  } catch {
    /* storage may be unavailable; the view still works without persistence */
  }
  return [];
}

function savePanes(projectId: string, panes: string[]) {
  try {
    window.localStorage.setItem(paneStorageKey(projectId), JSON.stringify(panes));
  } catch {
    /* not a reason to fail a view change */
  }
}

function isActiveStatus(status: string): boolean {
  return ACTIVE_STATUSES.has(status);
}

function statusLabel(status: string): string {
  switch (status) {
    case "pending":
      return t("agents.statusPending");
    case "processing":
      return t("agents.statusProcessing");
    case "waiting_for_agent":
      return t("agents.statusWaitingForAgent");
    case "waiting_for_user":
      return t("agents.statusWaitingForUser");
    case "ask_permission":
      return t("agents.statusAskPermission");
    case "completed":
      return t("agents.statusCompleted");
    case "failed":
      return t("agents.statusFailed");
    case "interrupted":
      return t("agents.statusInterrupted");
    case "permission_denied":
      return t("agents.statusPermissionDenied");
    default:
      return status;
  }
}

function statusTone(status: string): string {
  switch (status) {
    case "processing":
    case "pending":
      return "working";
    case "waiting_for_agent":
      return "waiting-agent";
    case "waiting_for_user":
    case "ask_permission":
      return "attention";
    case "completed":
      return "done";
    case "failed":
    case "permission_denied":
      return "failed";
    case "interrupted":
      return "stopped";
    default:
      return "idle";
  }
}

function formatTime(value?: string): string {
  if (!value) return "";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return "";
  try {
    return date.toLocaleTimeString(dateLocale(), { hour: "2-digit", minute: "2-digit" });
  } catch {
    return date.toLocaleTimeString();
  }
}

function roleLabel(role: string): string {
  switch (role) {
    case "user":
      return t("agents.roleUser");
    case "assistant":
      return t("agents.roleAssistant");
    case "tool":
      return t("agents.roleTool");
    default:
      return t("agents.roleSystem");
  }
}

function tokenLabel(tokens?: number): string {
  if (typeof tokens !== "number" || tokens <= 0) return "";
  return t("agents.tokens", { tokens: tokens.toLocaleString() });
}

function AgentPane(props: {
  agent: AgentNodeView;
  feed: AgentFeedView | null | undefined;
  active: boolean;
  running: boolean;
  task?: TaskView;
  onFocus: (sessionId: string) => void;
  onClose: (sessionId: string) => void;
}) {
  let scrollHost: HTMLDivElement | undefined;
  const [follow, setFollow] = createSignal(true);
  const events = () => props.feed?.events ?? [];

  createEffect(() => {
    // Reading the event count makes the effect run as the bounded snapshot replaces its tail.
    const count = events().length;
    if (!follow() || !scrollHost || count === 0) return;
    scrollHost.scrollTop = scrollHost.scrollHeight;
  });

  return (
    <div class="agent-pane" classList={{ "agent-pane-active": props.active }}>
      <div class="agent-pane-head">
        <span class={`agent-dot agent-dot-${statusTone(props.agent.status)}`} />
        <div class="agent-pane-title">
          <strong>{props.agent.name}</strong>
          <span class="agent-pane-desc">
            {props.agent.description || props.agent.summary || ""}
          </span>
        </div>
        <span class="agent-pane-status">{statusLabel(props.agent.status)}</span>
        <Show when={props.agent.attention === "permission"}>
          <span class="badge badge-warn">{t("agents.attentionPermission")}</span>
        </Show>
        <Show when={props.agent.attention === "question"}>
          <span class="badge badge-warn">{t("agents.attentionQuestion")}</span>
        </Show>
        <span class="grow" />
        <Show when={tokenLabel(props.agent.activeTokens)}>
          {(label) => <span class="agent-pane-tokens">{label()}</span>}
        </Show>
        <button
          class="btn btn-sm"
          disabled={!props.running || props.active}
          title={!props.running ? t("agents.startFirst") : undefined}
          onClick={() => props.onFocus(props.agent.sessionId)}
        >
          {props.active ? t("agents.focused") : t("agents.focusTerminal")}
        </button>
        <button
          class="btn btn-ghost btn-sm"
          title={t("agents.closePane")}
          aria-label={t("agents.closePane")}
          onClick={() => props.onClose(props.agent.sessionId)}
        >
          ×
        </button>
      </div>

      <Show when={props.task}>
        {(task) => (
          <div class="agent-pane-task">
            {t("agents.taskLabel", {
              task: task().text.replace(/\s+/g, " ").slice(0, 120),
            })}
          </div>
        )}
      </Show>

      <div class="agent-feed" ref={scrollHost}>
        <Show
          when={events().length > 0}
          fallback={
            <div class="empty small">
              {props.running ? t("agents.feedNoFile") : t("agents.feedEmpty")}
            </div>
          }
        >
          <For each={events()}>
            {(event) => (
              <div class={`agent-event agent-event-${event.role}`}>
                <div class="agent-event-head">
                  <span class={`agent-role agent-role-${event.role}`}>
                    {roleLabel(event.role)}
                  </span>
                  <Show when={event.toolName}>
                    <span class="agent-tool-name">{event.toolName}</span>
                  </Show>
                  <span class="grow" />
                  <Show when={formatTime(event.at)}>
                    {(time) => <span class="agent-event-time">{time()}</span>}
                  </Show>
                </div>
                <pre class="agent-event-text">{event.text}</pre>
              </div>
            )}
          </For>
        </Show>
      </div>

      <div class="agent-pane-foot">
        <label class="row-inline small">
          <input
            type="checkbox"
            checked={follow()}
            onChange={(event) => setFollow(event.currentTarget.checked)}
          />
          {t("agents.follow")}
        </label>
        <span class="grow" />
        <span class="agent-pane-updated">{formatTime(props.feed?.updatedAtMs ? new Date(props.feed.updatedAtMs).toISOString() : undefined)}</span>
      </div>
    </div>
  );
}

function AgentBranch(props: {
  node: AgentNodeView;
  rootId?: string;
  activeSessionId?: string;
  running: boolean;
  childrenOf: (sessionId: string) => AgentNodeView[];
  taskFor: (node: AgentNodeView) => TaskView | undefined;
  onFocus: (sessionId: string) => void;
  onOpenPane: (sessionId: string) => void;
}) {
  const children = () => props.childrenOf(props.node.sessionId);
  const active = () => props.activeSessionId === props.node.sessionId;
  const isMain = () => props.node.sessionId === props.rootId || props.node.depth === 0;

  return (
    <div class="agent-tree-branch">
      <div class="agent-tree-node" classList={{ "agent-tree-node-active": active() }}>
        <span class={`agent-dot agent-dot-${statusTone(props.node.status)}`} />
        <div class="agent-tree-body">
          <div class="agent-tree-title">
            <strong>{props.node.name}</strong>
            <Show when={isMain()}>
              <span class="badge">{t("agents.main")}</span>
            </Show>
            <span class={`agent-status agent-status-${statusTone(props.node.status)}`}>
              {statusLabel(props.node.status)}
            </span>
            <Show when={props.node.attention === "permission"}>
              <span class="badge badge-warn">{t("agents.attentionPermission")}</span>
            </Show>
            <Show when={props.node.attention === "question"}>
              <span class="badge badge-warn">{t("agents.attentionQuestion")}</span>
            </Show>
            <Show when={active()}>
              <span class="badge badge-accent">{t("agents.focused")}</span>
            </Show>
          </div>
          <div class="agent-tree-desc">
            {props.node.description || props.node.summary || ""}
          </div>
          <div class="agent-tree-meta">
            <Show when={tokenLabel(props.node.activeTokens)}>
              {(label) => <span>{label()}</span>}
            </Show>
            <Show when={props.node.tool}>
              {(tool) => <span>{t("agents.toolLabel", { tool: tool() })}</span>}
            </Show>
            <Show when={props.taskFor(props.node)}>
              {(task) => (
                <span class="agent-tree-task">
                  {t("agents.taskLabel", {
                    task: task().text.replace(/\s+/g, " ").slice(0, 80),
                  })}
                </span>
              )}
            </Show>
            <Show when={children().length > 0 && props.node.status === "waiting_for_agent"}>
              <span>{t("agents.waitingOnChildren", { count: children().length })}</span>
            </Show>
          </div>
        </div>
        <div class="agent-tree-actions">
          <button
            class="btn btn-sm"
            disabled={!props.running || active()}
            title={!props.running ? t("agents.startFirst") : undefined}
            onClick={() => props.onFocus(props.node.sessionId)}
          >
            {t("agents.focusTerminal")}
          </button>
          <button
            class="btn btn-ghost btn-sm"
            onClick={() => props.onOpenPane(props.node.sessionId)}
          >
            {t("agents.showPane")}
          </button>
        </div>
      </div>
      <Show when={children().length > 0}>
        <div class="agent-tree-children">
          <For each={children()}>
            {(child) => (
              <AgentBranch
                node={child}
                rootId={props.rootId}
                activeSessionId={props.activeSessionId}
                running={props.running}
                childrenOf={props.childrenOf}
                taskFor={props.taskFor}
                onFocus={props.onFocus}
                onOpenPane={props.onOpenPane}
              />
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}

export function AgentsPanel(props: {
  terminalOpen: boolean;
  onToggleTerminal: () => void;
  onOpenTerminal: () => void;
}) {
  const project = () => selectedProject();
  const snapshot = () =>
    store.agentsProjectId === project()?.id ? store.agents : null;
  const agents = createMemo(() => snapshot()?.agents ?? []);
  const agentById = (sessionId: string) => agents().find((agent) => agent.sessionId === sessionId);
  const mainAgent = () =>
    agentById(snapshot()?.rootSessionId ?? "") ??
    agents().find((agent) => !agent.parentSessionId || agent.depth === 0) ??
    agents()[0];
  const running = () => project()?.running === true;

  const [openPanes, setOpenPanes] = createSignal<string[]>(
    project()?.id ? loadPanes(project()!.id) : [],
  );
  const [feeds, setFeeds] = createSignal<Record<string, AgentFeedView | null>>({});
  let feedSequence = 0;
  let autoOpenedProject: string | null = null;

  // Reset the pane layout when the selected project changes, restoring what was open there.
  createEffect(
    on(
      () => project()?.id,
      (projectId) => {
        autoOpenedProject = null;
        setFeeds({});
        setOpenPanes(projectId ? loadPanes(projectId) : []);
      },
      { defer: true },
    ),
  );

  // Keep the pane list to agents that still exist. On first sight of a project with no saved
  // panes, open the main agent once; closing every pane later must not reopen it on updates.
  createEffect(() => {
    const projectId = project()?.id;
    const list = agents();
    if (!projectId || list.length === 0) return;
    const known = new Set(list.map((agent) => agent.sessionId));
    setOpenPanes((current) => {
      const existing = current.filter((id) => known.has(id));
      let next = existing;
      if (existing.length === 0 && autoOpenedProject !== projectId) {
        const fallback = mainAgent()?.sessionId;
        next = fallback ? [fallback] : [];
      }
      autoOpenedProject = projectId;
      if (next.join("|") !== current.join("|")) savePanes(projectId, next);
      return next;
    });
  });

  // Re-read feeds for the open panes whenever the host says the agent snapshot changed.
  createEffect(() => {
    const projectId = project()?.id;
    void store.agentsRevision;
    const ids = openPanes();
    const sequence = ++feedSequence;
    if (!projectId || ids.length === 0) {
      setFeeds({});
      return;
    }
    void (async () => {
      const next: Record<string, AgentFeedView | null> = {};
      await Promise.all(
        ids.map(async (id) => {
          next[id] = await api.agentFeed(projectId, id).catch(() => null);
        }),
      );
      if (sequence !== feedSequence || project()?.id !== projectId) return;
      setFeeds(next);
    })();
  });

  onCleanup(() => {
    feedSequence += 1;
  });

  function updatePanes(next: string[]) {
    const projectId = project()?.id;
    const limited = next.slice(0, MAX_OPEN_PANES);
    setOpenPanes(limited);
    if (projectId) savePanes(projectId, limited);
  }

  function openPane(sessionId: string) {
    const current = openPanes();
    if (current.includes(sessionId)) return;
    if (current.length >= MAX_OPEN_PANES) {
      updatePanes([...current.slice(1), sessionId]);
    } else {
      updatePanes([...current, sessionId]);
    }
  }

  function closePane(sessionId: string) {
    updatePanes(openPanes().filter((id) => id !== sessionId));
  }

  function openActiveAgents() {
    const list = agents();
    const root = mainAgent();
    const ranked = [...list].sort((a, b) => {
      const aActive = isActiveStatus(a.status) || a.attention ? 1 : 0;
      const bActive = isActiveStatus(b.status) || b.attention ? 1 : 0;
      if (aActive !== bActive) return bActive - aActive;
      if (a.sessionId === root?.sessionId) return -1;
      if (b.sessionId === root?.sessionId) return 1;
      return (a.updateTime ?? "").localeCompare(b.updateTime ?? "");
    });
    updatePanes(ranked.slice(0, MAX_OPEN_PANES).map((agent) => agent.sessionId));
  }

  async function focusAgent(sessionId: string) {
    const current = project();
    if (!current) return;
    if (!current.running) {
      toast("warn", t("agents.focusFailed"), t("agents.startFirst"));
      return;
    }
    try {
      await api.focusAgent(current.id, sessionId);
      props.onOpenTerminal();
    } catch (error) {
      toast("error", t("agents.focusFailed"), describeError(error));
    }
  }

  const childrenByParent = createMemo(() => {
    const map = new Map<string, AgentNodeView[]>();
    for (const agent of agents()) {
      if (!agent.parentSessionId) continue;
      const list = map.get(agent.parentSessionId) ?? [];
      list.push(agent);
      map.set(agent.parentSessionId, list);
    }
    for (const list of map.values()) {
      list.sort((a, b) => a.name.localeCompare(b.name) || a.sessionId.localeCompare(b.sessionId));
    }
    return map;
  });
  const childrenOf = (sessionId: string) => childrenByParent().get(sessionId) ?? [];
  const roots = createMemo(() => {
    const list = agents();
    const known = new Set(list.map((agent) => agent.sessionId));
    const rootId = snapshot()?.rootSessionId;
    return list
      .filter((agent) => !agent.parentSessionId || !known.has(agent.parentSessionId))
      .sort((a, b) => {
        if (a.sessionId === rootId) return -1;
        if (b.sessionId === rootId) return 1;
        return a.name.localeCompare(b.name);
      });
  });
  const tasks = () =>
    store.tasksProjectId === project()?.id ? store.tasks : [];
  const taskFor = (node: AgentNodeView): TaskView | undefined =>
    tasks().find(
      (task) =>
        task.status !== "done" &&
        task.claimedBy &&
        (task.claimedBy === node.name || task.claimedBy === node.sessionId),
    );
  const activeAgent = () => agentById(snapshot()?.activeSessionId ?? "");
  const activeCount = () =>
    agents().filter((agent) => isActiveStatus(agent.status)).length;
  const attentionCount = () => agents().filter((agent) => Boolean(agent.attention)).length;

  return (
    <div class="panel agents-panel">
      <div class="card agents-summary">
        <div class="card-head">
          <div>
            <h3>{t("agents.title")}</h3>
            <p class="muted small">{t("agents.detail")}</p>
          </div>
          <div class="row-inline">
            <span class="chip chip-quiet">{t("agents.activeCount", { count: activeCount() })}</span>
            <Show when={attentionCount() > 0}>
              <span class="badge badge-warn">{t("agents.needsAttention", { count: attentionCount() })}</span>
            </Show>
            <button class="btn btn-sm" onClick={openActiveAgents} disabled={agents().length === 0}>
              {t("agents.openActive")}
            </button>
            <button class="btn btn-sm" onClick={props.onToggleTerminal}>
              {props.terminalOpen ? t("agents.terminalDockHide") : t("agents.terminalDockShow")}
            </button>
          </div>
        </div>
      </div>

      <Show
        when={agents().length > 0}
        fallback={
          <div class="card">
            <div class="empty">{t("agents.graphEmpty")}</div>
          </div>
        }
      >
        <div class="agents-layout">
          <div class="card agents-graph-card">
            <div class="card-head">
              <h3>{t("agents.graphTitle")}</h3>
              <span class="muted small">{t("agents.agentCount", { count: agents().length })}</span>
            </div>
            <div class="agent-tree">
              <For each={roots()}>
                {(node) => (
                  <AgentBranch
                    node={node}
                    rootId={snapshot()?.rootSessionId}
                    activeSessionId={snapshot()?.activeSessionId}
                    running={running()}
                    childrenOf={childrenOf}
                    taskFor={taskFor}
                    onFocus={(id) => void focusAgent(id)}
                    onOpenPane={openPane}
                  />
                )}
              </For>
            </div>
          </div>

          <div class="agents-panes-wrap">
            <div class="card-head agents-panes-head">
              <h3>{t("agents.panesTitle")}</h3>
              <span class="muted small">
                {t("agents.paneCount", { count: openPanes().length })}
              </span>
            </div>
            <Show
              when={openPanes().length > 0}
              fallback={<div class="empty">{t("agents.noPanes")}</div>}
            >
              <div
                class="agents-panes"
                classList={{
                  "agents-panes-multi": openPanes().length > 1,
                  "agents-panes-triple": openPanes().length >= 3,
                }}
              >
                <For each={openPanes()}>
                  {(sessionId) => {
                    const agent = () => agentById(sessionId);
                    return (
                      <Show when={agent()}>
                        {(node) => (
                          <AgentPane
                            agent={node()}
                            feed={feeds()[sessionId]}
                            active={snapshot()?.activeSessionId === sessionId}
                            running={running()}
                            task={taskFor(node())}
                            onFocus={(id) => void focusAgent(id)}
                            onClose={closePane}
                          />
                        )}
                      </Show>
                    );
                  }}
                </For>
              </div>
            </Show>
          </div>
        </div>
      </Show>

      <Show when={props.terminalOpen && activeAgent()}>
        {(agent) => (
          <div class="agents-terminal-note muted small">
            {t("agents.terminalNowShowing", { agent: agent().name })}
          </div>
        )}
      </Show>
    </div>
  );
}
