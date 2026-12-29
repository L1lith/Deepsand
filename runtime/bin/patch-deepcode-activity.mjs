#!/usr/bin/env node
/**
 * Tell the host when DeepCode's prompt is actually waiting for the operator.
 *
 * The host pauses an otherwise quiet sandbox, and the one thing it cannot infer from the
 * terminal is whether a turn is still running: a model thinking, a tool executing and a prompt
 * waiting all look like silence on the PTY. This patch adds a small effect to the CLI's App
 * component that writes an activity report next to the request spool:
 *
 *   /deepsand/ipc/requests/activity/agent.json
 *
 * The report says `busy`, `turnBusy`, `promptReady`, when that state began (`sinceMs`) and when
 * the report was written (`atMs`). `promptReady` is the readiness signal the host needs before
 * submitting a queued prompt: it is true only once a resumed session has finished loading and
 * the prompt input itself is the active surface (not a session picker, question form,
 * permission prompt or busy turn). A heartbeat every 15 seconds keeps `atMs` fresh; the host
 * refuses a stale report for idling.
 *
 * The file lives in the already-writable request mount, under a directory rather than as a
 * request-shaped `*.json`, so the request scanner ignores it and no new mount is needed.
 *
 * This is a **hint**, not an authorisation. The sandbox can write it; it may only influence
 * whether an otherwise idle container is paused and when a replay prompt is submitted. It
 * decides no permission, mount or network rule. The host also fails closed: missing, stale,
 * busy or unreadable is "do not pause".
 *
 * The patch is exact rather than clever, and fail-closed: an unrecognised bundle fails the
 * build instead of shipping an image that can never pause. Run `--check` after `--apply`; the
 * Dockerfile does both, and `--self-test` too.
 *
 * Usage:
 *   node patch-deepcode-activity.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-activity.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-activity.mjs --self-test
 */

import { execFileSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdtempSync,
  mkdirSync as __deepsandActivityMkdir,
  readFileSync,
  renameSync as __deepsandActivityRename,
  rmSync,
  statSync,
  writeFileSync as __deepsandActivityWrite,
} from "node:fs";
import { dirname, join, join as __deepsandActivityJoin, resolve } from "node:path";
import { tmpdir } from "node:os";

/** Marks the effect this script writes, so a second run is a no-op and --check is exact. */
const EFFECT_MARKER = "deepsand: report agent activity for idle pausing";
const IMPORT_MARKER = "deepsand: activity report imports";
const STATE_MARKER = "deepsand: replay readiness state";
const STARTUP_MARKER = "deepsand: startup readiness for replay";

/**
 * The App component's running-process state. Its declaration is both the anchor and proof
 * that `busy`, `compacting` and `runningProcesses` are all in scope at the insertion point.
 */
const BUSY_ANCHOR =
  /const \[runningProcesses, setRunningProcesses\] = \(0, (import_react\d+)\.useState\)\(null\);/;

/**
 * The readiness inputs are the variables the App component computes for its own render
 * branch. `pendingPromptDialog` sits immediately after all of them and is unique in the App
 * module, so the effect is declared there where every value it reads is in scope.
 */
const PENDING_DIALOG_ANCHOR = /\n([ \t]*)const pendingPromptDialog = [^;]+;\n/;

/** The coordinated startup effect runs `run()` once; its completion is the resumed session load. */
const STARTUP_RUN_CALL = "void run();";

/**
 * The effect body. It is a function rather than a string so `--self-test` can run the exact
 * code that will be injected -- the same reason the footer patch compiles its function.
 *
 * `since` is captured when the effect runs, which is when the active state changes: the
 * host's full quiet period starts at the end of a turn, not at the start of the next check.
 *
 * Three flags, because they answer three questions. `busy` includes background processes, so
 * the host does not idle-pause a sandbox whose dev server is serving. `turnBusy` excludes them,
 * because the prompt is still free while a background process runs and a replay prompt waiting
 * for `busy` to clear would never arrive. `promptReady` means the resumed session is loaded and
 * the prompt input itself is the active surface, so a queued `/continue` or restored-popup
 * answer is not typed into a session picker, a native prompt, or a half-loaded TUI.
 */
