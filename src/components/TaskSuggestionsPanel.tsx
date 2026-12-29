/**
 * Non-blocking popup for task sets the agent proposed with `deepsand_suggest_tasks`.
 *
 * The agent's tool call returns immediately and does not freeze the sandbox, so this sits over
 * the window as a dismissible card rather than a blocking modal. Every proposed entry can be
 * unchecked or edited; only the checked, non-empty texts are added to the project's task queue,
 * always pending with auto-send off.
 */

import { createEffect, createMemo, createSignal, Index, Show } from "solid-js";
import * as api from "../lib/api";
import type { TaskSuggestionView } from "../lib/types";
import { t } from "../i18n";
import {
  applyTasks,
  describeError,
  refreshTaskSuggestions,
  selectedProject,
  store,
  toast,
} from "../store";

interface DraftItem {
  selected: boolean;
  text: string;
  note?: string;
}

function suggestionFor(projectId: string | null): TaskSuggestionView | null {
  if (!projectId || store.taskSuggestionsProjectId !== projectId) return null;
  return store.taskSuggestions[0] ?? null;
}

export function TaskSuggestionsPanel() {
  const project = () => selectedProject();
  const suggestion = createMemo(() => suggestionFor(project()?.id ?? null));
  const [items, setItems] = createSignal<DraftItem[]>([]);
  const [busy, setBusy] = createSignal(false);

  createEffect(() => {
    const current = suggestion();
    if (!current) {
      setItems([]);
      return;
    }
    setItems(
      current.tasks.map((task) => ({
        selected: true,
        text: task.text,
        note: task.note,
      })),
    );
  });

  function setItem(index: number, patch: Partial<DraftItem>) {
    setItems((list) => list.map((item, at) => (at === index ? { ...item, ...patch } : item)));
  }

  async function accept() {
    const current = project();
    const active = suggestion();
    if (!current || !active || busy()) return;
    const texts = items()
      .filter((item) => item.selected && item.text.trim())
      .map((item) => item.text.trim());
    if (texts.length === 0) return;
    setBusy(true);
    try {
      applyTasks(current.id, await api.acceptTaskSuggestions(current.id, active.id, texts));
      await refreshTaskSuggestions(current.id);
      toast("ok", t("tasks.suggestionsAdded"), t("tasks.suggestionsAddedBody", { count: texts.length }));
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    } finally {
      setBusy(false);
    }
  }

  async function dismiss() {
    const current = project();
    const active = suggestion();
    if (!current || !active || busy()) return;
    setBusy(true);
    try {
      await api.dismissTaskSuggestion(current.id, active.id);
      await refreshTaskSuggestions(current.id);
    } catch (error) {
      toast("error", t("tasks.actionFailed"), describeError(error));
    } finally {
      setBusy(false);
    }
  }

  const selectedCount = () => items().filter((item) => item.selected && item.text.trim()).length;
  const totalCount = () => store.taskSuggestionsProjectId === project()?.id ? store.taskSuggestions.length : 0;

  return (
    <Show when={suggestion()}>
      {(current) => (
        <div
          class="task-suggestion-popup"
          role="dialog"
          aria-label={current().title}
          data-drop-owner="task-suggestion"
        >
          <div class="task-suggestion-head">
            <div class="task-suggestion-title">
              <strong>{current().title}</strong>
              <Show when={totalCount() > 1}>
                <span class="chip chip-quiet">
                  {t("tasks.suggestionsCount", { count: totalCount() })}
                </span>
              </Show>
            </div>
            <Show when={current().purpose}>
              {(purpose) => <p class="muted small">{purpose()}</p>}
            </Show>
          </div>

          <div class="task-suggestion-list">
            {/* Index, not For: editing an item replaces its draft object, and For would
                rebuild the textarea on every keystroke and drop focus mid-typing. */}
            <Index each={items()}>
              {(item, index) => (
                <label class="task-suggestion-item">
                  <input
                    type="checkbox"
                    checked={item().selected}
                    disabled={busy()}
                    onChange={(event) => setItem(index, { selected: event.currentTarget.checked })}
                  />
                  <div class="task-suggestion-body">
                    <textarea
                      rows="2"
                      maxlength="4000"
                      value={item().text}
                      disabled={busy() || !item().selected}
                      onInput={(event) => setItem(index, { text: event.currentTarget.value })}
                    />
                    <Show when={item().note}>
                      {(note) => <span class="task-suggestion-note">{note()}</span>}
                    </Show>
                  </div>
                </label>
              )}
            </Index>
          </div>

          <div class="task-suggestion-foot">
            <button class="btn btn-ghost btn-sm" disabled={busy()} onClick={() => void dismiss()}>
              {t("tasks.suggestionsDismiss")}
            </button>
            <span class="grow" />
            <button
              class="btn btn-primary btn-sm"
              disabled={busy() || selectedCount() === 0}
              onClick={() => void accept()}
            >
              {t("tasks.suggestionsAdd", { count: selectedCount() })}
            </button>
          </div>
        </div>
      )}
    </Show>
  );
}
