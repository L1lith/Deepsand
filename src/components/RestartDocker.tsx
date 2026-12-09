/**
 * One-click recovery for a wedged Docker runtime.
 *
 * One implementation for the two places that show the same failure — the project pane's
 * callout and the sidebar's status strip. Restarting ends every container on the machine, so
 * the non-compact form shows that sentence beside the button; the compact status strip keeps it
 * in the button's title. There is deliberately no second "are you sure" click: the operator
 * asking for the restart is the decision, and the warning is information, not a gate.
 *
 * Nothing here restarts Docker on its own. `busy` is the caller's, so a surface that already
 * has in-flight state (the project pane's Run button) does not grow a second signal that can
 * disagree with it.
 */

import { Show } from "solid-js";
import { t } from "../i18n";

export function RestartDockerControl(props: {
  /** Runs when the operator clicks the restart button. */
  onConfirm: () => void;
  /** While true, the control says a restart is running and refuses another. */
  busy: boolean;
  /** The project pane retries the launch, so its button says so. */
  confirmLabel?: string;
  /** Shorter copy, for the narrow sidebar. */
  compact?: boolean;
}) {
  return (
    <>
      <Show when={!props.compact}>
        <p class="faint">{t("docker.restartDetail")}</p>
      </Show>
      <button
        class="btn btn-sm btn-danger"
        disabled={props.busy}
        title={t("docker.restartTitle")}
        onClick={() => props.onConfirm()}
      >
        {props.busy ? t("docker.restarting") : (props.confirmLabel ?? t("docker.restartConfirm"))}
      </button>
    </>
  );
}