const ACTIVITY_EFFECT = (busy, turnBusy, promptReady, activeStatus, subagentsActive, contextTokens) => {
  const dir = process.env.DEEPSAND_ACTIVITY_DIR || "/deepsand/ipc/requests/activity";
  const file = __deepsandActivityJoin(dir, "agent.json");
  const since = Date.now();
  const report = () => {
    try {
      __deepsandActivityMkdir(dir, { recursive: true });
      const staging = file + ".partial";
      __deepsandActivityWrite(
        staging,
        JSON.stringify({
          v: 1,
          busy,
          turnBusy,
          promptReady,
          activeStatus: activeStatus ?? null,
          subagentsActive,
          contextTokens,
          sinceMs: since,
          atMs: Date.now(),
          pid: process.pid,
        }),
      );
      __deepsandActivityRename(staging, file);
    } catch {
      // A hint that cannot be written is not a reason to break the prompt.
    }
  };
  report();
  const timer = setInterval(report, 15000);
  return () => clearInterval(timer);
};

const ACTIVITY_IMPORTS = `/* ${IMPORT_MARKER} */
import { mkdirSync as __deepsandActivityMkdir, writeFileSync as __deepsandActivityWrite, renameSync as __deepsandActivityRename } from "node:fs";
import { join as __deepsandActivityJoin } from "node:path";`;

function fail(message) {
  console.error(`deepsand: patch-deepcode-activity: ${message}`);
  process.exit(1);
}

function refuse(message) {
  throw new Error(message);
}

function defaultCliJs() {
  if (process.env.DEEPCODE_CLI_JS) return process.env.DEEPCODE_CLI_JS;
  const fixed = "/usr/local/lib/node_modules/@vegamo/deepcode-cli/cli.js";
  try {
    if (statSync(fixed).isFile()) return fixed;
  } catch {}
  try {
    const root = execFileSync("npm", ["root", "-g"], { encoding: "utf8" }).trim();
    return join(root, "@vegamo", "deepcode-cli", "cli.js");
  } catch {
    return fixed;
  }
}

/**
 * Every JavaScript file the CLI's entry point can load, transitively. The package ships stale
 * chunks nothing imports; following the entry point's own relative imports patches what can
 * actually run.
 */
