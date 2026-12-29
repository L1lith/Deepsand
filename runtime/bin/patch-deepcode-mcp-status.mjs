#!/usr/bin/env node
/**
 * Defer DeepCode's MCP status callback until the App's `sessionManager` exists.
 *
 * DeepCode 0.8.0 constructs `SessionManager` inside a `useMemo` and the constructor calls
 * `mcpManager.prepare(...)` synchronously. `prepare` emits a "starting" status through
 * `onMcpStatusChanged`, whose callback in `App` reads `sessionManager.getMcpStatus()` -- the
 * very variable the `useMemo` is still initializing. With any MCP server configured (Deepsand
 * always injects its bridge), that is a temporal-dead-zone ReferenceError before the first
 * frame, and the CLI exits with code 1 on every launch.
 *
 * Scheduling the status read in a microtask lets the `useMemo` return and bind
 * `sessionManager` first; the callback then reports the same status snapshot. This is an
 * exact, fail-closed patch: a bundle whose callback has another shape is refused rather than
 * shipped with a crash loop.
 *
 * Usage:
 *   node patch-deepcode-mcp-status.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-mcp-status.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-mcp-status.mjs --self-test
 */

import { execFileSync } from "node:child_process";
import {
  chmodSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { pathToFileURL } from "node:url";

const PREFIX = "deepsand: patch-deepcode-mcp-status:";
const MARKER = "deepsand: defer mcp status callback";

const CALLBACK_RE =
  /([ \t]*)onMcpStatusChanged: \/\* @__PURE__ \*\/ __name\(\(\) => \{\n[ \t]*setMcpStatuses\(sessionManager\.getMcpStatus\(\)\);\n[ \t]*\}, "onMcpStatusChanged"\),/;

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
      source.includes("onMcpStatusChanged") &&
      source.includes("setMcpStatuses(sessionManager.getMcpStatus())") &&
      source.includes("const sessionManager ="),
  );
  if (files.length === 0) {
    refuse("could not find the App's MCP status callback; the bundle shape changed");
  }
  return files;
}

function patchedCallback(indent) {
  return [
    `${indent}onMcpStatusChanged: /* @__PURE__ */ __name(() => {`,
    `${indent}  /* ${MARKER}. SessionManager's constructor emits this before the App's useMemo`,
    `${indent}     has finished assigning sessionManager; a microtask runs after that assignment. */`,
    `${indent}  queueMicrotask(() => {`,
    `${indent}    try {`,
    `${indent}      setMcpStatuses(sessionManager.getMcpStatus());`,
    `${indent}    } catch {}`,
    `${indent}  });`,
    `${indent}}, "onMcpStatusChanged"),`,
  ].join("\n");
}

function unpatchedMatches(source) {
  return [...source.matchAll(new RegExp(CALLBACK_RE.source, "g"))];
}

function verifyPatched(source, file) {
  if (!source.includes(MARKER)) {
    refuse(`${file}: the MCP status callback is not deferred`);
  }
  if (!source.includes("queueMicrotask(() =>")) {
    refuse(`${file}: the deferred MCP status callback is missing`);
  }
  if (unpatchedMatches(source).length !== 0) {
    refuse(`${file}: the synchronous MCP status callback is still present`);
  }
  if (!source.includes("setMcpStatuses(sessionManager.getMcpStatus())")) {
    refuse(`${file}: the MCP status read was lost`);
  }
}

function syntaxCheck(source) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-mcp-status-syntax-"));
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
  const staging = `${file}.deepsand-mcp-status`;
  writeFileSync(staging, contents, { mode });
  try {
    chmodSync(staging, mode);
  } catch {}
  renameSync(staging, file);
}

function applyFile(file) {
  const source = readFileSync(file, "utf8");
  if (source.includes(MARKER)) {
    verifyPatched(source, file);
    syntaxCheck(source);
    return false;
  }
  const matches = unpatchedMatches(source);
  if (matches.length !== 1) {
    refuse(
      `${file}: expected one DeepCode 0.8 MCP status callback, found ${matches.length}`,
    );
  }
  const indent = matches[0][1];
  const next = source.replace(CALLBACK_RE, () => patchedCallback(indent));
  verifyPatched(next, file);
  syntaxCheck(next);
  writeAtomically(file, next);
  return true;
}

function checkFile(file) {
  const source = readFileSync(file, "utf8");
  verifyPatched(source, file);
  syntaxCheck(source);
}

