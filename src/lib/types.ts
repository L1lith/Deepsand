/**
 * Types mirroring the Rust payloads in `src-tauri/src/state.rs`.
 *
 * Serde serialises those structs as camelCase, and the enums in
 * `deepsand-core::model` keep their own shape (`Access` is "read"/"write",
 * `NetworkPolicy` is an internally-tagged object). Keeping this file in sync is
 * the only contract between the two halves of the app.
 */

import { t } from "../i18n";

export type Access = "read" | "write";

export type NetworkPolicy =
  | { mode: "none" }
  | { mode: "internet" }
  // Stored as `allowlisted`. A state file written before the rename says
  // `restricted`; the backend still reads that and rewrites it on the next save.
  | { mode: "allowlisted"; allow: string[] }
  | { mode: "full" };

export type DeepCodeMode = "allow_all" | "strict";

/**
 * Where a project's standing instructions come from.
 *
 * Three answers rather than a flag beside a string: "use the app-wide one", "use mine" and "send
 * none" are three different intentions, and only `custom` needs a text box.
 */
export type UserPromptMode = "global" | "custom" | "off";

export type CredentialSource = "inherit_host" | "project";

export interface Credentials {
  source: CredentialSource;
  model?: string | null;
  base_url?: string | null;
  api_key?: string | null;
  thinking_enabled?: boolean | null;
  reasoning_effort?: string | null;
  extra_env?: Record<string, string>;
}

/**
 * One project's network allowlist, as the backend resolves it.
 *
 * `project` is the half the operator edits for this project; `global` is the
 * app-wide list it inherits, shown read-only so the full picture is visible
 * without a second screen. `effective` is the union actually enforced.
 */
/**
 * What a remote client may do. Each is independent, and the default is
 * "watch and drive, but do not widen anything".
 */
export interface RemoteCapabilities {
  control: boolean;
  /** Answer permission requests, change grants and allowlists. */
  grantPermissions: boolean;
  manageProjects: boolean;
  /** Network mode, hardening, credentials, and the remote config itself. */
  changeSecurity: boolean;
}

export type RemoteScope = { kind: "app" } | { kind: "project"; projectId: string };

export interface RemoteServerConfig {
  id: string;
  label: string;
  scope: RemoteScope;
  bind: string;
  port: number;
  tls: "off" | "selfSigned";
  capabilities: RemoteCapabilities;
  token: string;
}

export interface RemoteAccessSettings {
  /** The feature toggle. While false the UI shows none of this. */
  enabled: boolean;
  persistAcrossRestarts: boolean;
  lockoutAfterFailures: number;
  servers: RemoteServerConfig[];
}

export interface RemoteServerView {
  id: string;
  label: string;
  scopeKind: "app" | "project";
  projectId: string | null;
  bind: string;
  port: number;
  tls: "off" | "selfSigned";
  capabilities: RemoteCapabilities;
  token: string;
  redactedToken: string;
  displayUrl: string;
  loopbackOnly: boolean;
  running: boolean;
  boundAddr: string | null;
}

export interface RemoteAccessView {
  enabled: boolean;
  persistAcrossRestarts: boolean;
  lockoutAfterFailures: number;
  servers: RemoteServerView[];
  uiDir: string | null;
}

export interface SecretView {
  name: string;
  /** A placeholder. The real value never leaves the backend. */
  masked: string;
  /** Worth knowing only for spotting a truncated paste. */
  length: number;
  /** False when this secret is stored but deliberately not given to the sandbox. */
  enabled: boolean;
}

export interface SecretListView {
  projectId: string;
  secrets: SecretView[];
  /** False when the encryption key could not be opened, with the reason why. */
  available: boolean;
  unavailableReason: string | null;
  /** True when a sandbox is running and would need a restart to see a change. */
  restartNeeded: boolean;
  /** Names that cannot be used, so the form can refuse them up front. */
  reserved: string[];
}

export type ToolMode = "enabled" | "disabled" | "default";

/** A project's override for automatic `/continue` when it starts from an earlier conversation. */
export type AutoContinueMode = "enabled" | "disabled" | "default";