function bundleFiles(entry) {
  const queue = [resolve(entry)];
  const seen = new Set();
  const files = [];
  while (queue.length > 0) {
    const file = queue.shift();
    if (seen.has(file)) continue;
    seen.add(file);
    let source;
    try {
      source = readFileSync(file, "utf8");
    } catch {
      continue;
    }
    files.push({ file, source });
    for (const match of source.matchAll(/["'`](\.{1,2}\/[^"'`\n]+?\.(?:mjs|cjs|js))["'`]/g)) {
      queue.push(resolve(dirname(file), match[1]));
    }
  }
  return files;
}

function carrying(entry) {
  const files = bundleFiles(entry).filter(({ source }) =>
    source.includes("const [runningProcesses, setRunningProcesses]"),
  );
  if (files.length === 0) {
    refuse("could not find the App component's runningProcesses state; the bundle shape changed");
  }
  return files;
}

function insertImports(source) {
  const firstImport = source.indexOf("\nimport ");
  const at = firstImport >= 0 ? firstImport + 1 : source.startsWith("#!") ? source.indexOf("\n") + 1 : 0;
  return source.slice(0, at) + ACTIVITY_IMPORTS + "\n" + source.slice(at);
}

function stateDeclaration(importName) {
  return `  /* ${STATE_MARKER}. The activity report can only say promptReady once the resumed session has finished loading. */
  const [__deepsandStartupReady, __deepsandSetStartupReady] = (0, ${importName}.useState)(false);`;
}

function readinessExpression(hasMissingWorktree) {
  return [
    'mode !== "Raw scrollback mode"',
    'view === "chat"',
    // 0.8.0 keeps a conversation whose worktree disappeared read-only; a replay prompt
    // would have nowhere to run.
    ...(hasMissingWorktree ? ["!missingWorktree"] : []),
    "!showProcessStdout",
    // `busy` includes background processes and a running turn; the host checks `turnBusy`
    // separately, so a dev server must not make the prompt look unavailable.
    "!isExiting",
    "!externalEditorRunning",
    "!editingQueue",
    "!pendingPermissionReply",
    "!pendingPlanImplementation",
    "!(shouldShowQuestionPrompt && pendingQuestion)",
    '!(activeStatus === "ask_permission" && activeAskPermissions && activeAskPermissions.length > 0)',
    // DeepCode keeps the main session at `waiting_for_agent` while background subtasks run
    // or their results are waiting to be consumed. A replay/task prompt must wait for the
    // whole agent tree, not just the main turn.
    'activeStatus !== "waiting_for_agent"',
    "__deepsandSubagentsActive === 0",
    "__deepsandStartupReady",
    "((!resumeSessionId && !forkSessionId) || Boolean(activeSessionId))",
  ].join(" && ");
}

function effectCall(importName, hasMissingWorktree) {
  const dependencies = [
    "busy",
    "compacting",
    "runningProcesses",
    "mode",
    "view",
    ...(hasMissingWorktree ? ["missingWorktree"] : []),
    "showProcessStdout",
    "isExiting",
    "externalEditorRunning",
    "editingQueue",
    "pendingPermissionReply",
    "pendingPlanImplementation",
    "shouldShowQuestionPrompt",
    "pendingQuestion",
    "activeStatus",
    "activeAskPermissions",
    "__deepsandStartupReady",
    "activeSessionId",
    "sessions",
    "rootId",
  ];
  return `  /* ${EFFECT_MARKER}. The host pauses a sandbox after five quiet minutes, waits for
     promptReady before submitting a queued replay or /continue, and holds task prompts until
     the whole agent tree (including background subagents) is idle. */
  (0, ${importName}.useEffect)(() => {
    const __deepsandSessions = Array.isArray(sessions) ? sessions : [];
    const __deepsandActiveSession = __deepsandSessions.find((entry) => entry.id === activeSessionId);
    const __deepsandSubagentsActive = __deepsandSessions.filter((entry) =>
      entry &&
      entry.subagent &&
      entry.id !== activeSessionId &&
      (entry.subagent.rootSessionId ?? entry.id) === rootId &&
      ["pending", "processing", "ask_permission", "waiting_for_user"].includes(entry.status)
    ).length;
    const __deepsandContextTokens = Number(__deepsandActiveSession?.activeTokens ?? 0) || 0;
    return (${ACTIVITY_EFFECT.toString()})(
      busy || compacting || Boolean(runningProcesses && runningProcesses.size > 0) || __deepsandSubagentsActive > 0,
      busy || compacting || __deepsandSubagentsActive > 0,
      ${readinessExpression(hasMissingWorktree)},
      activeStatus,
      __deepsandSubagentsActive,
      __deepsandContextTokens
    );
  }, [${dependencies.join(", ")}]);
`;
}

function startupGate(statement) {
  return `${statement.replace(
    STARTUP_RUN_CALL,
    "void run().finally(() => __deepsandSetStartupReady(true));",
  )} /* ${STARTUP_MARKER} */`;
}

function syntaxCheck(source, file) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-activity-syntax-"));
  const target = join(dir, "chunk.mjs");
  try {
    __deepsandActivityWrite(target, source);
    execFileSync(process.execPath, ["--check", target], { stdio: "pipe" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function writeAtomically(file, contents) {
  const mode = statSync(file).mode;
  const staging = `${file}.deepsand-activity`;
  __deepsandActivityWrite(staging, contents);
  try {
    chmodSync(staging, mode);
  } catch {}
  __deepsandActivityRename(staging, file);
}

function countOf(source, needle) {
  return source.split(needle).length - 1;
}

function countAnchors(source) {
  return {
    busy: [...source.matchAll(new RegExp(BUSY_ANCHOR.source, "g"))],
    startup: countOf(source, STARTUP_RUN_CALL),
    dialog: [...source.matchAll(new RegExp(PENDING_DIALOG_ANCHOR.source, "g"))],
  };
}

function requireSingleAnchor(source, file) {
  const anchors = countAnchors(source);
  if (anchors.busy.length !== 1) {
    refuse(`${file}: expected one runningProcesses state declaration, found ${anchors.busy.length}`);
  }
  if (anchors.startup !== 1) {
    refuse(`${file}: expected one startup run() call, found ${anchors.startup}`);
  }
  if (anchors.dialog.length !== 1) {
    refuse(`${file}: expected one pendingPromptDialog declaration, found ${anchors.dialog.length}`);
  }
  return anchors.busy[0][1];
}

/** Patch one bundle. Returns true when it changed, false when it was already patched. */
function applyFile(file) {
  const source = readFileSync(file, "utf8");
  const hasEffect = source.includes(EFFECT_MARKER);
  const hasImports = source.includes(IMPORT_MARKER);
  const hasState = source.includes(STATE_MARKER);
  const hasStartup = source.includes(STARTUP_MARKER);
  if (hasEffect || hasImports || hasState || hasStartup) {
    if (!(hasEffect && hasImports && hasState && hasStartup)) {
      refuse(`${file}: the activity patch is only half present; refusing to guess`);
    }
    if (!(source.includes("activeStatus") && source.includes("subagentsActive") && source.includes("contextTokens"))) {
      refuse(`${file}: the activity patch predates subagent tracking; rebuild the image rather than patching over it`);
    }
    return false;
  }

  const importName = requireSingleAnchor(source, file);
  const hasMissingWorktree = source.includes("const missingWorktree =");
  let patched = source.replace(BUSY_ANCHOR, (line) => `${line}\n${stateDeclaration(importName)}`);
  patched = patched.replace(STARTUP_RUN_CALL, (statement) => startupGate(statement));
  patched = patched.replace(
    PENDING_DIALOG_ANCHOR,
    (line) => `${line}${effectCall(importName, hasMissingWorktree)}`,
  );
  const withImports = insertImports(patched);
  syntaxCheck(withImports, file);
  writeAtomically(file, withImports);
  return true;
}

/** Verify one bundle carries the complete patch. */
function checkFile(file) {
  const source = readFileSync(file, "utf8");
  if (!source.includes(EFFECT_MARKER)) {
    refuse(`${file}: the activity effect is not there`);
  }
  if (!source.includes(IMPORT_MARKER)) {
    refuse(`${file}: the activity imports are not there`);
  }
  if (!source.includes(STATE_MARKER)) {
    refuse(`${file}: the startup readiness state is not there`);
  }
  if (!source.includes(STARTUP_MARKER)) {
    refuse(`${file}: the startup readiness gate is not there`);
  }
  if (!(source.includes("activeStatus") && source.includes("subagentsActive") && source.includes("contextTokens"))) {
    refuse(`${file}: the activity report does not carry promptReady and subagent tracking`);
  }
  if (!source.includes("__deepsandSubagentsActive")) {
    refuse(`${file}: the activity effect does not count active subagents`);
  }
  const hasMissingWorktree = source.includes("const missingWorktree =");
  if (hasMissingWorktree) {
    if (!source.includes("!missingWorktree")) {
      refuse(`${file}: promptReady does not wait for a missing worktree to clear`);
    }
    if (!source.includes("view, missingWorktree, showProcessStdout")) {
      refuse(`${file}: the activity effect does not watch missingWorktree`);
    }
  } else if (source.includes("!missingWorktree")) {
    refuse(`${file}: the activity effect references missingWorktree, which this bundle does not have`);
  }
  const anchors = countAnchors(source);
  if (anchors.busy.length !== 1) {
    refuse(`${file}: expected one runningProcesses state declaration, found ${anchors.busy.length}`);
  }
  if (anchors.dialog.length !== 1) {
    refuse(`${file}: expected one pendingPromptDialog declaration, found ${anchors.dialog.length}`);
  }
  const gated = countOf(source, "void run().finally(() => __deepsandSetStartupReady(true));");
  if (gated !== 1) {
    refuse(`${file}: expected one gated startup run() call, found ${gated}`);
  }
  if (countOf(source, STARTUP_RUN_CALL) !== 0) {
    refuse(`${file}: an un-gated startup run() call survived the patch`);
  }
  if (countOf(source, "__deepsandSetStartupReady(true)") !== 1) {
    refuse(`${file}: the startup readiness gate is not unique`);
  }
  syntaxCheck(source, file);
}

function argumentValue(flag) {
  const index = process.argv.indexOf(flag);
  if (index < 0) return null;
  const value = process.argv[index + 1];
  return value && !value.startsWith("--") ? value : null;
}

function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-activity-test-"));
  const previous = process.env.DEEPSAND_ACTIVITY_DIR;
  process.env.DEEPSAND_ACTIVITY_DIR = dir;
  try {
    const idle = ACTIVITY_EFFECT(false, false, true, "completed", 0, 1200);
    const file = join(dir, "agent.json");
    let report = JSON.parse(readFileSync(file, "utf8"));
    if (report.busy !== false) refuse("an idle effect did not report idle");
    if (report.turnBusy !== false) refuse("an idle effect did not report no turn");
    if (report.promptReady !== true) refuse("a ready idle prompt did not report promptReady");
    if (report.activeStatus !== "completed") refuse("the active session status was not reported");
    if (report.subagentsActive !== 0) refuse("an idle session was reported with active subagents");
    if (report.contextTokens !== 1200) refuse("the active context token count was not reported");
    if (!Number.isInteger(report.sinceMs) || !Number.isInteger(report.atMs)) {
      refuse("the report is missing its clocks");
    }
    if (report.sinceMs > report.atMs) refuse("the state began after the report was written");
    idle();

    const loading = ACTIVITY_EFFECT(false, false, false, "pending", 0, 1200);
    const loadingReport = JSON.parse(readFileSync(file, "utf8"));
    if (loadingReport.promptReady !== false) {
      refuse("a resumed session that has not loaded was reported as ready");
    }
    loading();

    const background = ACTIVITY_EFFECT(true, false, false, "processing", 0, 1200);
    const backgroundReport = JSON.parse(readFileSync(file, "utf8"));
    if (backgroundReport.busy !== true) refuse("a background process did not keep the sandbox busy");
    if (backgroundReport.turnBusy !== false) {
      refuse("a background process was mistaken for an agent turn");
    }
    if (backgroundReport.promptReady !== false) {
      refuse("a busy prompt was reported as ready for a replay");
    }
    background();

    const busy = ACTIVITY_EFFECT(true, true, false, "processing", 0, 1200);
    const busyReport = JSON.parse(readFileSync(file, "utf8"));
    if (busyReport.busy !== true) refuse("a busy effect did not report busy");
    if (busyReport.turnBusy !== true) refuse("a running turn did not report turnBusy");
    busy();

    const waitingForAgent = ACTIVITY_EFFECT(true, true, false, "waiting_for_agent", 2, 3400);
    const waitingReport = JSON.parse(readFileSync(file, "utf8"));
    if (waitingReport.busy !== true || waitingReport.turnBusy !== true) {
      refuse("active subagents did not keep the session busy");
    }
    if (waitingReport.activeStatus !== "waiting_for_agent") {
      refuse("waiting_for_agent was not reported");
    }
    if (waitingReport.subagentsActive !== 2) refuse("the active subagent count was not reported");
    if (waitingReport.contextTokens !== 3400) refuse("the waiting context token count was not reported");
    waitingForAgent();

    const fixture = join(dir, "bundle.mjs");
    __deepsandActivityWrite(
      fixture,
      [
        "#!/usr/bin/env node",
        "const App = () => {",
        "  const [busy, setBusy] = (0, import_react7.useState)(false);",
        "  const [compacting, setCompacting] = (0, import_react7.useState)(false);",
        "  const [runningProcesses, setRunningProcesses] = (0, import_react7.useState)(null);",
        "  const pendingPromptDialog = !busy && !editingQueue && Boolean(",
        '    shouldShowQuestionPrompt || activeStatus === "ask_permission" || pendingPlanImplementation',
        "  );",
        "  (0, import_react7.useEffect)(() => {",
        "    async function run() {}",
        '    __name(run, "run");',
        "    void run();",
        "  }, []);",
        "  return null;",
        "};",
        "export { App };",
        "",
      ].join("\n"),
    );
    if (!applyFile(fixture)) refuse("the fixture was not patched");
    checkFile(fixture);
    const patched = readFileSync(fixture, "utf8");
    if (!patched.includes("void run().finally(() => __deepsandSetStartupReady(true));")) {
      refuse("the startup effect was not gated on the resumed session load");
    }
    if (!patched.includes("promptReady")) refuse("the injected effect does not compute prompt readiness");
    const once = patched;
    if (applyFile(fixture)) refuse("a second apply changed the file again");
    if (readFileSync(fixture, "utf8") !== once) refuse("the second apply rewrote the fixture");

    // 0.8.0 added `missingWorktree`, where the conversation is read-only. The effect has
    // to guard on it and watch it, but only on a bundle that declares it.
    const worktree = join(dir, "worktree-bundle.mjs");
    __deepsandActivityWrite(
      worktree,
      [
        "#!/usr/bin/env node",
        "const App = () => {",
        "  const missingWorktree = Boolean(activeSessionId);",
        "  const [busy, setBusy] = (0, import_react7.useState)(false);",
        "  const [compacting, setCompacting] = (0, import_react7.useState)(false);",
        "  const [runningProcesses, setRunningProcesses] = (0, import_react7.useState)(null);",
        "  const pendingPromptDialog = !busy && !editingQueue && Boolean(",
        '    shouldShowQuestionPrompt || activeStatus === "ask_permission" || pendingPlanImplementation',
        "  );",
        "  (0, import_react7.useEffect)(() => {",
        "    async function run() {}",
        '    __name(run, "run");',
        "    void run();",
        "  }, []);",
        "  return null;",
        "};",
        "export { App };",
        "",
      ].join("\n"),
    );
    if (!applyFile(worktree)) refuse("the worktree fixture was not patched");
    checkFile(worktree);
    const worktreePatched = readFileSync(worktree, "utf8");
    if (!worktreePatched.includes("!missingWorktree")) {
      refuse("the activity effect does not wait out a missing worktree");
    }
    if (!worktreePatched.includes("view, missingWorktree, showProcessStdout")) {
      refuse("the activity effect does not watch missingWorktree");
    }

    const unknown = join(dir, "unknown.mjs");
    __deepsandActivityWrite(unknown, "const busy = false;\n");
    let refused = false;
    try {
      applyFile(unknown);
    } catch {
      refused = true;
    }
    if (!refused) refuse("an unrecognised bundle was patched anyway");
  } finally {
    if (previous === undefined) delete process.env.DEEPSAND_ACTIVITY_DIR;
    else process.env.DEEPSAND_ACTIVITY_DIR = previous;
    rmSync(dir, { recursive: true, force: true });
  }
}

const mode = process.argv[2];
if (mode === "--self-test") {
  selfTest();
  console.log("patch-deepcode-activity: self-test passed");
} else if (mode === "--apply" || mode === "--check") {
  const entry = argumentValue("--file") ?? defaultCliJs();
  if (!existsSync(entry)) fail(`the CLI entry point ${entry} does not exist`);
  const files = carrying(entry);
  let changed = 0;
  for (const { file } of files) {
    if (mode === "--apply") {
      if (applyFile(file)) {
        changed += 1;
        console.log(`patched ${file}`);
      }
    } else {
      checkFile(file);
      console.log(`checked ${file}`);
    }
  }
  if (mode === "--apply" && changed === 0) {
    console.log("patch-deepcode-activity: already patched");
  }
} else {
  fail("usage: --apply | --check | --self-test [--file /path/to/cli.js]");
}
