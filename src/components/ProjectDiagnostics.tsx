/**
 * The two host-side diagnostics that explain a slow or constrained session:
 *
 * * how much project instruction text DeepCode carries into every model request;
 * * the container limits the project will actually get after being fitted to Docker's VM.
 *
 * The numbers come from `deepsand_core::diagnostics`; this component only formats and
 * localises them. It is deliberately separate from `ProjectView`: opening a dialog can
 * afford to read the instruction file, but the project list on every refresh cannot.
 */

import { createEffect, createSignal, on, Show } from "solid-js";
import * as api from "../lib/api";
import { formatBytes } from "../lib/format";
import type { ProjectDiagnostics as ProjectDiagnosticsPayload } from "../lib/types";
import { t } from "../i18n";
import { store } from "../store";

export function ProjectDiagnostics(props: { projectId: string }) {
  const [data, setData] = createSignal<ProjectDiagnosticsPayload | null>(null);
  const [failed, setFailed] = createSignal(false);
  const [loading, setLoading] = createSignal(true);
  // Monotonic request counter: a late answer for a previous project or an older Docker
  // resource reading must not overwrite the newer one.
  let sequence = 0;

  createEffect(
    on(
      () =>
        `${props.projectId}:${store.info?.docker?.memory_mb ?? ""}:${store.info?.docker?.cpus ?? ""}`,
      () => {
        const mine = ++sequence;
        const id = props.projectId;
        // Switching projects must not leave the previous project's instruction numbers on screen.
        if (data()?.projectId !== id) setData(null);
        setLoading(true);
        setFailed(false);
        void api
          .projectDiagnostics(id)
          .then((next) => {
            if (mine !== sequence || next.projectId !== id) return;
            setData(next);
          })
          .catch(() => {
            if (mine !== sequence) return;
            setFailed(true);
            setData(null);
          })
          .finally(() => {
            if (mine === sequence) setLoading(false);
          });
      },
    ),
  );

  return (
    <div class="stack">
      <Show when={data()}>
        {(diagnostics) => (
          <>
            <div class="field">
              <label>{t("diagnostics.instructionsTitle")}</label>
              <Show
                when={diagnostics().instructions}
                fallback={<span class="hint">{t("diagnostics.noInstructions")}</span>}
              >
                {(instruction) => (
                  <>
                    <span class="small">
                      {t("diagnostics.instructionsSummary", {
                        path: instruction().path,
                        size: formatBytes(instruction().bytes),
                        tokens: instruction().estimatedTokens,
                      })}
                    </span>
                    <Show when={instruction().overBudget}>
                      <div class="callout callout-warn">
                        {t("diagnostics.instructionsWarning", {
                          limit: formatBytes(instruction().warningThresholdBytes),
                        })}
                      </div>
                    </Show>
                  </>
                )}
              </Show>
            </div>

            <div class="field">
              <label>{t("diagnostics.limitsTitle")}</label>
              <span class="small">
                {t("diagnostics.limitsSummary", {
                  memory: diagnostics().limits.effectiveMemoryMb,
                  tmpfs: diagnostics().limits.effectiveTmpfsMb,
                  cpus: diagnostics().limits.effectiveCpus,
                  requestedMemory: diagnostics().limits.requestedMemoryMb,
                  requestedTmpfs: diagnostics().limits.requestedTmpfsMb,
                  requestedCpus: diagnostics().limits.requestedCpus,
                })}
              </span>
              <Show
                when={
                  diagnostics().limits.engineMemoryMb !== undefined ||
                  diagnostics().limits.engineCpus !== undefined
                }
                fallback={<span class="hint">{t("diagnostics.vmUnknown")}</span>}
              >
                <span class="hint">
                  {t("diagnostics.vmSummary", {
                    memory: diagnostics().limits.engineMemoryMb ?? "?",
                    cpus: diagnostics().limits.engineCpus ?? "?",
                  })}
                </span>
              </Show>
              <Show when={diagnostics().limits.reduced}>
                <div class="callout callout-warn">
                  {t("diagnostics.limitsReduced", {
                    engineMemory: diagnostics().limits.engineMemoryMb ?? "?",
                    engineCpus: diagnostics().limits.engineCpus ?? "?",
                    requestedMemory: diagnostics().limits.requestedMemoryMb,
                    memory: diagnostics().limits.effectiveMemoryMb,
                    requestedTmpfs: diagnostics().limits.requestedTmpfsMb,
                    tmpfs: diagnostics().limits.effectiveTmpfsMb,
                  })}
                </div>
              </Show>
            </div>
          </>
        )}
      </Show>
      <Show when={loading() && !data()}>
        <span class="hint">{t("common.checking")}</span>
      </Show>
      <Show when={failed()}>
        <div class="callout callout-warn">{t("diagnostics.loadFailed")}</div>
      </Show>
    </div>
  );
}