export interface ToolView {
  id: string;
  label: string;
  description: string;
  category: string;
  /** The project's own page, opened in the machine's browser from the tool row. */
  homepage: string | null;
  provider: string;
  enabled: boolean;
  /** This project's own answer, before the global and app defaults are applied. */
  mode: ToolMode;
  /** What the project would get if its mode were "default". */
  defaultEnabled: boolean;
  /** False when this tool cannot be installed into the runtime image at all. */
  available: boolean;
  /** Why not, so a greyed-out row explains itself. */
  unavailableReason: string | null;
  /** Hosts the tool opens in the network filter while it is on. */
  hosts: string[];
  /**
   * What turning this on costs, when that is more than a moment: the browser is most of a
   * gigabyte and a couple of minutes of building. Null for the tools whose cost is not worth a
   * sentence, which is all but two of them.
   */
  costNote: string | null;
  /**
   * The base image the tool needs.
   *
   * A tool is never unavailable because of the operator's operating system -- the
   * container is always Linux. It is unavailable because the image is not the one it
   * needs, which is what this names.
   */
  requires: string;
}

export interface ToolCatalogView {
  projectId: string;
  tools: ToolView[];
  /** Hosts the enabled tools contribute to this project's allowlist. */
  effectiveHosts: string[];
  /** The image tag this selection builds to. */
  image: string;
  runningImage: string | null;
}

export interface EffortOption {
  value: string;
  label: string;
  /** What the state means, shown as the slider's tooltip. */
  description: string;
}

/** What came of attaching files pasted or dropped into the terminal. */
export interface AttachmentView {
  /** Paths, inside the sandbox, to type into the terminal. */
  paths: string[];
  /** What could not be attached, each with its reason. */
  problems: string[];
  /**
   * Host paths outside every permitted directory, returned instead of copied when the
   * operator has asked to be warned. The window confirms, then calls again.
   */
  outside: string[];
  /**
   * Host directories outside every permitted directory. Nothing has been copied or granted;
   * the window asks whether to grant read/read-write access or copy the tree in.
   */
  folders: string[];
  /**
   * Dropped files large enough to confirm before copying. Nothing has been copied for
   * these when returned; the window shows the size and calls again with confirmation.
   */
  large: AttachmentLargeFile[];
}

/** One dropped file waiting on the operator's confirmation because of its size. */
export interface AttachmentLargeFile {
  /** Host path, so the window can show which file this is and return it for confirmation. */
  path: string;
  sizeBytes: number;
}

/** One model the configured API offers. */
export interface ModelChoice {
  /** What goes into `MODEL`, and therefore what the sandbox runs. */
  id: string;
  /** What to show in the dropdown. Falls back to the id when the API has no name. */
  name: string;
}

/** A project's model setting, as the header's dropdown needs it. */
export interface ModelView {
  projectId: string;
  /** The project's own model, or null when it defers to configuration. */
  value: string | null;
  deferring: boolean;
  /** What configuration resolves to right now, shown beside "Defer to Config". */
  configured: string;
  /** What the API offers; empty until asked, or when it cannot be reached. */
  options: ModelChoice[];
  /** Why the list could not be read, when it could not be. */
  problem: string | null;
  appliedLive: boolean;
  restartNeeded: boolean;
}

export interface EffortView {
  projectId: string;
  /** "none" | "low" | "high" | "max" | "default" */
  value: string;
  options: EffortOption[];
  controlling: boolean;
  /** True only when a running sandbox did not receive the change. */
  restartNeeded: boolean;
  /** True when this project defers to the operator's own settings.json. */
  deferring: boolean;
  /** Whether a running sandbox received the change as well as it being saved. */
  appliedLive: boolean;
}

/** One recurring UTC window during which DeepSeek charges peak (surge) rates. */
export interface DeepSeekPeakWindow {
  /** Minutes after UTC midnight, inclusive. */
  startMinuteUtc: number;
  /** Minutes after UTC midnight, exclusive. */
  endMinuteUtc: number;
}

/**
 * DeepSeek's surge-pricing schedule for one project.
 *
 * `isDeepSeek` is true only when the project's resolved model API is DeepSeek's own host;
 * a DeepSeek model served through another provider follows that provider's rate card.
 */
export interface DeepSeekPricingView {
  projectId: string;
  isDeepSeek: boolean;
  /** Recurring peak windows in UTC, Monday through Friday. Empty when not DeepSeek. */
  peakWindowsUtc: DeepSeekPeakWindow[];
}

