/**
 * Sound effects for events worth noticing while looking elsewhere.
 *
 * Built-in sounds are synthesised with the Web Audio API, so there is no audio asset to
 * bundle or download. Uploaded sounds are decoded from the audio bytes Deepsand copied into
 * its own data directory, and every event has its own chosen sound and gain.
 *
 * The master switch is off by default; the two optional conditions (away from the keyboard,
 * window not focused) narrow when a sound may play. When both conditions are on, both must
 * hold. Browsers only let a webview start audio after a user gesture, so the audio context is
 * created and resumed on the first pointer or key event.
 */

import * as api from "./api";
import type {
  CustomSound,
  EventSoundSettings,
  SoundEffectsSettings,
} from "./types";

export type SoundEvent = "request" | "presentation" | "build" | "session";

export type BuiltinSoundId =
  | "request"
  | "presentation"
  | "success"
  | "failure"
  | "ping"
  | "alert"
  | "chirp"
  | "pulse";

export const BUILTIN_SOUNDS: readonly BuiltinSoundId[] = [
  "request",
  "presentation",
  "success",
  "failure",
  "ping",
  "alert",
  "chirp",
  "pulse",
];

/** The sound each event falls back to when no explicit choice or uploaded sound is set. */
export const DEFAULT_EVENT_SOUND: Record<SoundEvent, BuiltinSoundId> = {
  request: "request",
  presentation: "presentation",
  build: "success",
  session: "failure",
};

export const DEFAULT_EVENT_VOLUME = 100;
/** The slider stops at 100; the manual field can boost quiet audio up to this percentage. */
export const MAX_SOUND_VOLUME = 1000;

export const DEFAULT_EVENT_SOUNDS: Record<SoundEvent, EventSoundSettings> = {
  request: { sound: DEFAULT_EVENT_SOUND.request, volume: DEFAULT_EVENT_VOLUME },
  presentation: { sound: DEFAULT_EVENT_SOUND.presentation, volume: DEFAULT_EVENT_VOLUME },
  build: { sound: DEFAULT_EVENT_SOUND.build, volume: DEFAULT_EVENT_VOLUME },
  session: { sound: DEFAULT_EVENT_SOUND.session, volume: DEFAULT_EVENT_VOLUME },
};

export const DEFAULT_SOUND_EFFECTS: SoundEffectsSettings = {
  enabled: false,
  only_when_afk: false,
  only_when_unfocused: false,
  afk_seconds: 60,
  on_request: true,
  on_presentation: true,
  on_build: true,
  on_session_exit: true,
  request: { ...DEFAULT_EVENT_SOUNDS.request },
  presentation: { ...DEFAULT_EVENT_SOUNDS.presentation },
  build: { ...DEFAULT_EVENT_SOUNDS.build },
  session: { ...DEFAULT_EVENT_SOUNDS.session },
  custom_sounds: [],
};

export function isBuiltinSound(value: string): value is BuiltinSoundId {
  return (BUILTIN_SOUNDS as readonly string[]).includes(value);
}

/** Clamp a volume percentage to the supported range; malformed values fall back to 100. */
export function clampSoundVolume(value: unknown): number {
  const number = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(number)) return DEFAULT_EVENT_VOLUME;
  const clamped = Math.min(MAX_SOUND_VOLUME, Math.max(0, number));
  return Math.round(clamped * 10) / 10;
}

function normalizeEvent(
  raw: Partial<EventSoundSettings> | null | undefined,
  event: SoundEvent,
): EventSoundSettings {
  const fallback = DEFAULT_EVENT_SOUNDS[event];
  const sound =
    typeof raw?.sound === "string" && raw.sound.trim() ? raw.sound.trim() : fallback.sound;
  return { sound, volume: clampSoundVolume(raw?.volume ?? fallback.volume) };
}

