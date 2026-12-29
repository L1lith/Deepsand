/**
 * The Vaporwave sunset scene's palettes and control bounds.
 *
 * The scene is pure code (no images or external fonts), matching the reference studio's
 * live laser-horizon canvas: a deep indigo dusk, a horizontally sliced sunset sun, a
 * twinkling starfield, low-poly mountain ridges, a receding neon perspective grid, and
 * wireframe palms. The three atmosphere palettes and the BPM range (60–160, default 112)
 * come from the reference's Horizon stage controls; scanlines are its optional CRT veil.
 */

import type { VaporwavePalette, VaporwaveSettings } from "./types";

export const VAPORWAVE_DEFAULT_BPM = 112;
export const VAPORWAVE_MIN_BPM = 60;
export const VAPORWAVE_MAX_BPM = 160;

export interface VaporwavePaletteColors {
  skyTop: string;
  skyMid: string;
  skyBottom: string;
  horizonGlow: string;
  sunTop: string;
  sunMid: string;
  sunBottom: string;
  sunGlow: string;
  mountainsFar: string;
  mountainsNear: string;
  mountainRim: string;
  floorTop: string;
  floorBottom: string;
  gridPrimary: string;
  gridSecondary: string;
  star: string;
  starAlt: string;
  palm: string;
  palmAccent: string;
}

export const VAPORWAVE_PALETTE_ORDER: readonly VaporwavePalette[] = [
  "magenta-sunset",
  "miami-aqua",
  "chrome-midnight",
];

export const VAPORWAVE_PALETTES: Record<VaporwavePalette, VaporwavePaletteColors> = {
  /* Reference palette: deep dusk indigo, solar gold to tangerine to magenta sun,
     magenta/aqua lasers. */
  "magenta-sunset": {
    skyTop: "#0b0422",
    skyMid: "#180938",
    skyBottom: "#3d115f",
    horizonGlow: "#ff4fd8",
    sunTop: "#ffd166",
    sunMid: "#ff8c42",
    sunBottom: "#ff4fd8",
    sunGlow: "#ff4fd8",
    mountainsFar: "#2c1258",
    mountainsNear: "#170a38",
    mountainRim: "#ff4fd8",
    floorTop: "#2b0e52",
    floorBottom: "#080218",
    gridPrimary: "#ff4fd8",
    gridSecondary: "#00f5d4",
    star: "#f5eeff",
    starAlt: "#ffd166",
    palm: "#00f5d4",
    palmAccent: "#ff4fd8",
  },
  /* The reference's Miami Aqua atmosphere: teal dusk, aqua laser horizon and a
     gold-to-aqua-to-magenta sun with magenta accents. */
  "miami-aqua": {
    skyTop: "#03131b",
    skyMid: "#082d3d",
    skyBottom: "#0e525f",
    horizonGlow: "#00f5d4",
    sunTop: "#ffd166",
    sunMid: "#00f5d4",
    sunBottom: "#ff4fd8",
    sunGlow: "#00f5d4",
    mountainsFar: "#123b4b",
    mountainsNear: "#081f2c",
    mountainRim: "#00f5d4",
    floorTop: "#0d3440",
    floorBottom: "#031017",
    gridPrimary: "#00f5d4",
    gridSecondary: "#ff4fd8",
    star: "#f5eeff",
    starAlt: "#7df9ff",
    palm: "#00f5d4",
    palmAccent: "#ff4fd8",
  },
  /* The reference's Chrome Midnight atmosphere: black-navy twilight, a silver
     chrome sun and cool white grid with an aqua accent. */
  "chrome-midnight": {
    skyTop: "#04050d",
    skyMid: "#0b1029",
    skyBottom: "#1b2452",
    horizonGlow: "#c4b5fd",
    sunTop: "#f5eeff",
    sunMid: "#c4b5fd",
    sunBottom: "#6b7cff",
    sunGlow: "#c4b5fd",
    mountainsFar: "#1b254c",
    mountainsNear: "#0b1028",
    mountainRim: "#dce8ff",
    floorTop: "#121a3c",
    floorBottom: "#04050e",
    gridPrimary: "#dce8ff",
    gridSecondary: "#00f5d4",
    star: "#f5eeff",
    starAlt: "#9fe8ff",
    palm: "#dce8ff",
    palmAccent: "#00f5d4",
  },
};

export function isVaporwavePalette(value: unknown): value is VaporwavePalette {
  return (
    typeof value === "string" &&
    (VAPORWAVE_PALETTE_ORDER as readonly string[]).includes(value)
  );
}

export function clampVaporwaveBpm(value: unknown): number {
  const number = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(number)) return VAPORWAVE_DEFAULT_BPM;
  return Math.round(
    Math.min(VAPORWAVE_MAX_BPM, Math.max(VAPORWAVE_MIN_BPM, number)),
  );
}

/** Fill in defaults for a missing or partial payload from an older save. */
export function normalizeVaporwaveSettings(
  value?: Partial<VaporwaveSettings> | null,
): VaporwaveSettings {
  return {
    palette: isVaporwavePalette(value?.palette) ? value.palette : "magenta-sunset",
    bpm: clampVaporwaveBpm(value?.bpm ?? VAPORWAVE_DEFAULT_BPM),
    scanlines: Boolean(value?.scanlines),
  };
}

/** CSS custom properties for the small palette preview in the Theme settings. */
export function vaporwavePreviewStyle(palette: VaporwavePalette): Record<string, string> {
  const colors = VAPORWAVE_PALETTES[palette] ?? VAPORWAVE_PALETTES["magenta-sunset"];
  return {
    "--vp-sky-top": colors.skyTop,
    "--vp-sky-bottom": colors.skyBottom,
    "--vp-sun-top": colors.sunTop,
    "--vp-sun-mid": colors.sunMid,
    "--vp-sun-bottom": colors.sunBottom,
    "--vp-floor-top": colors.floorTop,
    "--vp-floor-bottom": colors.floorBottom,
    "--vp-grid-primary": colors.gridPrimary,
    "--vp-grid-secondary": colors.gridSecondary,
    "--vp-palm": colors.palm,
  };
}