async function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-mcp-status-test-"));
  try {
    // The patched callback is exercised in the exact TDZ shape it fixes: `sessionManager` is
    // declared with `const` after the callback fires, as it is in the App's useMemo.
    const runnable = join(dir, "callback.mjs");
    const callback = patchedCallback("    ");
    const fixture = [
      "const __name = (fn) => fn;",
      "export async function run() {",
      "  let statuses = [];",
      "  function setMcpStatuses(value) { statuses = value; }",
      "  const callbacks = {",
      callback,
      "  };",
      "  callbacks.onMcpStatusChanged();",
      "  const sessionManager = { getMcpStatus: () => [{ name: 'deepsand', status: 'starting' }] };",
      "  await Promise.resolve();",
      "  await Promise.resolve();",
      "  return JSON.stringify(statuses);",
      "}",
      "",
    ].join("\n");
    writeFileSync(runnable, fixture);
    const result = execFileSync(
      process.execPath,
      [
        "--input-type=module",
        "--eval",
        `const m = await import(${JSON.stringify(pathToFileURL(runnable).href)}); process.stdout.write(await m.run());`,
      ],
      { encoding: "utf8" },
    );
    if (result !== '[{"name":"deepsand","status":"starting"}]') {
      refuse(`the deferred MCP status callback produced ${JSON.stringify(result)}`);
    }

    // Check that the unpatched shape would indeed have thrown in the same fixture.
    const broken = join(dir, "unpatched.mjs");
    writeFileSync(
      broken,
      fixture.replace(callback, [
        "    onMcpStatusChanged: /* @__PURE__ */ __name(() => {",
        "      setMcpStatuses(sessionManager.getMcpStatus());",
        '    }, "onMcpStatusChanged"),',
      ].join("\n")),
    );
    let threw = false;
    try {
      execFileSync(
        process.execPath,
        [
          "--input-type=module",
          "--eval",
          `const m = await import(${JSON.stringify(pathToFileURL(broken).href)}); await m.run();`,
        ],
        { stdio: "pipe" },
      );
    } catch {
      threw = true;
    }
    if (!threw) refuse("the unpatched fixture did not reproduce the before-initialization crash");

    // Apply twice (idempotent) and refuse an unknown bundle shape.
    const bundle = join(dir, "bundle.js");
    writeFileSync(
      bundle,
      [
        "const sessionManager = null;",
        "const callbacks = {",
        "      onMcpStatusChanged: /* @__PURE__ */ __name(() => {",
        "        setMcpStatuses(sessionManager.getMcpStatus());",
        '      }, "onMcpStatusChanged"),',
        "};",
      ].join("\n"),
    );
    if (!applyFile(bundle)) refuse("first apply reported no change");
    const once = readFileSync(bundle, "utf8");
    if (applyFile(bundle)) refuse("second apply changed the file again");
    if (readFileSync(bundle, "utf8") !== once) refuse("second apply altered the bytes");
    if (!once.includes(MARKER)) refuse("the applied file does not carry the patch marker");

    const unknown = join(dir, "unknown.js");
    writeFileSync(
      unknown,
      "const callbacks = { onMcpStatusChanged: /* @__PURE__ */ __name(() => { somethingElse(); }, \"onMcpStatusChanged\") };\n",
    );
    let refused = false;
    try {
      applyFile(unknown);
    } catch {
      refused = true;
    }
    if (!refused) refuse("an unrecognised MCP status callback was accepted");

    console.log("patch-deepcode-mcp-status: self-test passed");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const args = process.argv.slice(2);
try {
  if (args.includes("--self-test")) {
    await selfTest();
  } else {
    const mode = args.includes("--apply")
      ? "apply"
      : args.includes("--check")
        ? "check"
        : null;
    if (!mode) {
      fail("usage: patch-deepcode-mcp-status.mjs --apply|--check [--file <cli.js>] | --self-test");
    }
    const fileIndex = args.indexOf("--file");
    const entry = fileIndex >= 0 ? args[fileIndex + 1] : defaultCliJs();
    if (!entry) fail("--file needs a path");
    const files = carrying(entry);
    if (mode === "apply") {
      let changed = 0;
      for (const { file } of files) {
        if (applyFile(file)) changed += 1;
      }
      console.log(`patched ${changed} file(s) under ${dirname(entry)}`);
    } else {
      if (files.length !== 1) {
        // A patched tree has one App chunk; checking the carrying file is the whole check.
        fail(`expected one App chunk under ${dirname(entry)}, found ${files.length}`);
      }
      checkFile(files[0].file);
      console.log(`checked ${files[0].file}`);
    }
  }
} catch (error) {
  fail(error instanceof Error ? error.message : String(error));
}