export interface AllowlistView {
  projectId: string;
  /** The project's network mode. None of this applies unless the mode is allowlisted. */
  mode: string;
  /** False when the mode means the list is never consulted. */
  allowlisted: boolean;
  project: string[];
  global: string[];
  effective: string[];
  /** Entries that will not parse, and so are doing nothing. */
  problems: string[];
  /** Entries that parse but widen access a great deal. */
  risky: string[];
}

export interface ResourceLimits {
  memory_mb: number;
  cpus: number;
  pids_limit: number;
  tmpfs_mb: number;
  stop_timeout_s: number;
}

export interface SecuritySettings {
  seccomp: "default" | "hardened";
  read_only_rootfs: boolean;
  netfilter_required: boolean;
  no_new_privileges: boolean;
  apparmor: boolean;
  tmpfs_noexec: boolean;
}

/**
 * What Deepsand should do when the operator logs in.
 *
 * `background` starts with no window and only the tray icon, which is the difference the old
 * boolean could not express.
 */
export type StartupMode = "off" | "background" | "foreground";

/** What a finished tool-version check found. */
export interface ToolUpdateReport {
  /** One sentence per cache entry that had something to say. Empty when all is well. */
  notes: string[];
  checkedAt: number;
}

/** One event's selected sound and gain percentage. */
export interface EventSoundSettings {
  /** Built-in preset id, uploaded custom sound id, or empty for the event's default. */
  sound: string;
  /** Gain percentage; 100 is the normal mix and values above 100 amplify quiet audio. */
  volume: number;
}

/** An uploaded audio file stored in Deepsand's data directory. Never carries a host path. */
export interface CustomSound {
  id: string;
  name: string;
  file: string;
  mime: string;
  bytes: number;
}

/** One uploaded sound's bytes as base64, read by the webview to decode for playback. */
export interface CustomSoundAudio {
  mime: string;
  data: string;
}

/**
 * Sound-effect configuration.
 *
 * Mirrors `SoundEffectsSettings` in `crates/deepsand-core/src/model.rs` by hand. The master
 * switch is off by default; the two conditions are independent gates and both must hold when
 * both are on.
 */
export interface SoundEffectsSettings {
  enabled: boolean;
  only_when_afk: boolean;
  only_when_unfocused: boolean;
  /** Seconds without mouse or keyboard activity before the operator counts as away. */
  afk_seconds: number;
  on_request: boolean;
  on_presentation: boolean;
  on_build: boolean;
  on_session_exit: boolean;
  /** Per-event sound choice and gain. */
  request: EventSoundSettings;
  presentation: EventSoundSettings;
  build: EventSoundSettings;
  session: EventSoundSettings;
  custom_sounds: CustomSound[];
}

/** Atmosphere palettes for the Vaporwave sunset scene. */
export type VaporwavePalette = "magenta-sunset" | "miami-aqua" | "chrome-midnight";

/** Configuration for the Vaporwave theme's procedural sunset horizon. */
export interface VaporwaveSettings {
  palette: VaporwavePalette;
  /** Horizon-speed dial in BPM (60–160; 112 is the reference default). */
  bpm: number;
  scanlines: boolean;
}

/** The colour themes the window can render in. */
export type AppTheme =
  | "midnight"
  | "candy"
  | "daylight"
  | "aero"
  | "ember"
  | "dino"
  | "vaporwave";

