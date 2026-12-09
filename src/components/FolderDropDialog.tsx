import { createSignal, For, onCleanup } from "solid-js";
import { Portal } from "solid-js/web";
import * as api from "../lib/api";
import type { Access } from "../lib/types";
import { describeError, refreshProjects, toast } from "../store";
import { t } from "../i18n";
import { Modal } from "./Dialogs";

/**
 * The choice a dropped folder needs.
 *
 * It is a portal above every other surface on purpose: a presentation preview or a permission
 * dialog may already be open, and the folder question must take precedence for a moment without
 * unmounting the thing underneath. Closing it returns to that surface with its values, caret
 * and scroll position untouched. Cancel means neither a grant nor a copy was made.
 */
export function FolderDropDialog(props: {
  projectId: string;
  paths: string[];
  onInsert: (paths: string[]) => void;
  onClose: () => void;
}) {
  const [busy, setBusy] = createSignal<Access | "copy" | null>(null);
  const previousFocus =
    document.activeElement instanceof HTMLElement ? document.activeElement : null;

  onCleanup(() => {
    queueMicrotask(() => {
      if (previousFocus?.isConnected) previousFocus.focus();
    });
  });

  async function grant(access: Access) {
    if (busy()) return;
    setBusy(access);
    try {
      const inserted: string[] = [];
      for (const path of props.paths) {
        const added = await api.addGrant(props.projectId, path, access);
        inserted.push(added.containerPath);
      }
      props.onInsert(inserted);
      toast("ok", t("folder.granted"), t("folder.grantedRestart"));
      void refreshProjects().catch(() => {});
      props.onClose();
    } catch (error) {
      toast("error", t("folder.grantFailed"), describeError(error));
    } finally {
      setBusy(null);
    }
  }

  async function copy() {
    if (busy()) return;
    setBusy("copy");
    try {
      const inserted: string[] = [];
      const problems: string[] = [];
      for (const path of props.paths) {
        const view = await api.copyFolder(props.projectId, path);
        inserted.push(...view.paths);
        problems.push(...view.problems);
      }
      if (inserted.length > 0) {
        props.onInsert(inserted);
        toast("ok", t("folder.copied"));
      }
      if (problems.length > 0) {
        toast("warn", t("folder.copyProblems"), problems.join("\n"));
      }
      props.onClose();
    } catch (error) {
      toast("error", t("folder.copyFailed"), describeError(error));
    } finally {
      setBusy(null);
    }
  }

  return (
    <Portal>
      <div class="folder-drop-layer">
        <Modal
          title={t("folder.title")}
          onClose={() => {
            if (!busy()) props.onClose();
          }}
          footer={
            <>
              <button
                class="btn btn-ghost"
                type="button"
                disabled={busy() !== null}
                onClick={() => props.onClose()}
              >
                {t("common.cancel")}
              </button>
              <button
                class="btn"
                type="button"
                disabled={busy() !== null}
                onClick={() => void grant("read")}
              >
                {busy() === "read" ? t("folder.granting") : t("folder.grantRead")}
              </button>
              <button
                class="btn"
                type="button"
                disabled={busy() !== null}
                onClick={() => void grant("write")}
              >
                {busy() === "write" ? t("folder.granting") : t("folder.grantWrite")}
              </button>
              <button
                class="btn btn-primary"
                type="button"
                disabled={busy() !== null}
                onClick={() => void copy()}
              >
                {busy() === "copy" ? t("folder.copying") : t("folder.copy")}
              </button>
            </>
          }
        >
          <div class="stack">
            <p>{t("folder.choose")}</p>
            <div class="field">
              <label>{t("folder.folders")}</label>
              <For each={props.paths}>
                {(path) => <div class="request-path mono">{path}</div>}
              </For>
            </div>
            <p class="hint">{t("folder.grantHint")}</p>
            <p class="hint">{t("folder.copyHint")}</p>
          </div>
        </Modal>
      </div>
    </Portal>
  );
}