/** Fill any missing field from the defaults, so a partial payload cannot disable an event flag. */
export function soundSettingsOrDefault(
  settings: Partial<SoundEffectsSettings> | null | undefined,
): SoundEffectsSettings {
  const source = settings ?? {};
  return {
    ...DEFAULT_SOUND_EFFECTS,
    ...source,
    request: normalizeEvent(source.request, "request"),
    presentation: normalizeEvent(source.presentation, "presentation"),
    build: normalizeEvent(source.build, "build"),
    session: normalizeEvent(source.session, "session"),
    custom_sounds: Array.isArray(source.custom_sounds)
      ? source.custom_sounds.filter(
          (entry): entry is CustomSound =>
            Boolean(
              entry &&
                typeof entry.id === "string" &&
                entry.id &&
                typeof entry.name === "string" &&
                typeof entry.file === "string" &&
                entry.file,
            ),
        )
      : [],
  };
}

/**
 * The sound id the event will actually play: the stored choice when it still exists, or the
 * event's built-in default when a removed upload or an unknown preset was stored.
 */
export function effectiveEventSoundId(
  settings: SoundEffectsSettings,
  event: SoundEvent,
): string {
  const chosen = settings[event].sound;
  if (isBuiltinSound(chosen)) return chosen;
  if (settings.custom_sounds.some((entry) => entry.id === chosen)) return chosen;
  return DEFAULT_EVENT_SOUND[event];
}

interface Note {
  frequency: number;
  at: number;
  duration: number;
  gain?: number;
}

/**
 * Eight short, distinguishable motifs. Different shapes rather than one beep, so the operator
 * can tell one event from another without reading the screen.
 */
const PRESETS: Record<BuiltinSoundId, Note[]> = {
  request: [
    { frequency: 587.33, at: 0, duration: 0.16 },
    { frequency: 783.99, at: 0.17, duration: 0.24 },
  ],
  presentation: [
    { frequency: 659.25, at: 0, duration: 0.18 },
    { frequency: 880, at: 0.14, duration: 0.26 },
  ],
  success: [
    { frequency: 523.25, at: 0, duration: 0.12 },
    { frequency: 659.25, at: 0.11, duration: 0.12 },
    { frequency: 783.99, at: 0.22, duration: 0.26 },
  ],
  failure: [
    { frequency: 392, at: 0, duration: 0.18 },
    { frequency: 293.66, at: 0.19, duration: 0.34 },
  ],
  ping: [{ frequency: 880, at: 0, duration: 0.28, gain: 0.1 }],
  alert: [
    { frequency: 698.46, at: 0, duration: 0.11, gain: 0.13 },
    { frequency: 698.46, at: 0.16, duration: 0.13, gain: 0.13 },
  ],
  chirp: [
    { frequency: 880, at: 0, duration: 0.08 },
    { frequency: 1108.73, at: 0.09, duration: 0.08 },
    { frequency: 1318.51, at: 0.18, duration: 0.12 },
  ],
  pulse: [
    { frequency: 329.63, at: 0, duration: 0.22, gain: 0.11 },
    { frequency: 440, at: 0.28, duration: 0.3, gain: 0.11 },
  ],
};

const ACTIVITY_EVENTS = [
  "pointerdown",
  "pointermove",
  "keydown",
  "wheel",
  "touchstart",
  "focus",
] as const;

/** Events that are a real gesture, and may therefore unlock audio playback. */
const PRIME_EVENTS = new Set(["pointerdown", "keydown", "touchstart", "focus"]);

let lastActivityAt = Date.now();
let activityInstalled = false;
let audio: AudioContext | null = null;
const buffers = new Map<string, AudioBuffer>();
const pendingBuffers = new Map<string, Promise<AudioBuffer | null>>();

function audioContext(): AudioContext | null {
  if (typeof window === "undefined") return null;
  if (audio) return audio;
  const Ctor =
    window.AudioContext ??
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctor) return null;
  try {
    audio = new Ctor();
  } catch {
    audio = null;
  }
  return audio;
}