export interface AppSettings {
  image: string;
  default_network: NetworkPolicy;
  default_limits: ResourceLimits;
  security: SecuritySettings;
  egress_allowlist: string[];
  auto_restart_on_grant: boolean;
  /**
   * Resume projects that were running when the app last closed. Global; the per-project
   * `resumeOnLaunch` remains the narrower opt-in. What the resumed conversation does next is
   * the separate `auto_continue_on_start` setting.
   */
  auto_resume_on_launch: boolean;
  /**
   * Send `/continue` automatically when a project starts from an earlier conversation. On by
   * default; a project's `autoContinueOnStart` can override it.
   */
  auto_continue_on_start: boolean;
  /**
   * Default completion rule for tasks without a per-task override. `silent` allows the agent's
   * completion tool; `image-approval` requires an operator decision on a task-review image.
   */
  task_completion_policy: TaskCompletionPolicy;
  notify_on_request: boolean;
  /** Short sound effects for events that need attention while the operator is elsewhere. */
  sound_effects: SoundEffectsSettings;
  /** The colour theme the window renders in. Defaults to the original dark theme. */
  theme: AppTheme;
  /** Whether decorative theme animations such as the Frutiger Aero bubbles play. */
  theme_animations: boolean;
  /** Percent speed for theme animations; 100 is normal. Fallback for themes without their own. */
  theme_animation_speed: number;
  /** Per-theme animation speed percentages; missing themes fall back to theme_animation_speed. */
  theme_animation_speeds?: Partial<Record<AppTheme, number>>;
  /** Configuration for the Vaporwave theme's sunset horizon scene. */
  vaporwave: VaporwaveSettings;
  /**
   * Warn before copying in a file dropped from outside the project's directories. On by
   * default; the drop dialog's "don't warn me again" turns it off, and Settings can put it
   * back.
   */
  warn_on_outside_drops: boolean;
  /**
   * Warn on launch when this Windows build is below Docker Desktop's minimum. On by default;
   * the warning's "don't show this again" turns it off, and Settings can put it back. The
   * warning never blocks a start.
   */
  warn_on_unsupported_windows: boolean;
  default_base_url: string;
  default_model: string;
  data_dir?: string | null;
  startup: StartupMode;
  /** Closing the window hides Deepsand instead of stopping it. Off by default. */
  close_to_tray: boolean;
  /**
   * Whether **Quit to Desktop** and the tray's **Quit** also stop Docker Desktop.
   *
   * On by default. The stop only happens when no container the app cannot account for is still
   * running, because stopping Docker Desktop ends every container on the machine.
   */
  stop_docker_on_quit: boolean;
  /** Whether Deepsand may ask the registries about cached tools. On by default. */
  check_tool_updates: boolean;
  /**
   * Standing instructions for every project that has not overridden them.
   *
   * Sent to the model before anybody types anything, in each project whose own mode is `global`.
   * Empty means nothing is sent.
   *
   * Optional, and that is not a detail: the backend skips it when it is empty, like every other
   * empty string it stores, so a window that renders it directly shows the literal word
   * "undefined" in the text box. Read it as `?? ""`.
   */
  user_prompt?: string;
  /** What a new project starts with for the agent's HTML preview capability. Off by default. */
  default_present_html: boolean;
  /** What a new project starts with for the agent's image display capability. Off by default. */
  default_show_image: boolean;
  /**
   * Custom global per-tool defaults. Absent means Default, which resolves to Deepsand's
   * built-in default (image on, every catalogue tool and HTML previews off).
   */
  default_tool_modes?: Record<string, ToolMode>;
}

export interface ProjectView {
  /** Whether this project starts itself when Deepsand starts. */
  resumeOnLaunch: boolean;
  /** This project's override for automatic `/continue` when it resumes a conversation. */
  autoContinueOnStart: AutoContinueMode;
  id: string;
  name: string;
  slug: string;
  rootDir: string;
  createdAtMs: number;
  network: NetworkPolicy;
  limits: ResourceLimits;
  credentials: Credentials;
  deepcodeMode: DeepCodeMode;
  allowedRoots: string[];
  notes: string;
  /** Where this project's standing instructions come from. */
  userPromptMode: UserPromptMode;
  /** This project's own instructions, used when the mode is `custom`. */
  userPrompt: string;
  /** Whether the sandbox may ask for permissions at all. On unless turned off. */
  requestsEnabled: boolean;
  /** Whether the agent may show a static HTML preview. Off by default. */
  presentHtml: boolean;
  /** The project's own answer for HTML previews, before global defaults. */
  presentHtmlMode: ToolMode;
  /** What HTML previews would be if this project deferred. */
  presentHtmlDefault: boolean;
  /** Whether the agent may show an image from the sandbox. Off by default. */
  showImage: boolean;
  /** The project's own answer for image display, before global defaults. */
  showImageMode: ToolMode;
  /** What image display would be if this project deferred. */
  showImageDefault: boolean;
  /**
   * Host paths the operator refused with "Don't ask again", each covering everything
   * beneath it. Absent when there are none, because the backend skips empty lists.
   */
  blockedPaths?: string[];
  /** Hosts refused with "Don't ask again", each covering its subdomains. */
  blockedHosts?: string[];
  containerName: string;
  running: boolean;
  /**
   * Whether a start is in flight, including one the automatic restart asked for. Read from the
   * backend rather than copied into the window, so the Run buttons cannot look idle while the
   * start lock is held.
   */
  starting: boolean;
  /**
   * Whether Deepsand has this project's sandbox frozen, which it does while a permission dialog
   * is open or while the agent has been idle.
   */
  paused: boolean;
  /**
   * Why it is paused when the reason is idleness. `paused` is also true while a permission
   * dialog is open; this lets the window say "idle — type to resume" instead of "held".
   */
  idlePaused: boolean;
  workspaceExists: boolean;
  grantCount: number;
  pendingRequests: number;
}

