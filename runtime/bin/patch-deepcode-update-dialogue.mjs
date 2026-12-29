#!/usr/bin/env node
/**
 * Disable DeepCode's own version upgrade dialogue and npm update check.
 *
 * The CLI is pinned in the image and updated with a Deepsand build, not from npm inside
 * the sandbox. Upstream still runs an update check on every start and, when a pending
 * version was found, renders an Ink prompt before the TUI exists. That prompt is both
 * pointless (the rootfs is read-only and the sandbox has no npm egress) and harmful:
 * Deepsand holds operator input while a replay is being prepared, so a dialog that
 * appears before `promptReady` turns startup into a frozen screen nobody can answer.
 *
 * This patch makes both halves inert:
 *
 *   * `promptForPendingUpdate` returns `{ installed: false }` immediately, so a pending
 *     `update-check.json` from an older run cannot render the dialogue or install anything.
 *   * `checkForNpmUpdate` returns immediately, so no `npm view` is spawned and no pending
 *     update is written in the first place.
 *
 * The patch is exact and fail-closed: a bundle whose functions do not have the shape this
 * recognises fails the build rather than shipping an image that can still open the dialog.
 * `--apply` is idempotent, `--check` proves both early returns are present, and
 * `--self-test` runs the patched functions compiled from the text that will be written.
 *
 * Usage:
 *   node patch-deepcode-update-dialogue.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-update-dialogue.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-update-dialogue.mjs --self-test
 */

import { execFileSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { tmpdir } from "node:os";

const PREFIX = "deepsand: patch-deepcode-update-dialogue:";
const DIALOG_MARKER = "deepsand: no DeepCode version upgrade dialogue";
const CHECK_MARKER = "deepsand: no DeepCode npm update check";

const DIALOG_SIGNATURE_RE =
  /async function promptForPendingUpdate\(([A-Za-z_$][\w$]*)\) \{\n/;
const CHECK_SIGNATURE_RE =
  /async function checkForNpmUpdate\(([A-Za-z_$][\w$]*)\) \{\n/;

function fail(message) {
  console.error(`${PREFIX} ${message}`);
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
 * Every JavaScript file the CLI's entry point can load, transitively. The package ships
 * stale chunks nothing imports; following the entry point's own relative imports patches
 * what can actually run.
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
  const files = bundleFiles(entry).filter(
    ({ source }) =>
      source.includes("async function promptForPendingUpdate(") &&
      source.includes("async function checkForNpmUpdate("),
  );
  if (files.length === 0) {
    refuse("could not find DeepCode's update-check functions; the bundle shape changed");
  }
  return files;
}

function matchesOf(source, regex) {
  return [...source.matchAll(new RegExp(regex.source, "g"))];
}

function patchedDialogHead(param) {
  return [
    `async function promptForPendingUpdate(${param}) {`,
    `  /* ${DIALOG_MARKER}. Deepsand pins the CLI in the image and updates it with a`,
    `     build; upstream's npm check cannot install anything here and its prompt runs`,
    `     before the TUI, where it blocks startup. */`,
    "  return { installed: false };",
    "",
  ].join("\n");
}

function patchedCheckHead(param) {
  return [
    `async function checkForNpmUpdate(${param}) {`,
    `  /* ${CHECK_MARKER}. No npm view, no cache file, no prompt: the pinned CLI is`,
    `     updated only with the image. */`,
    "  return;",
    "",
  ].join("\n");
}

function inspect(source) {
  const dialog = matchesOf(source, DIALOG_SIGNATURE_RE);
  const check = matchesOf(source, CHECK_SIGNATURE_RE);
  const hasDialogMarker = source.includes(DIALOG_MARKER);
  const hasCheckMarker = source.includes(CHECK_MARKER);
  return {
    dialog,
    check,
    hasDialogMarker,
    hasCheckMarker,
    any: hasDialogMarker || hasCheckMarker,
    all: hasDialogMarker && hasCheckMarker,
  };
}

function verify(source, file) {
  const state = inspect(source);
  if (state.dialog.length !== 1) {
    refuse(
      `${file}: expected one promptForPendingUpdate declaration, found ${state.dialog.length}`,
    );
  }
  if (state.check.length !== 1) {
    refuse(`${file}: expected one checkForNpmUpdate declaration, found ${state.check.length}`);
  }
  if (!state.all) {
    refuse(`${file}: the version upgrade dialogue patch is incomplete`);
  }
  const dialogParam = state.dialog[0][1];
  const checkParam = state.check[0][1];
  if (!source.includes(patchedDialogHead(dialogParam))) {
    refuse(`${file}: promptForPendingUpdate does not return before showing the dialogue`);
  }
  if (!source.includes(patchedCheckHead(checkParam))) {
    refuse(`${file}: checkForNpmUpdate does not return before asking npm`);
  }
}

function syntaxCheck(source) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-update-dialogue-"));
  const target = join(dir, "chunk.mjs");
  try {
    writeFileSync(target, source);
    execFileSync(process.execPath, ["--check", target], { stdio: "pipe" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function writeAtomically(file, contents) {
  const mode = statSync(file).mode & 0o777;
  const staging = `${file}.deepsand-update-dialogue`;
  writeFileSync(staging, contents, { mode });
  try {
    chmodSync(staging, mode);
  } catch {}
  renameSync(staging, file);
}

function apply(source, file) {
  const state = inspect(source);
  if (state.any && !state.all) {
    refuse(`${file}: the version upgrade dialogue patch is only half present; refusing to guess`);
  }
  if (state.all) {
    verify(source, file);
    return { source, changed: false };
  }
  if (state.dialog.length !== 1) {
    refuse(
      `${file}: expected one promptForPendingUpdate declaration, found ${state.dialog.length}`,
    );
  }
  if (state.check.length !== 1) {
    refuse(`${file}: expected one checkForNpmUpdate declaration, found ${state.check.length}`);
  }
  const dialogParam = state.dialog[0][1];
  const checkParam = state.check[0][1];
  const dialogUpstream = `async function promptForPendingUpdate(${dialogParam}) {\n`;
  const checkUpstream = `async function checkForNpmUpdate(${checkParam}) {\n`;
  let next = source.replace(dialogUpstream, patchedDialogHead(dialogParam));
  next = next.replace(checkUpstream, patchedCheckHead(checkParam));
  if (next === source) {
    refuse(`${file}: the update-check functions were not replaced`);
  }
  syntaxCheck(next);
  verify(next, file);
  return { source: next, changed: true };
}

function argumentValue(flag) {
  const index = process.argv.indexOf(flag);
  if (index < 0) return null;
  const value = process.argv[index + 1];
  return value && !value.startsWith("--") ? value : null;
}

function fixture() {
  return [
    "// packages/cli/src/common/update-check.ts",
    "var UPDATE_STATE_FILE = \"update-check.json\";",
    "async function promptForPendingUpdate(packageInfo2) {",
    "  const state = readUpdateState();",
    "  const pending = state.pending;",
    "  if (!pending) {",
    "    return { installed: false };",
    "  }",
    "  const choice = await promptUpdateChoice({ currentVersion: packageInfo2.version });",
    "  if (choice === \"install\") return { installed: await runNpmInstallGlobal(\"x\") };",
    "  return { installed: false };",
    "}",
    "__name(promptForPendingUpdate, \"promptForPendingUpdate\");",
    "async function checkForNpmUpdate(packageInfo2) {",
    "  if (!packageInfo2.name || !packageInfo2.version) {",
    "    return;",
    "  }",
    "  const latestVersion = await fetchLatestNpmVersion(packageInfo2.name);",
    "  writeUpdateState({ pending: { latestVersion } });",
    "}",
    "__name(checkForNpmUpdate, \"checkForNpmUpdate\");",
    "",
  ].join("\n");
}

function assert(condition, message) {
  if (!condition) throw new Error(message);
}

async function selfTest() {
  const shipped = fixture();
  assert(!inspect(shipped).any, "the fixture must start unpatched");

  let refused = false;
  try {
    verify(shipped, "fixture");
  } catch {
    refused = true;
  }
  assert(refused, "an unpatched fixture must not verify");

  const first = apply(shipped, "fixture");
  assert(first.changed, "the first apply must change the fixture");
  verify(first.source, "fixture");
  const second = apply(first.source, "fixture");
  assert(!second.changed && second.source === first.source, "a second apply must be a no-op");

  // Compile the patched functions from the text that will be written. Neither may reach
  // any of the helpers its unpatched body references -- those identifiers are undefined
  // here, so touching one would throw and fail the test.
  const api = new Function(
    "__name",
    `${first.source}\nreturn { promptForPendingUpdate, checkForNpmUpdate };`,
  )((fn) => fn);
  const result = await api.promptForPendingUpdate({
    name: "@vegamo/deepcode-cli",
    version: "0.7.2",
  });
  assert(result && result.installed === false, "the upgrade dialogue must report no install");
  await api.checkForNpmUpdate({ name: "@vegamo/deepcode-cli", version: "0.7.2" });

  for (const [label, broken] of [
    [
      "a renamed pending-update function",
      fixture().replace("function promptForPendingUpdate(", "function showPendingUpdate("),
    ],
    [
      "a renamed npm-check function",
      fixture().replace("function checkForNpmUpdate(", "function lookForNpmUpdate("),
    ],
    [
      "a half-patched bundle",
      fixture().replace(
        "async function checkForNpmUpdate(packageInfo2) {",
        `async function checkForNpmUpdate(packageInfo2) {\n  /* ${CHECK_MARKER} */`,
      ),
    ],
  ]) {
    let refusedBroken = false;
    try {
      apply(broken, label);
    } catch {
      refusedBroken = true;
    }
    assert(refusedBroken, `${label} must be refused`);
  }

  console.log(`${PREFIX} self-test passed`);
}

const args = process.argv.slice(2);
const mode = args.includes("--apply")
  ? "apply"
  : args.includes("--check")
    ? "check"
    : args.includes("--self-test")
      ? "self-test"
      : null;
if (!mode) fail("expected --apply, --check or --self-test");

if (mode === "self-test") {
  selfTest().catch((error) => fail(error.message));
} else {
  const file = argumentValue("--file") ?? defaultCliJs();
  if (!existsSync(file)) fail(`the CLI entry point ${file} does not exist`);
  let targets;
  try {
    targets = carrying(file);
  } catch (error) {
    fail(error.message);
  }
  if (mode === "check") {
    try {
      for (const { file: target, source } of targets) verify(source, target);
    } catch (error) {
      fail(error.message);
    }
    console.log(`${PREFIX} verified ${targets.length} file(s) under ${dirname(file)}`);
  } else {
    let changed = false;
    for (const target of targets) {
      let result;
      try {
        result = apply(target.source, target.file);
      } catch (error) {
        fail(`${target.file}: ${error.message}`);
      }
      if (!result.changed) continue;
      changed = true;
      writeAtomically(target.file, result.source);
      try {
        verify(readFileSync(target.file, "utf8"), target.file);
      } catch (error) {
        fail(`the patch did not survive being written back: ${error.message}`);
      }
      console.log(`${PREFIX} patched ${target.file}`);
    }
    if (!changed) {
      console.log(`${PREFIX} already applied to ${targets.length} file(s) under ${dirname(file)}`);
    }
  }
}
