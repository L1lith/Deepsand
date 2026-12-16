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
 * The report says `busy`, when that state began (`sinceMs`) and when the report was written
 * (`atMs`). A heartbeat every 15 seconds keeps `atMs` fresh; the host refuses a stale report.
 * The file lives in the already-writable request mount, under a directory rather than as a
 * request-shaped `*.json`, so the request scanner ignores it and no new mount is needed.
 *
 * This is a **hint**, not an authorisation. The sandbox can write it; it may only influence
 * whether an otherwise idle container is paused. It decides no permission, mount or network
 * rule. The host also fails closed: missing, stale, busy or unreadable is "do not pause".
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

/**
 * The App component's running-process state. Its declaration is both the anchor and proof
 * that `busy`, `compacting` and `runningProcesses` are all in scope at the insertion point.
 */
const BUSY_ANCHOR =
  /const \[runningProcesses, setRunningProcesses\] = \(0, (import_react\d+)\.useState\)\(null\);/;

/**
 * The effect body. It is a function rather than a string so `--self-test` can run the exact
 * code that will be injected -- the same reason the footer patch compiles its function.
 *
 * `since` is captured when the effect runs, which is when the active state changes: the
 * host's full quiet period starts at the end of a turn, not at the start of the next check.
 *
 * Two flags, because they answer two questions. `busy` includes background processes, so the
 * host does not idle-pause a sandbox whose dev server is serving. `turnBusy` excludes them,
 * because the prompt is still free while a background process runs and a replay prompt waiting
 * for `busy` to clear would never arrive.
 */
const ACTIVITY_EFFECT = (busy, turnBusy) => {
  const dir = process.env.DEEPSAND_ACTIVITY_DIR || "/deepsand/ipc/requests/activity";
  const file = __deepsandActivityJoin(dir, "agent.json");
  const since = Date.now();
  const report = () => {
    try {
      __deepsandActivityMkdir(dir, { recursive: true });
      const staging = file + ".partial";
      __deepsandActivityWrite(
        staging,
        JSON.stringify({ v: 1, busy, turnBusy, sinceMs: since, atMs: Date.now(), pid: process.pid }),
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

function effectCall(importName) {
  return `  /* ${EFFECT_MARKER}. The host pauses a sandbox after five quiet minutes; this is the
     signal that the prompt is waiting rather than in the middle of a silent turn. */
  (0, ${importName}.useEffect)(() => (${ACTIVITY_EFFECT.toString()})(busy || compacting || Boolean(runningProcesses && runningProcesses.size > 0), busy || compacting), [busy, compacting, runningProcesses]);`;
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

/** Patch one bundle. Returns true when it changed, false when it was already patched. */
function applyFile(file) {
  const source = readFileSync(file, "utf8");
  const hasEffect = source.includes(EFFECT_MARKER);
  const hasImports = source.includes(IMPORT_MARKER);
  if (hasEffect || hasImports) {
    if (!hasEffect || !hasImports) {
      refuse(`${file}: the activity patch is only half present; refusing to guess`);
    }
    if (!source.includes("busy, turnBusy, sinceMs")) {
      refuse(`${file}: the activity patch predates turnBusy; rebuild the image rather than patching over it`);
    }
    return false;
  }

  const matches = [...source.matchAll(new RegExp(BUSY_ANCHOR.source, "g"))];
  if (matches.length !== 1) {
    refuse(`${file}: expected one runningProcesses state declaration, found ${matches.length}`);
  }
  const importName = matches[0][1];
  const patched = source.replace(BUSY_ANCHOR, (line) => `${line}\n${effectCall(importName)}`);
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
  if (!source.includes("busy, turnBusy, sinceMs")) {
    refuse(`${file}: the activity report does not carry turnBusy`);
  }
  const matches = [...source.matchAll(new RegExp(BUSY_ANCHOR.source, "g"))];
  if (matches.length !== 1) {
    refuse(`${file}: the runningProcesses anchor is missing or repeated`);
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
    const idle = ACTIVITY_EFFECT(false, false);
    const file = join(dir, "agent.json");
    let report = JSON.parse(readFileSync(file, "utf8"));
    if (report.busy !== false) refuse("an idle effect did not report idle");
    if (report.turnBusy !== false) refuse("an idle effect did not report no turn");
    if (!Number.isInteger(report.sinceMs) || !Number.isInteger(report.atMs)) {
      refuse("the report is missing its clocks");
    }
    if (report.sinceMs > report.atMs) refuse("the state began after the report was written");
    idle();

    const background = ACTIVITY_EFFECT(true, false);
    const backgroundReport = JSON.parse(readFileSync(file, "utf8"));
    if (backgroundReport.busy !== true) refuse("a background process did not keep the sandbox busy");
    if (backgroundReport.turnBusy !== false) {
      refuse("a background process was mistaken for an agent turn");
    }
    background();

    const busy = ACTIVITY_EFFECT(true, true);
    const busyReport = JSON.parse(readFileSync(file, "utf8"));
    if (busyReport.busy !== true) refuse("a busy effect did not report busy");
    if (busyReport.turnBusy !== true) refuse("a running turn did not report turnBusy");
    busy();

    const fixture = join(dir, "bundle.mjs");
    __deepsandActivityWrite(
      fixture,
      [
        "#!/usr/bin/env node",
        "const App = () => {",
        "  const [busy, setBusy] = (0, import_react7.useState)(false);",
        "  const [compacting, setCompacting] = (0, import_react7.useState)(false);",
        "  const [runningProcesses, setRunningProcesses] = (0, import_react7.useState)(null);",
        "  return null;",
        "};",
        "export { App };",
        "",
      ].join("\n"),
    );
    if (!applyFile(fixture)) refuse("the fixture was not patched");
    checkFile(fixture);
    const once = readFileSync(fixture, "utf8");
    if (applyFile(fixture)) refuse("a second apply changed the file again");
    if (readFileSync(fixture, "utf8") !== once) refuse("the second apply rewrote the fixture");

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
