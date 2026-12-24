/**
 * DeepSeek's peak ("surge") pricing schedule, evaluated in the operator's local time zone.
 *
 * DeepSeek publishes the windows in UTC: Monday–Friday, 01:00–04:00 and 06:00–10:00 UTC.
 * The backend sends those windows; this module decides whether the current instant is inside
 * one and turns the recurring UTC weekdays into a local-time, day-by-day chart in 12-hour
 * (AM/PM) time. Weekends and Chinese public holidays are off-peak; the holiday calendar is not
 * tracked.
 */

import { dateLocale } from "../i18n";
import type { DeepSeekPeakWindow } from "./types";

const MINUTE_MS = 60_000;
const DAY_MS = 86_400_000;
/** Sunday is 0 in `Date#getDay`; this is the order the chart shows days in. */
const WEEKDAY_ORDER = [1, 2, 3, 4, 5, 6, 0];

/** Whether DeepSeek's peak rate applies at this instant (UTC weekday + UTC window). */
export function deepseekSurgeNow(nowMs: number, windows: DeepSeekPeakWindow[]): boolean {
  const now = new Date(nowMs);
  const utcDay = now.getUTCDay();
  if (utcDay === 0 || utcDay === 6) return false;
  const minute = now.getUTCHours() * 60 + now.getUTCMinutes();
  return windows.some(
    (window) => minute >= window.startMinuteUtc && minute < window.endMinuteUtc,
  );
}

/** One peak segment placed on a local day's 24-hour track. */
export interface DeepSeekDaySegment {
  /** Position along the local day, as a percentage. */
  leftPct: number;
  /** Portion of the local day covered, as a percentage. */
  widthPct: number;
  /** The segment in the operator's 12-hour local time, e.g. "6:00 PM–9:00 PM". */
  label: string;
}

/** One row of the weekly hours chart. */
export interface DeepSeekDaySchedule {
  /** Local weekday, `Date#getDay()` (Sunday is 0). */
  day: number;
  label: string;
  isToday: boolean;
  segments: DeepSeekDaySegment[];
}

export interface DeepSeekWeeklySchedule {
  zone: string;
  /** Position of the current time along today's local day, as a percentage. */
  nowPct: number;
  days: DeepSeekDaySchedule[];
}

/** Human-readable local zone, e.g. "Asia/Shanghai (GMT+8)". */
export function localTimeZoneLabel(nowMs: number): string {
  let zone = "UTC";
  try {
    zone = Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";
  } catch {
    // The fallback above is still an honest answer.
  }
  const locale = dateLocale();
  const date = new Date(nowMs);
  const offsetFor = (style: "shortOffset" | "short"): string => {
    try {
      const parts = new Intl.DateTimeFormat(locale, { timeZoneName: style }).formatToParts(date);
      return parts.find((part) => part.type === "timeZoneName")?.value ?? "";
    } catch {
      return "";
    }
  };
  const offset = offsetFor("shortOffset") || offsetFor("short");
  return offset ? `${zone} (${offset})` : zone;
}

/**
 * The recurring peak windows as a local-time weekly chart.
 *
 * Each UTC Monday–Friday window is converted to the local time zone and split at local
 * midnight, so a window such as 11:00 PM–3:00 AM lands as 11:00 PM–12:00 AM on one day and
 * 12:00 AM–3:00 AM on the next. That keeps every day row a complete picture of the hours that
 * day is billed at the peak rate. A week near `nowMs` is used so the chart reflects the
 * current daylight-saving offset.
 */
export function buildDeepSeekWeeklySchedule(
  nowMs: number,
  windows: DeepSeekPeakWindow[],
): DeepSeekWeeklySchedule {
  const locale = dateLocale();
  const timeWithMinutes = new Intl.DateTimeFormat(locale, {
    hour: "numeric",
    minute: "2-digit",
    hour12: true,
  });
  const timeHourOnly = new Intl.DateTimeFormat(locale, {
    hour: "numeric",
    hour12: true,
  });
  const weekdayFormat = new Intl.DateTimeFormat(locale, { weekday: "short" });
  const formatClock = (instant: Date): string => {
    const text = (instant.getMinutes() === 0 ? timeHourOnly : timeWithMinutes).format(instant);
    // Intl separates a Latin day period from the digits ("11 PM"); the operator asked for
    // "11PM" (and "11:30PM" only when the minutes matter), so drop that separator.
    return text.replace(/\s+(?=(?:AM|PM)\b)/i, "");
  };

  const now = new Date(nowMs);
  const daysSinceMonday = (now.getUTCDay() + 6) % 7;
  // On Saturday/Sunday use the coming UTC week so the chart reflects the offset in force now
  // rather than one from before a weekend clock change.
  const mondayUtc =
    Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate()) -
    daysSinceMonday * DAY_MS +
    (daysSinceMonday >= 5 ? 7 * DAY_MS : 0);

  const segmentsByDay = new Map<number, DeepSeekDaySegment[]>();
  for (let dayOffset = 0; dayOffset < 5; dayOffset += 1) {
    const dayUtc = mondayUtc + dayOffset * DAY_MS;
    for (const window of windows) {
      let cursor = dayUtc + window.startMinuteUtc * MINUTE_MS;
      const windowEnd = dayUtc + window.endMinuteUtc * MINUTE_MS;
      while (cursor < windowEnd) {
        const localStart = new Date(cursor);
        const localDayStart = new Date(
          localStart.getFullYear(),
          localStart.getMonth(),
          localStart.getDate(),
        ).getTime();
        const nextLocalMidnight = new Date(
          localStart.getFullYear(),
          localStart.getMonth(),
          localStart.getDate() + 1,
        ).getTime();
        const pieceEnd = Math.min(windowEnd, nextLocalMidnight);
        const dayLength = Math.max(1, nextLocalMidnight - localDayStart);
        const day = localStart.getDay();
        const segment: DeepSeekDaySegment = {
          leftPct: Math.max(0, Math.min(100, ((cursor - localDayStart) / dayLength) * 100)),
          widthPct: Math.max(0.3, Math.min(100, ((pieceEnd - cursor) / dayLength) * 100)),
          label: `${formatClock(new Date(cursor))}–${formatClock(new Date(pieceEnd))}`,
        };
        const existing = segmentsByDay.get(day);
        if (existing) existing.push(segment);
        else segmentsByDay.set(day, [segment]);
        cursor = pieceEnd;
      }
    }
  }

  const days = WEEKDAY_ORDER.map((day) => {
    const sample = new Date(
      now.getFullYear(),
      now.getMonth(),
      now.getDate() + ((day - now.getDay() + 7) % 7),
    );
    const segments = [...(segmentsByDay.get(day) ?? [])].sort(
      (left, right) => left.leftPct - right.leftPct,
    );
    return {
      day,
      label: weekdayFormat.format(sample),
      isToday: day === now.getDay(),
      segments,
    };
  });

  const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const tomorrowStart = new Date(
    now.getFullYear(),
    now.getMonth(),
    now.getDate() + 1,
  ).getTime();
  const todayLength = Math.max(1, tomorrowStart - todayStart);
  const nowPct = Math.max(0, Math.min(100, ((nowMs - todayStart) / todayLength) * 100));

  return { zone: localTimeZoneLabel(nowMs), nowPct, days };
}
