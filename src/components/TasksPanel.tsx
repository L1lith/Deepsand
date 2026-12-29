/**
 * The task queue tab.
 *
 * Tasks are written here, saved on the project, and optionally dispatched one at a time when
 * the agent is at its prompt. The same list is handed to the agent through its task tools, so
 * the agent can read the backlog, mark a task done, add a follow-up, or park a question on a
 * task while continuing with another one. Files and folders can be attached to a task by drop
 * or the picker; the host keeps their host paths and attaches them inside the sandbox when the
 * task is dispatched.
 */

import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { open } from "@tauri-apps/plugin-dialog";
import * as api from "../lib/api";
import type {
  TaskAttachmentProbeView,
  TaskAttachmentView,
  TaskCompletionPolicy,
  TaskStatus,
  TaskView,
} from "../lib/types";
import { t } from "../i18n";
import { applyTasks, describeError, selectedProject, store, toast } from "../store";
import { Modal } from "./Dialogs";

export type TaskCompletionChoice = "default" | TaskCompletionPolicy;

function completionPolicyLabel(policy: TaskCompletionPolicy): string {
  return policy === "image-approval"
    ? t("tasks.completionImageApproval")
    : t("tasks.completionSilent");
}

interface TaskNotice {
  title: string;
  body?: string;
}

interface PendingAttach {
  target: string;
  paths: string[];
  outside: TaskAttachmentProbeView[];
  large: TaskAttachmentProbeView[];
}

function statusLabel(status: TaskStatus): string {
  switch (status) {
    case "pending":
      return t("tasks.statusPending");
    case "submitted":
      return t("tasks.statusSubmitted");
    case "waiting":
      return t("tasks.statusWaiting");
    case "done":
      return t("common.done");
  }
}

function statusClass(status: TaskStatus): string {
  switch (status) {
    case "pending":
      return "badge";
    case "submitted":
      return "badge badge-accent";
    case "waiting":
      return "badge badge-warn";
    case "done":
      return "badge badge-ok";
  }
}

function pathName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

function TaskAttachments(props: {
  attachments: TaskAttachmentView[];
  editable: boolean;
  busy: boolean;
  onRemove: (path: string) => void;
}) {
  return (
    <Show when={props.attachments.length > 0}>
      <div class="task-attachments">
        <For each={props.attachments}>
          {(attachment) => (
            <span class="task-attachment" title={attachment.path}>
              <span class="task-attachment-kind">
                {attachment.isDir ? t("tasks.folder") : t("tasks.file")}
              </span>
              <span class="task-attachment-name">{attachment.name}</span>
              <Show when={props.editable}>
                <button
                  class="task-attachment-remove"
                  type="button"
                  disabled={props.busy}
                  aria-label={t("tasks.removeAttachment", { name: attachment.name })}
                  title={t("tasks.removeAttachment", { name: attachment.name })}
                  onClick={() => props.onRemove(attachment.path)}
                >
                  ×
                </button>
              </Show>
            </span>
          )}
        </For>
      </div>
    </Show>
  );
}