/** Docker Desktop's host file-sharing list, as Settings shows it. */
export interface DockerShareReport {
  configured: number;
  existing: number;
  missing: number;
}

/** What a Docker share prune removed, and where its backup is. */
export interface DockerSharePrune {
  removed: number;
  kept: number;
  backup: string;
}

/**
 * The size of the selected project's folder on disk.
 *
 * Measured separately from `ProjectView`: walking a large folder is slow, and the project list
 * is read far more often than a project is selected.
 */
export interface ProjectDiskUsage {
  projectId: string;
  /** Total bytes of the regular files under the project folder. */
  bytes: number;
  /** False when some entry could not be read; `bytes` is then a lower bound. */
  complete: boolean;
}

/** The project instruction file DeepCode will load, and its size estimate. */
export interface ProjectInstructionDiagnostic {
  /** The active file in DeepCode's relative spelling: `./AGENTS.md` or `./.deepcode/AGENTS.md`. */
  path: string;
  bytes: number;
  /** Rough token estimate (`bytes / 4`), not a tokenizer count. */
  estimatedTokens: number;
  overBudget: boolean;
  warningThresholdBytes: number;
}

/** The container limits a project will actually run with, beside what it requested. */
export interface ProjectLimitsDiagnostic {
  requestedMemoryMb: number;
  requestedTmpfsMb: number;
  requestedCpus: number;
  effectiveMemoryMb: number;
  effectiveTmpfsMb: number;
  effectiveCpus: number;
  /** `docker info`'s MemTotal in MiB, when the engine last reported it. */
  engineMemoryMb?: number;
  /** `docker info`'s NCPU, when the engine last reported it. */
  engineCpus?: number;
  /** True when Docker's VM memory reduced the requested memory or `/tmp`. */
  reduced: boolean;
  warning?: string;
}

/** Project settings/Activity diagnostics: instruction size and fitted container limits. */
export interface ProjectDiagnostics {
  projectId: string;
  instructions?: ProjectInstructionDiagnostic;
  limits: ProjectLimitsDiagnostic;
}

export type TaskStatus = "pending" | "submitted" | "waiting" | "done";

/** How a task may be finished: silently, or only after the operator approves a reviewed image. */
export type TaskCompletionPolicy = "silent" | "image-approval";

/** One task in a project's operator-written queue. */
export interface TaskView {
  id: string;
  text: string;
  /** Whether the automatic dispatcher should send this task when the agent is free. */
  autoSubmit: boolean;
  /** Per-task completion rule; absent means it inherits the app-wide default. */
  completionPolicy?: TaskCompletionPolicy;
  status: TaskStatus;
  /** The agent's question when `status` is `waiting`. */
  question?: string;
  /** The operator's answer, kept so the agent can read it later. */
  answer?: string;
  /** Which agent (main or a named subagent) claimed the task. */
  claimedBy?: string;
  /** Bounded completion or skip summary from the agent. */
  result?: string;
  /** True when the agent deliberately skipped the task; status is `done`. */
  skipped: boolean;
  /** Files/folders the operator attached; host paths stay in the host UI. */
  attachments: TaskAttachmentView[];
  updatedAtMs?: number;
  createdAtMs: number;
  submittedAtMs?: number;
  completedAtMs?: number;
}

/** One file or folder attached to a task. `path` is the operator's host path. */
export interface TaskAttachmentView {
  name: string;
  path: string;
  isDir: boolean;
  /** Present once the file is available inside the sandbox (workspace/grant or copied at dispatch). */
  sandboxPath?: string;
}

/** Result of classifying a dropped/picked path before adding it to a task. */
export interface TaskAttachmentProbeView {
  path: string;
  name: string;
  isDir: boolean;
  outside: boolean;
  large: boolean;
  problem?: string;
}

