/**
 * Header badge showing whether the selected project is being billed at DeepSeek's peak
 * ("surge") API rate right now.
 *
 * Rendered only when the project's resolved model API is DeepSeek's own host. Hovering opens
 * the local-time, day-by-day hours chart while the pointer remains over the badge or chart;
 * clicking pins it open until the badge is clicked again, the pointer clicks elsewhere, or
 * Escape is pressed. A bright marker on today's row shows the current local time.
 */

import {
  For,
  Show,
  createEffect,
  createMemo,
  createSignal,
  onCleanup,
  onMount,
} from "solid-js";
import * as api from "../lib/api";
import { buildDeepSeekWeeklySchedule, deepseekSurgeNow } from "../lib/deepseekPricing";
import type { DeepSeekPricingView } from "../lib/types";
import { selectedProject, store } from "../store";
import { t } from "../i18n";

/** How often the status and the current-time marker check the clock. */
const TICK_MS = 15_000;

export function DeepSeekPricingBadge() {
  const [view, setView] = createSignal<DeepSeekPricingView | null>(null);
  const [nowMs, setNowMs] = createSignal(Date.now());
  const [hovered, setHovered] = createSignal(false);
  const [pinned, setPinned] = createSignal(false);
  // Set when a click un-pins the chart while the pointer is still on the badge, so the
  // toggle can actually close it; the next pointer entry re-enables hover.
  const [hoverSuppressed, setHoverSuppressed] = createSignal(false);
  let sequence = 0;
  let lastKey: string | null = null;
  let lastProjectId: string | null = null;
  let wrap: HTMLDivElement | undefined;

  const project = () => selectedProject();
  const chartOpen = createMemo(() => pinned() || (hovered() && !hoverSuppressed()));

  const closeChart = () => {
    setPinned(false);
    setHovered(false);
    setHoverSuppressed(false);
  };

  const togglePinned = () => {
    if (pinned()) {
      setPinned(false);
      if (hovered()) setHoverSuppressed(true);
    } else {
      setPinned(true);
      setHoverSuppressed(false);
    }
  };

  // What the backend's answer depends on: the project, its credential source/override, the
  // app-wide default base URL, and the host settings file revision.
  const requestKey = () =>
    [
      project()?.id ?? "",
      project()?.credentials?.source ?? "",
      project()?.credentials?.base_url ?? "",
      store.settings?.default_base_url ?? "",
      store.configRevision,
    ].join("\u001e");

  createEffect(() => {
    const key = requestKey();
    if (key === lastKey) return;
    lastKey = key;
    const id = project()?.id;
    if (!id) {
      sequence += 1;
      lastProjectId = null;
      setView(null);
      closeChart();
      return;
    }
    // A settings/config refresh while the chart is open must not close it or remove the
    // badge for a moment. Only a different project starts over.
    if (id !== lastProjectId) {
      lastProjectId = id;
      setView(null);
      closeChart();
    }
    const mine = ++sequence;
    void api
      .getDeepSeekPricing(id)
      .then((answer) => {
        if (mine === sequence && project()?.id === id) setView(answer);
      })
      .catch(() => {
        // The badge is an enhancement; a failed lookup must not disturb the header.
        if (mine === sequence && project()?.id === id) {
          setView(null);
          closeChart();
        }
      });
  });

  // Close a pinned chart on an outside click or Escape, the same way the sidebar menus do.
  // While it is open from hover only, leaving the wrapper closes it.
  createEffect(() => {
    if (!chartOpen()) return;
    const close = (event: PointerEvent) => {
      if (wrap && !wrap.contains(event.target as Node)) closeChart();
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") closeChart();
    };
    document.addEventListener("pointerdown", close);
    document.addEventListener("keydown", onKey);
    onCleanup(() => {
      document.removeEventListener("pointerdown", close);
      document.removeEventListener("keydown", onKey);
    });
  });

  onMount(() => {
    const timer = window.setInterval(() => setNowMs(Date.now()), TICK_MS);
    onCleanup(() => window.clearInterval(timer));
  });

  const active = createMemo(() => {
    const current = view();
    if (!current?.isDeepSeek) return null;
    const now = nowMs();
    return {
      surge: deepseekSurgeNow(now, current.peakWindowsUtc),
      schedule: buildDeepSeekWeeklySchedule(now, current.peakWindowsUtc),
    };
  });

  createEffect(() => {
    if (!active()) closeChart();
  });

  return (
    <Show when={active()}>
      {(current) => (
        <div
          class="pricing-badge-wrap"
          ref={(node) => {
            wrap = node;
          }}
          onPointerEnter={() => {
            setHovered(true);
            setHoverSuppressed(false);
          }}
          onPointerLeave={() => {
            setHovered(false);
            setHoverSuppressed(false);
          }}
        >
          <button
            type="button"
            class="badge pricing-badge"
            classList={{ "badge-warn": current().surge, "badge-ok": !current().surge }}
            aria-label={current().surge ? t("app.deepseekSurge") : t("app.deepseekOffPeak")}
            aria-haspopup="dialog"
            aria-expanded={chartOpen()}
            onClick={togglePinned}
          >
            {current().surge ? t("app.deepseekSurge") : t("app.deepseekOffPeak")}
          </button>
          <Show when={chartOpen()}>
            <div
              class="pricing-popover"
              role="dialog"
              aria-label={t("app.deepseekPricingChartTitle")}
            >
              <div class="pricing-popover-head">
                <strong>{t("app.deepseekPricingChartTitle")}</strong>
                <span>{t("app.deepseekPricingChartZone", { zone: current().schedule.zone })}</span>
              </div>
              <div class="pricing-week">
                <For each={current().schedule.days}>
                  {(day) => (
                    <div class="pricing-day" classList={{ "pricing-day-today": day.isToday }}>
                      <span class="pricing-day-name" title={day.label}>
                        {day.label}
                      </span>
                      <div class="pricing-day-track" aria-hidden="true">
                        <For each={day.segments}>
                          {(segment) => (
                            <span
                              class="pricing-day-segment"
                              style={{
                                left: `${segment.leftPct}%`,
                                width: `${segment.widthPct}%`,
                              }}
                            />
                          )}
                        </For>
                        <Show when={day.isToday}>
                          <span
                            class="pricing-now-marker"
                            style={{ left: `${current().schedule.nowPct}%` }}
                          />
                        </Show>
                      </div>
                      <span
                        class="pricing-day-hours"
                        classList={{ "pricing-day-off": day.segments.length === 0 }}
                      >
                        {day.segments.length === 0
                          ? t("app.deepseekOffPeakDay")
                          : day.segments.map((segment) => segment.label).join(", ")}
                      </span>
                    </div>
                  )}
                </For>
              </div>
              <p class="pricing-popover-note">{t("app.deepseekPricingChartNote")}</p>
            </div>
          </Show>
        </div>
      )}
    </Show>
  );
}