function TaskRow(props: {
  task: TaskView;
  index: number;
  total: number;
  running: boolean;
  globalPolicy: TaskCompletionPolicy;
  busy: boolean;
  dropActive: boolean;
  answer: string;
  onAnswerInput: (value: string) => void;
  onSaveAnswer: (answer: string) => void;
  onSaveText: (text: string) => Promise<boolean>;
  onPick: (directory: boolean) => void;
  onRemoveAttachment: (path: string) => void;
  onAction: (
    operation: (projectId: string) => Promise<TaskView[]>,
    notice?: TaskNotice,
  ) => void;
}) {
  const [editing, setEditing] = createSignal(false);
  const [editText, setEditText] = createSignal("");
  const isDone = () => props.task.status === "done";
  const isWaiting = () => props.task.status === "waiting";
  const canSend = () => props.task.status === "pending";
  const canSaveAnswer = () => isWaiting() && props.answer.trim().length > 0 && !props.busy;
  const badgeLabel = () =>
    props.task.skipped ? t("tasks.statusSkipped") : statusLabel(props.task.status);
  const badgeClass = () =>
    props.task.skipped ? "badge badge-quiet" : statusClass(props.task.status);

  function startEdit() {
    setEditText(props.task.text);
    setEditing(true);
  }

  async function saveEdit() {
    const text = editText().trim();
    if (!text || props.busy) return;
    if (await props.onSaveText(text)) setEditing(false);
  }

  return (
    <div
      class="task-row"
      classList={{
        "task-row-done": isDone(),
        "task-drop-target": props.dropActive,
      }}
      data-drop-owner="task"
      data-task-drop={props.task.id}
    >
      <div class="task-head">
        <span class={badgeClass()}>{badgeLabel()}</span>
        <span class="task-index">#{props.index + 1}</span>
        <span class="grow" />
        <button
          class="btn btn-ghost btn-sm"
          disabled={props.busy || props.index === 0}
          title={t("tasks.moveUp")}
          aria-label={t("tasks.moveUp")}
          onClick={() =>
            props.onAction((projectId) =>
              api.moveTask(projectId, props.task.id, props.index - 1),
            )
          }
        >
          ↑
        </button>
        <button
          class="btn btn-ghost btn-sm"
          disabled={props.busy || props.index >= props.total - 1}
          title={t("tasks.moveDown")}
          aria-label={t("tasks.moveDown")}
          onClick={() =>
            props.onAction((projectId) =>
              api.moveTask(projectId, props.task.id, props.index + 1),
            )
          }
        >
          ↓
        </button>
      </div>

      <Show when={editing()} fallback={<div class="task-text">{props.task.text}</div>}>
        <div class="field">
          <textarea
            rows="3"
            maxlength="4000"
            value={editText()}
            aria-label={t("tasks.editLabel")}
            onInput={(event) => setEditText(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (event.key === "Escape") {
                event.preventDefault();
                setEditing(false);
              } else if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
                event.preventDefault();
                void saveEdit();
              }
            }}
          />
          <div class="row-inline">
            <button
              class="btn btn-primary btn-sm"
              disabled={props.busy || !editText().trim()}
              onClick={() => void saveEdit()}
            >
              {t("common.save")}
            </button>
            <button
              class="btn btn-ghost btn-sm"
              disabled={props.busy}
              onClick={() => setEditing(false)}
            >
              {t("common.cancel")}
            </button>
          </div>
        </div>
      </Show>

      <TaskAttachments
        attachments={props.task.attachments}
        editable={!isDone()}
        busy={props.busy}
        onRemove={props.onRemoveAttachment}
      />

      <Show when={props.task.claimedBy}>
        {(agent) => (
          <div class="task-claimed">{t("tasks.claimedBy", { agent: agent() })}</div>
        )}
      </Show>

      <Show when={props.task.result}>
        {(result) => (
          <div class="task-result">
            <span class="task-question-label">{t("tasks.resultLabel")}</span>{" "}
            <span class="task-result-text">{result()}</span>
          </div>
        )}
      </Show>

      <Show when={props.task.question}>
        {(question) => (
          <div class="task-question">
            <div class="task-question-label">{t("tasks.question")}</div>
            <div class="task-question-text">{question()}</div>
          </div>
        )}
      </Show>

      <Show when={props.task.answer && !isWaiting()}>
        <div class="task-answer-saved">
          <span class="task-question-label">{t("tasks.answerLabel")}</span>
          <span>{props.task.answer}</span>
        </div>
      </Show>

      <Show when={isWaiting()}>
        <div class="field">
          <label>{t("tasks.answerLabel")}</label>
          <textarea
            rows="2"
            maxlength="2000"
            placeholder={t("tasks.answerPlaceholder")}
            value={props.answer}
            onInput={(event) => props.onAnswerInput(event.currentTarget.value)}
          />
          <div class="row-inline">
            <button
              class="btn btn-primary btn-sm"
              disabled={!canSaveAnswer()}
              onClick={() => props.onSaveAnswer(props.answer)}
            >
              {t("tasks.saveAnswer")}
            </button>
          </div>
        </div>
      </Show>

      <div class="task-actions">
        <label class="row-inline small">
          <input
            type="checkbox"
            checked={props.task.autoSubmit}
            disabled={props.busy || isDone()}
            onChange={(event) =>
              props.onAction((projectId) =>
                api.updateTask(projectId, props.task.id, {
                  autoSubmit: event.currentTarget.checked,
                }),
              )
            }
          />
          {t("tasks.autoSubmit")}
        </label>
        <label class="row-inline small task-completion-control">
          <span>{t("tasks.completionLabel")}</span>
          <select
            class="tool-mode-select task-completion-select"
            value={props.task.completionPolicy ?? "default"}
            disabled={props.busy || isDone()}
            title={t("tasks.completionEffective", {
              policy: completionPolicyLabel(
                props.task.completionPolicy ?? props.globalPolicy,
              ),
            })}
            onChange={(event) => {
              const value = event.currentTarget.value;
              props.onAction((projectId) =>
                api.setTaskCompletionPolicy(
                  projectId,
                  props.task.id,
                  value === "default" ? null : (value as TaskCompletionPolicy),
                ),
              );
            }}
          >
            <option value="default">{t("tasks.completionUseDefault")}</option>
            <option value="silent">{t("tasks.completionSilent")}</option>
            <option value="image-approval">{t("tasks.completionImageApproval")}</option>
          </select>
        </label>
        <Show when={!isDone()}>
          <Show when={!editing()}>
            <button class="btn btn-ghost btn-sm" disabled={props.busy} onClick={startEdit}>
              {t("tasks.edit")}
            </button>
          </Show>
          <button
            class="btn btn-ghost btn-sm"
            disabled={props.busy}
            onClick={() => props.onPick(false)}
          >
            {t("tasks.attachFiles")}
          </button>
          <button
            class="btn btn-ghost btn-sm"
            disabled={props.busy}
            onClick={() => props.onPick(true)}
          >
            {t("tasks.attachFolder")}
          </button>
        </Show>
        <span class="grow" />
        <Show when={canSend()}>
          <button
            class="btn btn-sm"
            disabled={props.busy || !props.running}
            title={!props.running ? t("tasks.startFirst") : undefined}
            onClick={() =>
              props.onAction((projectId) => api.submitTask(projectId, props.task.id), {
                title: t("tasks.queuedTitle"),
                body: t("tasks.queuedBody"),
              })
            }
          >
            {t("tasks.sendNow")}
          </button>
        </Show>
        <Show when={isDone() || props.task.status === "submitted"}>
          <button
            class="btn btn-ghost btn-sm"
            disabled={props.busy}
            onClick={() =>
              props.onAction((projectId) => api.reopenTask(projectId, props.task.id))
            }
          >
            {t("tasks.reopen")}
          </button>
        </Show>
        <Show when={!isDone()}>
          <button
            class="btn btn-ghost btn-sm"
            disabled={props.busy}
            onClick={() =>
              props.onAction((projectId) => api.markTaskDone(projectId, props.task.id))
            }
          >
            {t("tasks.markDone")}
          </button>
        </Show>
        <button
          class="btn btn-ghost btn-sm"
          disabled={props.busy}
          onClick={() =>
            props.onAction((projectId) => api.deleteTask(projectId, props.task.id))
          }
        >
          {t("common.delete")}
        </button>
      </div>
    </div>
  );
}