/** One proposed task inside an agent task suggestion. */
export interface SuggestedTaskView {
  text: string;
  note?: string;
}

/** A non-blocking set of tasks proposed by the agent. */
export interface TaskSuggestionView {
  id: string;
  title: string;
  purpose?: string;
  tasks: SuggestedTaskView[];
  createdAtMs: number;
}

/** One agent in the active DeepCode tree, as the Agents tab draws it. */
export interface AgentNodeView {
  sessionId: string;
  parentSessionId?: string;
  rootSessionId?: string;
  name: string;
  depth: number;
  description: string;
  status: string;
  activeTokens?: number;
  updateTime?: string;
  summary?: string;
  assistantReply?: string;
  tool?: string;
  /** `permission` or `question` when the agent is blocked on the operator. */
  attention?: "permission" | "question";
}

/** The bounded tree snapshot published by the patched CLI. */
export interface AgentsView {
  v: number;
  rootSessionId?: string;
  activeSessionId?: string;
  activeStatus?: string;
  updatedAtMs?: number;
  agents: AgentNodeView[];
}

/** One recent message in an agent transcript pane. */
export interface AgentFeedEvent {
  id: string;
  role: "user" | "assistant" | "tool" | "system";
  kind: string;
  text: string;
  toolName?: string;
  at?: string;
}

/** The recent transcript feed of one agent session. */
export interface AgentFeedView {
  v: number;
  sessionId: string;
  updatedAtMs?: number;
  events: AgentFeedEvent[];
}

/** What one `importGitProject` did. */
export interface GitImportResult {
  /** The project that was created, when the clone succeeded. */
  project: ProjectView | null;
  /**
   * The repository refused the credentials already on this machine, so the window should ask for
   * a username and token and try again.
   */
  needsCredentials: boolean;
  /** Git's own last words, when nothing was created. */
  detail: string;
}

/** A newer version than the one this build reports. */
export interface UpdateInfo {
  version: string;
  notes: string;
  /** RFC 3339, when the release announced a date. */
  date: string | null;
}

/**
 * The answer to "is there a newer Deepsand?".
 *
 * Three-valued on purpose: `update: null` with `error: null` means up to date, and a set
 * `error` means the question could not be asked. Reporting a dead network as "up to
 * date" would be a claim the operator has no way to check.
 */
export interface UpdateCheck {
  currentVersion: string;
  update: UpdateInfo | null;
  error: string | null;
}

/** Download progress, as the Rust side reports it. */
export type UpdateProgress =
  | { phase: "downloading"; downloaded: number; total: number | null }
  | { phase: "installing" };

export interface DockerStatus {
  available: boolean;
  client_version: string;
  server_version: string;
  operating_system: string;
  desktop: boolean;
  /**
   * Stopped by this app's idle stage, not unreachable. The status strip shows a neutral
   * message and the next Run (or the power-menu Start) wakes it.
   */
  idle_sleep: boolean;
  /**
   * The Docker CLI works but the engine gave no server answer. This is the neutral offline
   * state, even if the Docker Desktop UI is open: the next Run attempts to start it. A
   * remembered wedge is `available: false` with `stopped: false` and keeps the restart control;
   * a missing CLI is an error, not this state.
   */
  stopped: boolean;
  image_present: boolean;
  /**
   * The engine's total RAM in MiB (`docker info`'s `MemTotal`): on Docker Desktop, the VM's
   * memory. Absent when the engine did not report it; the backend leaves project limits as
   * requested in that case.
   */
  memory_mb?: number;
  /** `docker info`'s `NCPU`: the logical CPUs the engine's VM offers. */
  cpus?: number;
  detail: string;
}

/**
 * The host's own compatibility and stability record.
 *
 * Read by a separate command after the window is up: it spawns `reg` and `wevtutil`, and the
 * first paint must not wait for them. `dockerDesktopSupported` is `null` when the build could
 * not be read, which is not a verdict.
 */
export interface HostHealth {
  windowsBuild: number | null;
  dockerDesktopSupported: boolean | null;
  minimumWindowsBuild: number;
  unexpectedShutdowns: number;
  lastBugcheck: string | null;
}

