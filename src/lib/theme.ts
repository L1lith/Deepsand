/**
 * Application themes.
 *
 * A theme is a value on `<html data-theme="…">`; the stylesheet owns every colour and
 * gradient. The terminal cannot read CSS variables, so its xterm palette lives here and is
 * updated by a reactive signal whenever the theme changes.
 */

import { createSignal } from "solid-js";
import type { ITheme } from "@xterm/xterm";
import type { AppTheme, VaporwaveSettings } from "./types";
import { normalizeVaporwaveSettings } from "./vaporwave";

export const THEMES: readonly AppTheme[] = [
  "midnight",
  "candy",
  "daylight",
  "aero",
  "ember",
  "dino",
  "vaporwave",
];

const LIGHT_THEMES: ReadonlySet<AppTheme> = new Set(["daylight", "dino"]);

export function isAppTheme(value: unknown): value is AppTheme {
  return typeof value === "string" && (THEMES as readonly string[]).includes(value);
}

const [activeTheme, setActiveTheme] = createSignal<AppTheme>("midnight");

/** The theme currently applied to the window; TerminalPane watches this to recolour xterm. */
export { activeTheme };

export const DEFAULT_THEME_ANIMATION_SPEED = 100;
export const MIN_THEME_ANIMATION_SPEED = 25;
export const MAX_THEME_ANIMATION_SPEED = 200;

export interface ThemeMotion {
  enabled: boolean;
  /** Speed multiplier: 0.25–2.0, where 1 is the normal speed. */
  speed: number;
}

export function clampThemeAnimationSpeed(value: unknown): number {
  const number = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(number)) return DEFAULT_THEME_ANIMATION_SPEED;
  return Math.round(
    Math.min(MAX_THEME_ANIMATION_SPEED, Math.max(MIN_THEME_ANIMATION_SPEED, number)),
  );
}

export interface ThemeSpeedSettings {
  theme?: AppTheme;
  theme_animation_speed?: number;
  theme_animation_speeds?: Partial<Record<AppTheme, number>>;
}

/**
 * Resolve the animation speed for one theme. A per-theme entry wins; otherwise the
 * legacy app-wide speed is used so state files from before per-theme speeds keep working.
 */
export function resolveThemeAnimationSpeed(
  settings: ThemeSpeedSettings | null | undefined,
  theme?: AppTheme,
): number {
  const selected = theme ?? settings?.theme ?? "midnight";
  const perTheme = settings?.theme_animation_speeds?.[selected];
  return clampThemeAnimationSpeed(
    perTheme ?? settings?.theme_animation_speed ?? DEFAULT_THEME_ANIMATION_SPEED,
  );
}

const [themeMotion, setThemeMotion] = createSignal<ThemeMotion>({ enabled: true, speed: 1 });

/** The current decorative-animation state; App watches this to render/hide bubbles. */
export { themeMotion };

/** Apply the theme-animation switch and speed to the document. */
export function applyThemeMotion(enabled: boolean, speedPercent: number) {
  const speed = clampThemeAnimationSpeed(speedPercent) / 100;
  const on = Boolean(enabled);
  if (typeof document !== "undefined") {
    document.documentElement.dataset.themeAnimations = on ? "on" : "off";
    document.documentElement.style.setProperty("--theme-motion-speed", String(speed));
  }
  setThemeMotion({ enabled: on, speed });
}

const [vaporwaveScene, setVaporwaveScene] = createSignal<VaporwaveSettings>(
  normalizeVaporwaveSettings(),
);

/** The Vaporwave scene controls currently in effect; Settings previews changes here. */
export { vaporwaveScene };

/** Apply the Vaporwave scene controls, filling in defaults for a partial payload. */
export function applyVaporwaveScene(settings?: Partial<VaporwaveSettings> | null) {
  setVaporwaveScene(normalizeVaporwaveSettings(settings));
}

/** Apply a theme to the document and remember it for the terminal palette. */
export function applyTheme(theme: AppTheme | string | null | undefined) {
  const resolved = isAppTheme(theme) ? theme : "midnight";
  if (typeof document === "undefined") {
    setActiveTheme(resolved);
    return;
  }
  document.documentElement.dataset.theme = resolved;
  document.documentElement.style.colorScheme = LIGHT_THEMES.has(resolved) ? "light" : "dark";
  setActiveTheme(resolved);
}

const TERMINAL_THEMES: Record<AppTheme, ITheme> = {
  midnight: {
    background: "#0a0c11",
    foreground: "#dfe3ee",
    cursor: "#4d6bfe",
    selectionBackground: "#2f365080",
    black: "#1b1f2a",
    red: "#ff6b6b",
    green: "#3ddc97",
    yellow: "#ffc857",
    blue: "#4d6bfe",
    magenta: "#c792ea",
    cyan: "#5ad4e6",
    white: "#e6e9f2",
  },
  candy: {
    background: "#140d21",
    foreground: "#f3e7ff",
    cursor: "#ff7bd5",
    selectionBackground: "#6f4b9e80",
    black: "#22142f",
    red: "#ff85a2",
    green: "#7df0c4",
    yellow: "#ffd98a",
    blue: "#b07cff",
    magenta: "#ff7bd5",
    cyan: "#7de8ff",
    white: "#f6edff",
  },
  daylight: {
    background: "#eef2f7",
    foreground: "#1c2433",
    cursor: "#2f66e0",
    selectionBackground: "#2f66e033",
    black: "#1c2433",
    red: "#c93434",
    green: "#128a5d",
    yellow: "#9a6400",
    blue: "#2f66e0",
    magenta: "#8b3fc4",
    cyan: "#0e7490",
    white: "#64748b",
  },
  aero: {
    background: "rgba(0, 0, 0, 0)",
    foreground: "#ffffff",
    cursor: "#58e0c2",
    selectionBackground: "#58e0c277",
    black: "#052a38",
    red: "#ff9a9a",
    green: "#7dffa8",
    yellow: "#ffe57a",
    blue: "#8fd4ff",
    magenta: "#a8f2ff",
    cyan: "#6ff0d4",
    white: "#ffffff",
  },
  ember: {
    background: "#140b0f",
    foreground: "#fff1e8",
    cursor: "#ff8a4c",
    selectionBackground: "#7a475266",
    black: "#2a151a",
    red: "#ff6f7d",
    green: "#8fe3a1",
    yellow: "#ffd166",
    blue: "#ff9d6c",
    magenta: "#ff8fb8",
    cyan: "#ffc09c",
    white: "#fff1e8",
  },
  dino: {
    background: "rgba(0, 0, 0, 0)",
    foreground: "#23211d",
    cursor: "#3f7450",
    selectionBackground: "#3f745044",
    black: "#2e2b26",
    red: "#a53c34",
    green: "#2f7a4f",
    yellow: "#8a5a12",
    blue: "#2c5a75",
    magenta: "#6b4a75",
    cyan: "#2f6b62",
    white: "#5d584f",
  },
  vaporwave: {
    background: "rgba(0, 0, 0, 0)",
    foreground: "#f5eeff",
    cursor: "#00f5d4",
    selectionBackground: "#ff4fd866",
    black: "#14082b",
    red: "#ff6b8a",
    green: "#7dffb2",
    yellow: "#ffd166",
    blue: "#7c9cff",
    magenta: "#ff4fd8",
    cyan: "#00f5d4",
    white: "#f5eeff",
  },
};

export function terminalTheme(theme: AppTheme): ITheme {
  return { ...(TERMINAL_THEMES[theme] ?? TERMINAL_THEMES.midnight) };
}