export function TasksPanel() {
  const project = () => selectedProject();
  const tasks = createMemo(() =>
    store.tasksProjectId === project()?.id ? store.tasks : [],
  );
  const openCount = createMemo(() => tasks().filter((task) => task.status !== "done").length);
  const globalPolicy = (): TaskCompletionPolicy =>
    store.settings?.task_completion_policy ?? "silent";
  const [draft, setDraft] = createSignal("");
  const [autoSubmit, setAutoSubmit] = createSignal(true);
  const [completionChoice, setCompletionChoice] = createSignal<TaskCompletionChoice>("default");
  const [draftAttachments, setDraftAttachments] = createSignal<string[]>([]);
  const [busy, setBusy] = createSignal(false);
  const [dropTarget, setDropTarget] = createSignal<string | null>(null);
  const [pendingAttach, setPendingAttach] = createSignal<PendingAttach | null>(null);
  // Answer drafts live here, keyed by task id, so a routine project refresh that replaces the
  // task objects cannot wipe what the operator is typing.
  const [answerDrafts, setAnswerDrafts] = createSignal<Record<string, string>>({});

  const answerFor = (task: TaskView) => answerDrafts()[task.id] ?? task.answer ?? "";
  function setAnswerDraft(taskId: string, value: string) {
    setAnswerDrafts((current) => ({ ...current, [taskId]: value }));
  }
  function clearAnswerDraft(taskId: string) {
    setAnswerDrafts((current) => {
      if (!(taskId in current)) return current;
      const next = { ...current };
      delete next[taskId];
      return next;
    });
  }

  async function saveAnswer(projectId: string, taskId: string, answer: string) {
    if (busy()) return;
    setBusy(true);
    try {
      applyTasks(projectId, await api.answerTask(projectId, taskId, answer));
      clearAnswerDraft(taskId);
      toast("ok", t("tasks.answerSaved"), t("tasks.answerSavedBody"));
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    } finally {
      setBusy(false);
    }
  }

  async function runTask(
    projectId: string,
    operation: (projectId: string) => Promise<TaskView[]>,
    notice?: TaskNotice,
  ) {
    if (busy()) return;
    setBusy(true);
    try {
      applyTasks(projectId, await operation(projectId));
      if (notice) toast("ok", notice.title, notice.body);
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    } finally {
      setBusy(false);
    }
  }

  async function saveTaskText(taskId: string, text: string): Promise<boolean> {
    const current = project();
    if (!current || busy()) return false;
    setBusy(true);
    try {
      applyTasks(current.id, await api.updateTask(current.id, taskId, { text }));
      return true;
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
      return false;
    } finally {
      setBusy(false);
    }
  }

  function commitAttachments(target: string, paths: string[]) {
    const current = project();
    if (!current || paths.length === 0) return;
    const unique = (list: string[]) =>
      Array.from(new Set(list.map((path) => path.trim()).filter(Boolean)));
    if (target === "new") {
      setDraftAttachments((existing) => unique([...existing, ...paths]));
      return;
    }
    const task = tasks().find((entry) => entry.id === target);
    if (!task) return;
    const next = unique([...task.attachments.map((attachment) => attachment.path), ...paths]);
    void runTask(current.id, (projectId) =>
      api.updateTask(projectId, task.id, { attachments: next }),
    );
  }

  function removeAttachment(target: string, path: string) {
    const current = project();
    if (!current) return;
    if (target === "new") {
      setDraftAttachments((existing) => existing.filter((entry) => entry !== path));
      return;
    }
    const task = tasks().find((entry) => entry.id === target);
    if (!task) return;
    const next = task.attachments
      .map((attachment) => attachment.path)
      .filter((entry) => entry !== path);
    void runTask(current.id, (projectId) =>
      api.updateTask(projectId, task.id, { attachments: next }),
    );
  }

  /** Probe dropped/picked paths, report bad ones, and confirm outside/large ones once. */
  async function attachPaths(target: string, rawPaths: string[]) {
    const current = project();
    if (!current || rawPaths.length === 0) return;
    try {
      const probes = await api.probeTaskAttachments(current.id, rawPaths);
      const problems = probes
        .filter((probe) => probe.problem)
        .map((probe) => `${pathName(probe.path)}: ${probe.problem}`);
      if (problems.length > 0) {
        toast("warn", t("tasks.attachProblem"), problems.join("\n"));
      }
      const valid = probes.filter((probe) => !probe.problem);
      if (valid.length === 0) return;
      const outside = valid.filter((probe) => probe.outside);
      const large = valid.filter((probe) => probe.large);
      const paths = Array.from(new Set(valid.map((probe) => probe.path)));
      if (outside.length > 0 || large.length > 0) {
        setPendingAttach({ target, paths, outside, large });
        return;
      }
      commitAttachments(target, paths);
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    }
  }

  async function pickAttachments(target: string, directory: boolean) {
    try {
      const chosen = await open({
        directory,
        multiple: true,
        title: directory ? t("tasks.attachFolderTitle") : t("tasks.attachFilesTitle"),
      });
      const paths = Array.isArray(chosen) ? chosen : typeof chosen === "string" ? [chosen] : [];
      if (paths.length > 0) await attachPaths(target, paths);
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    }
  }

  function confirmPendingAttach() {
    const pending = pendingAttach();
    if (!pending) return;
    setPendingAttach(null);
    commitAttachments(pending.target, pending.paths);
  }

  async function addTask() {
    const current = project();
    const text = draft().trim();
    if (!current || !text || busy()) return;
    setBusy(true);
    try {
      const policy = completionChoice();
      applyTasks(
        current.id,
        await api.addTask(
          current.id,
          text,
          autoSubmit(),
          draftAttachments(),
          policy === "default" ? null : policy,
        ),
      );
      setDraft("");
      setDraftAttachments([]);
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    } finally {
      setBusy(false);
    }
  }

  // OS file drops arrive through Tauri. Only a task row or the new-task form claims a drop;
  // the terminal pane ignores points over any `[data-drop-owner]` target, so a drop anywhere
  // else in the window never gets typed into the agent.
  onMount(() => {
    let unlisten: (() => void) | undefined;
    void api
      .onDragDrop((payload) => {
        if (payload.kind === "leave") {
          setDropTarget(null);
          return;
        }
        const scale = window.devicePixelRatio || 1;
        const element = document.elementFromPoint(payload.x / scale, payload.y / scale);
        const zone = element?.closest<HTMLElement>("[data-task-drop]");
        const target = zone?.dataset.taskDrop ?? null;
        if (payload.kind === "over") {
          setDropTarget(target);
          return;
        }
        setDropTarget(null);
        if (target && payload.paths.length > 0) void attachPaths(target, payload.paths);
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {
        /* a platform without drag-and-drop still has the picker */
      });
    onCleanup(() => unlisten?.());
  });

  return (
    <div class="panel">
      <Show
        when={project()}
        fallback={<div class="empty">{t("app.noProjectSelected")}</div>}
      >
        {(current) => (
          <>
            <div
              class="card task-add-card"
              classList={{ "task-drop-target": dropTarget() === "new" }}
              data-drop-owner="task"
              data-task-drop="new"
            >
              <h3>{t("tasks.title")}</h3>
              <p class="muted small">{t("tasks.detail")}</p>
              <div class="stack" style={{ "margin-top": "0.7rem" }}>
                <div class="field">
                  <label>{t("tasks.addLabel")}</label>
                  <textarea
                    rows="3"
                    maxlength="4000"
                    placeholder={t("tasks.placeholder")}
                    value={draft()}
                    onInput={(event) => setDraft(event.currentTarget.value)}
                    onKeyDown={(event) => {
                      if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
                        event.preventDefault();
                        void addTask();
                      }
                    }}
                  />
                  <Show when={draftAttachments().length > 0}>
                    <div class="task-attachments">
                      <For each={draftAttachments()}>
                        {(path) => (
                          <span class="task-attachment" title={path}>
                            <span class="task-attachment-kind">{t("tasks.file")}</span>
                            <span class="task-attachment-name">{pathName(path)}</span>
                            <button
                              class="task-attachment-remove"
                              type="button"
                              aria-label={t("tasks.removeAttachment", { name: pathName(path) })}
                              title={t("tasks.removeAttachment", { name: pathName(path) })}
                              onClick={() =>
                                setDraftAttachments((existing) =>
                                  existing.filter((entry) => entry !== path),
                                )
                              }
                            >
                              ×
                            </button>
                          </span>
                        )}
                      </For>
                    </div>
                  </Show>
                  <div class="row-inline">
                    <button
                      class="btn btn-ghost btn-sm"
                      type="button"
                      disabled={busy()}
                      onClick={() => void pickAttachments("new", false)}
                    >
                      {t("tasks.attachFiles")}
                    </button>
                    <button
                      class="btn btn-ghost btn-sm"
                      type="button"
                      disabled={busy()}
                      onClick={() => void pickAttachments("new", true)}
                    >
                      {t("tasks.attachFolder")}
                    </button>
                    <span class="hint">{t("tasks.dropHint")}</span>
                  </div>
                  <label class="row-inline small">
                    <input
                      type="checkbox"
                      checked={autoSubmit()}
                      onChange={(event) => setAutoSubmit(event.currentTarget.checked)}
                    />
                    {t("tasks.autoSubmitAdd")}
                  </label>
                  <label class="row-inline small task-completion-control">
                    <span>{t("tasks.completionLabel")}</span>
                    <select
                      class="tool-mode-select task-completion-select"
                      value={completionChoice()}
                      onChange={(event) =>
                        setCompletionChoice(event.currentTarget.value as TaskCompletionChoice)
                      }
                    >
                      <option value="default">{t("tasks.completionUseDefault")}</option>
                      <option value="silent">{t("tasks.completionSilent")}</option>
                      <option value="image-approval">
                        {t("tasks.completionImageApproval")}
                      </option>
                    </select>
                  </label>
                  <span class="hint">
                    {t("tasks.completionHint", { policy: completionPolicyLabel(globalPolicy()) })}
                  </span>
                  <span class="hint">{t("tasks.addHint")}</span>
                  <div class="row-inline">
                    <button
                      class="btn btn-primary"
                      disabled={busy() || !draft().trim()}
                      onClick={() => void addTask()}
                    >
                      {t("common.add")}
                    </button>
                  </div>
                </div>
              </div>
            </div>

            <div class="card">
              <div class="card-head">
                <h3>{t("tasks.listTitle")}</h3>
                <span class="chip chip-quiet">{t("tasks.count", { count: openCount() })}</span>
              </div>
              <p class="muted small">{t("tasks.agentToolsHint")}</p>
              <Show
                when={tasks().length > 0}
                fallback={<div class="empty">{t("tasks.empty")}</div>}
              >
                <div class="task-list">
                  <For each={tasks()}>
                    {(task, index) => (
                      <TaskRow
                        task={task}
                        index={index()}
                        total={tasks().length}
                        running={current().running}
                        globalPolicy={globalPolicy()}
                        busy={busy()}
                        dropActive={dropTarget() === task.id}
                        answer={answerFor(task)}
                        onAnswerInput={(value) => setAnswerDraft(task.id, value)}
                        onSaveAnswer={(value) => void saveAnswer(current().id, task.id, value)}
                        onSaveText={(text) => saveTaskText(task.id, text)}
                        onPick={(directory) => void pickAttachments(task.id, directory)}
                        onRemoveAttachment={(path) => removeAttachment(task.id, path)}
                        onAction={(operation, notice) =>
                          void runTask(current().id, operation, notice)
                        }
                      />
                    )}
                  </For>
                </div>
              </Show>
            </div>
          </>
        )}
      </Show>

      <Show when={pendingAttach()}>
        {(pending) => (
          <Modal
            title={
              pending().outside.length > 0
                ? t("tasks.attachOutsideTitle")
                : t("tasks.attachLargeTitle")
            }
            subtitle={project()?.name ?? ""}
            onClose={() => setPendingAttach(null)}
            footer={
              <>
                <button class="btn btn-ghost" onClick={() => setPendingAttach(null)}>
                  {t("common.cancel")}
                </button>
                <button class="btn btn-primary" onClick={confirmPendingAttach}>
                  {t("tasks.attachConfirm")}
                </button>
              </>
            }
          >
            <div class="stack">
              <Show when={pending().outside.length > 0}>
                <div class="callout callout-warn">{t("tasks.attachOutsideWarning")}</div>
                <div class="field">
                  <label>{t("tasks.attachOutsideFiles")}</label>
                  <For each={pending().outside}>
                    {(probe) => <div class="request-path mono">{probe.path}</div>}
                  </For>
                </div>
              </Show>
              <Show when={pending().large.length > 0}>
                <div class="callout callout-warn">{t("tasks.attachLargeWarning")}</div>
                <div class="field">
                  <label>{t("tasks.attachOutsideFiles")}</label>
                  <For each={pending().large}>
                    {(probe) => <div class="request-path mono">{probe.path}</div>}
                  </For>
                </div>
              </Show>
              <p class="hint">{t("tasks.attachDispatchHint")}</p>
            </div>
          </Modal>
        )}
      </Show>
    </div>
  );
}