export interface AppInfo {
  version: string;
  /** Whether this binary is a local build rather than a release. Shown beside the version. */
  dev: boolean;
  dataDir: string;
  /**
   * `null` until the window has asked (`dockerStatus()`), which it does once it is up.
   * Deliberately not fetched during the first paint: a probe is three Docker CLI calls, and
   * nothing drawn before the app is usable needs an answer to them.
   */
  docker: DockerStatus | null;
  hostConfig: Record<string, string>;
  settings: AppSettings;
}

export interface GrantView {
  id: string;
  projectId: string;
  hostPath: string;
  containerPath: string;
  slug: string;
  access: Access;
  label: string;
  purpose: string;
  source: string;
  createdAtMs: number;
  exists: boolean;
}

export interface PlanPreview {
  text: string;
  warnings: string[];
  mountCount: number;
  networkMode: string;
  image: string;
  containerName: string;
  credentialProvenance: string;
  apiKeyPresent: boolean;
}

export interface PathCheck {
  allowed: boolean;
  resolved: string | null;
  reason: string | null;
}

export interface SessionStatus {
  projectId: string;
  running: boolean;
  /** A start is in flight but has not registered a session yet. */
  starting: boolean;
  commandLine: string | null;
  containerName: string;
  networkMode: string;
  warnings: string[];
}

/** The operator's plain shell in a project's existing sandbox. */
export interface FreeShellStatus {
  projectId: string;
  running: boolean;
  containerName: string;
}

/** One catalogue entry a tool request names, as the operator's dialog shows it. */
export interface RequestedToolDetail {
  id: string;
  label: string;
  /** The catalogue's description; empty when the id is not in the catalogue. */
  description: string;
}

export interface PermissionRequestView {
  id: string;
  /** Restored from an earlier session; answering queues a prompt for the resumed conversation. */
  deferred: boolean;
  projectId: string;
  projectName: string;
  /**
   * Which request tool the agent used.
   *
   * "network_access", "tool_install" and "package_install" reuse the same dialog; the
   * backend writes a `title` per kind, and `description` carries the destinations, tool
   * ids or package names for those three.
   */
  kind:
    | "directory_access"
    | "locate_resource"
    | "network_access"
    | "tool_install"
    | "package_install"
    | "secret";
  title: string;
  description: string;
  purpose: string | null;
  requestedAccess: "read" | "write";
  requestedKind: "directory" | "file";
  hasClaimedPath: boolean;
  claimedPath: string | null;
  claimedPathRejection: string | null;
  /** For a tool request: what each requested id is, from the host's catalogue. */
  toolDetails: RequestedToolDetail[];
  receivedAt: string;
  surfacedAtMs: number;
  provenance: string;
  /** A secret a request named, so the dialog can show and confirm it. */
  secretName: string | null;
  secretValue: string | null;
}

export interface PresentationActionView {
  id: string;
  kind: "button" | "text" | "image" | "file";
  label: string;
  placeholder?: string;
  multiline: boolean;
}

/** One slide in an image presentation. A single image is a one-slide carousel. */
export interface PresentationImageView {
  dataUrl: string;
  alt: string;
  caption?: string;
}

/** Host-owned task decision attached to an image presentation. */
export interface PresentationTaskReviewView {
  taskId: string;
  taskTitle: string;
}

/**
 * One thing the agent wants shown in this window.
 *
 * `document` is a complete, host-sanitised HTML document with its own CSP; it is rendered in
 * a sandboxed iframe with no scripts. `images` are host-validated data URLs, never paths.
 * `taskReview` is host-owned: its labels, colours and the resulting task state never come
 * from the agent.
 */
export interface PresentationView {
  id: string;
  /** Restored from an earlier session; answering queues a prompt for the resumed conversation. */
  deferred: boolean;
  projectId: string;
  projectName: string;
  kind: "html" | "image";
  title: string;
  note: string | null;
  document?: string;
  /** Present for an image presentation; one entry is a normal image, several are a carousel. */
  images?: PresentationImageView[];
  actions: PresentationActionView[];
  /** Host-rendered completion controls for an image task review. */
  taskReview?: PresentationTaskReviewView;
  receivedAtMs: number;
}

export interface RejectedRequestView {
  projectId: string;
  file: string;
  reason: string;
}

export interface BlockedEgressView {
  host: string;
  port: number;
  atMs: number;
  reason: string;
}