function primeAudio() {
  const ctx = audioContext();
  if (ctx && ctx.state === "suspended") {
    void ctx.resume().catch(() => undefined);
  }
}

function noteActivity(event?: Event) {
  lastActivityAt = Date.now();
  if (!event || PRIME_EVENTS.has(event.type)) primeAudio();
}

/** Begin watching for operator activity. Idempotent; call on app start. */
export function installSoundActivity() {
  if (activityInstalled || typeof window === "undefined") return;
  activityInstalled = true;
  const target: EventTarget = window;
  for (const event of ACTIVITY_EVENTS) {
    target.addEventListener(event, noteActivity, { passive: true, capture: true });
  }
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) noteActivity();
  });
}

/** Whether the Deepsand window currently holds focus. */
export function isWindowFocused(): boolean {
  if (typeof document === "undefined") return true;
  return document.hasFocus();
}

/** Whether the operator has been inactive in Deepsand for at least `afkSeconds`. */
export function isAfk(afkSeconds: number): boolean {
  const seconds = Number.isFinite(afkSeconds) ? Math.max(1, Math.round(afkSeconds)) : 60;
  return Date.now() - lastActivityAt >= seconds * 1000;
}

function schedulePreset(ctx: AudioContext, preset: BuiltinSoundId, volume: number) {
  const gainScale = clampSoundVolume(volume) / 100;
  if (gainScale <= 0) return;
  const start = ctx.currentTime + 0.02;
  for (const note of PRESETS[preset]) {
    const noteStart = start + note.at;
    const noteEnd = noteStart + note.duration;
    const peak = (note.gain ?? 0.12) * gainScale;

    const oscillator = ctx.createOscillator();
    const gain = ctx.createGain();
    oscillator.type = "triangle";
    oscillator.frequency.setValueAtTime(note.frequency, noteStart);

    // A short fade in and exponential decay avoids the click a hard gate produces.
    gain.gain.setValueAtTime(0.0001, noteStart);
    gain.gain.exponentialRampToValueAtTime(Math.max(0.0002, peak), noteStart + 0.014);
    gain.gain.exponentialRampToValueAtTime(0.0001, noteEnd);

    oscillator.connect(gain);
    gain.connect(ctx.destination);
    oscillator.start(noteStart);
    oscillator.stop(noteEnd + 0.03);
  }
}

async function resumeContext(ctx: AudioContext): Promise<boolean> {
  const initial: AudioContextState = ctx.state;
  if (initial === "running") return true;
  if (initial !== "suspended") return false;
  const asked = Date.now();
  try {
    await ctx.resume();
    // A resume that only settles much later is stale; playing then would surprise the operator.
    const current: AudioContextState = ctx.state;
    return current === "running" && Date.now() - asked < 1500;
  } catch {
    return false;
  }
}

function withRunningContext(play: (ctx: AudioContext) => void): boolean {
  installSoundActivity();
  const ctx = audioContext();
  if (!ctx) return false;
  if (ctx.state === "running") {
    play(ctx);
    return true;
  }
  if (ctx.state === "suspended") {
    const asked = Date.now();
    void ctx
      .resume()
      .then(() => {
        if (ctx.state === "running" && Date.now() - asked < 1500) play(ctx);
      })
      .catch(() => undefined);
    return true;
  }
  return false;
}

function decodeBase64Bytes(encoded: string): Uint8Array {
  const binary = atob(encoded);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  return bytes;
}

async function loadCustomBuffer(
  ctx: AudioContext,
  custom: CustomSound,
): Promise<AudioBuffer | null> {
  const cached = buffers.get(custom.id);
  if (cached) return cached;
  const inFlight = pendingBuffers.get(custom.id);
  if (inFlight) return inFlight;
  const request = (async () => {
    try {
      const audio = await api.readCustomSound(custom.file);
      const bytes = decodeBase64Bytes(audio.data);
      const buffer = await ctx.decodeAudioData(bytes.buffer as ArrayBuffer);
      buffers.set(custom.id, buffer);
      return buffer;
    } catch {
      return null;
    } finally {
      pendingBuffers.delete(custom.id);
    }
  })();
  pendingBuffers.set(custom.id, request);
  return request;
}