/** One of Deepsand's containers, as the Activity panel lists it. */
export interface ContainerView {
  name: string;
  image: string;
  /** Docker's lowercase state: running, paused, created, exited, dead. */
  state: string;
  /** Docker's own line, e.g. "Up 12 minutes". */
  status: string;
  projectId: string | null;
  projectName: string | null;
  createdAtMs: number | null;
  /**
   * Whether a live session owns the container: this app's, or another Deepsand process's that is
   * still running (`deepsandctl`, or a second instance). Separate from `abandonedReason`: a
   * container can be running and abandoned, or stopped and still owned for the moment it takes
   * to tear down.
   */
  inUse: boolean;
  /**
   * Why the sweep considers this container abandoned, or `null` when it is in use or its owner
   * cannot be judged. A code rather than a sentence, because the host writes no interface
   * language.
   */
  abandonedReason: "project-missing" | "no-session" | "previous-run" | null;
}

export interface DecisionPayload {
  requestId: string;
  /**
   * `deny` is final: the model is told not to ask for this resource again.
   * `defer` is "not now": refused this time, and the model may ask again later.
   */
  decision: "allow" | "deny" | "defer";
  message: string;
  hostPath?: string | null;
  access?: "read" | "write" | null;
  restart?: boolean | null;
  /** What the operator settled on for a secret request. */
  secretName?: string | null;
  secretValue?: string | null;
  /** Debian packages the operator approved, when narrower than the request. */
  packages?: string[] | null;
}

export const DEFAULT_LIMITS: ResourceLimits = {
  memory_mb: 4096,
  cpus: 2,
  pids_limit: 512,
  tmpfs_mb: 2048,
  stop_timeout_s: 10,
};

/** Human label for a network policy, used in badges and pickers. */
/**
 * The mode as everything here compares it.
 *
 * The backend writes `restricted` for the allowlist mode -- deliberately, so a build from before
 * the rename can still read the state file -- and reads both spellings. Everything in the window
 * compares against `allowlisted`, so that one mode matched nothing: the project's Permissions tab
 * showed no selection while an allowlisted project was selected, and picking any other mode then
 * looked like the first selection. Normalised here, once, rather than at every comparison.
 */
export function policyMode(policy: NetworkPolicy): NetworkPolicy["mode"] {
  return (policy.mode as string) === "restricted" ? "allowlisted" : policy.mode;
}

export function networkLabel(policy: NetworkPolicy): string {
  switch (policyMode(policy)) {
    case "none":
      return t("network.none");
    case "internet":
      return t("network.internet");
    case "allowlisted":
      return t("network.allowlisted");
    case "full":
      return t("network.full");
  }
}

/** The same label for a bare mode string, as the activity and permission views carry it. */
export function networkModeLabel(mode: string): string {
  return networkLabel({ mode: mode === "restricted" ? "allowlisted" : mode } as NetworkPolicy);
}

export function networkDescription(policy: NetworkPolicy): string {
  switch (policyMode(policy)) {
    case "none":
      return t("network.noneDescription");
    case "internet":
      return t("network.internetDescription");
    case "allowlisted":
      return t("network.allowlistedDescription");
    case "full":
      return t("network.fullDescription");
  }
}

export function accessLabel(access: Access): string {
  return access === "write" ? t("access.readWrite") : t("access.readOnly");
}

/**
 * Translate the known Docker status sentences the backend writes.
 *
 * `DockerStatus.detail` is produced in `deepsand-core`, which has no notion of
 * the interface language. The window is where these sentences become visible,
 * so it maps the ones it knows back to bundle keys. Unknown text is returned
 * unchanged: a future diagnostic should still reach the operator rather than be
 * replaced by a generic sentence.
 */
export function dockerDetail(detail: string): string {
  if (detail.startsWith("Docker Desktop is stopped to save resources")) {
    return t("docker.detailIdleSleep");
  }
  if (detail.startsWith("Docker Desktop is not running")) {
    return t("docker.detailNotRunning");
  }
  if (detail.startsWith("Docker Desktop is running, but its daemon is not answering")) {
    return t("docker.detailNoAnswer");
  }
  if (detail.startsWith("Docker Desktop could not start its VM")) {
    return t("docker.detailNoMemory");
  }
  if (detail.startsWith("Docker Desktop detected")) {
    return t("docker.detailDesktopLimited");
  }
  return detail;
}