function playCustom(custom: CustomSound, volume: number): boolean {
  const gainScale = clampSoundVolume(volume) / 100;
  if (gainScale <= 0) return true;
  installSoundActivity();
  const ctx = audioContext();
  if (!ctx) return false;
  const run = async () => {
    const buffer = await loadCustomBuffer(ctx, custom);
    if (!buffer) return;
    if (!(await resumeContext(ctx))) return;
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    const gain = ctx.createGain();
    gain.gain.value = gainScale;
    source.connect(gain);
    gain.connect(ctx.destination);
    source.start();
  };
  void run().catch(() => undefined);
  return true;
}

/** Forget a removed uploaded sound's decoded bytes so it is not kept in memory. */
export function forgetCustomSound(id: string) {
  buffers.delete(id);
  pendingBuffers.delete(id);
}

/**
 * Decode an imported sound now, before it is offered in the picker. Returns false when the
 * webview cannot decode the file, so the upload can be reported and discarded rather than
 * becoming an entry that only fails when an event fires.
 */
export async function preloadCustomSound(custom: CustomSound): Promise<boolean> {
  installSoundActivity();
  const ctx = audioContext();
  if (!ctx) return false;
  return Boolean(await loadCustomBuffer(ctx, custom));
}

/** Play one built-in preset directly, ignoring the settings gates. */
export function previewBuiltinSound(
  preset: BuiltinSoundId = "request",
  volume: number = DEFAULT_EVENT_VOLUME,
): boolean {
  return withRunningContext((ctx) => schedulePreset(ctx, preset, volume));
}

/** Play an uploaded sound directly at the given volume, ignoring the settings gates. */
export function previewCustomSound(custom: CustomSound, volume = DEFAULT_EVENT_VOLUME): boolean {
  return playCustom(custom, volume);
}

function eventEnabled(settings: SoundEffectsSettings, event: SoundEvent): boolean {
  switch (event) {
    case "request":
      return settings.on_request;
    case "presentation":
      return settings.on_presentation;
    case "build":
      return settings.on_build;
    case "session":
      return settings.on_session_exit;
  }
}

function playEventSound(settings: SoundEffectsSettings, event: SoundEvent): boolean {
  const config = settings[event];
  const volume = clampSoundVolume(config.volume);
  if (volume <= 0) return true;
  const soundId = effectiveEventSoundId(settings, event);
  const custom = settings.custom_sounds.find((entry) => entry.id === soundId);
  if (custom) return playCustom(custom, volume);
  const preset = isBuiltinSound(soundId) ? soundId : DEFAULT_EVENT_SOUND[event];
  return withRunningContext((ctx) => schedulePreset(ctx, preset, volume));
}

/** Play the sound configured for one event, ignoring master/condition gates. */
export function previewSoundForEvent(
  settings: Partial<SoundEffectsSettings> | null | undefined,
  event: SoundEvent,
): boolean {
  return playEventSound(soundSettingsOrDefault(settings), event);
}

/**
 * Play the sound for one app event if the operator's settings allow it.
 *
 * `force` is for Settings' preview buttons: it ignores the master switch and the gates so the
 * operator can hear the sound before turning it on.
 */
export function playSound(
  settings: Partial<SoundEffectsSettings> | null | undefined,
  event: SoundEvent,
  options: { force?: boolean } = {},
): boolean {
  const resolved = soundSettingsOrDefault(settings);
  if (!options.force) {
    if (!resolved.enabled) return false;
    if (!eventEnabled(resolved, event)) return false;
    if (resolved.only_when_unfocused && isWindowFocused()) return false;
    if (resolved.only_when_afk && !isAfk(resolved.afk_seconds)) return false;
  }
  return playEventSound(resolved, event);
}
