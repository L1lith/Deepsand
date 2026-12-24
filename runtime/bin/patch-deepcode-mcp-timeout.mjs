#!/usr/bin/env node
/**
 * Let the operator-facing MCP tools wait for a human without DeepCode's 60 s cap.
 *
 * DeepCode arms a `setTimeout` for every MCP `tools/call` (`MCP_CALL_TOOL_TIMEOUT_MS`
 * in `packages/core/src/mcp/mcp-manager.ts`). That is the right default for a tool
 * that should answer promptly, but the five prompt tools ask a person to read a
 * dialog, think, and answer. Returning PENDING at 45 s works, but it costs the model
 * a second turn and races the answer whenever the sandbox has been frozen while the
 * operator looked at the popup.
 *
 * This patch changes three things, narrowly:
 *
 *   * `executeMcpTool` gives the Deepsand prompt tools `timeoutMs = 0`; every other
 *     MCP tool keeps `MCP_CALL_TOOL_TIMEOUT_MS`.
 *   * `sendRequest` treats `0` as "no timer". The call stays pending until the bridge
 *     answers, the turn is cancelled, or the process ends.
 *   * `getTrailingPendingToolCallMessage` does not re-queue a Deepsand prompt tool call
 *     left pending in a resumed session. The request became a restored popup and its
 *     answer is collected with `deepsand_check_request`; executing the old call again
 *     would simply reopen the same dialog. It is treated as an interrupted tool call,
 *     which the OpenAI converter already renders as a synthetic tool result.
 *
 * The bridge has the matching half: with `DEEPSAND_WAIT_MS=0` it waits for the
 * answer, and a `notifications/cancelled` withdraws the request. Both halves are
 * required; changing only this one leaves PENDING at 45 s, and changing only the
 * bridge leaves DeepCode's 60 s timer in place.
 *
 * The patch is exact rather than clever, and fail-closed: a bundle whose shapes this
 * does not recognise fails the build rather than shipping a session that silently
 * falls back to PENDING. Run `--check` after `--apply`; the Dockerfile does both, and
 * `--self-test` too.
 *
 * Usage:
 *   node patch-deepcode-mcp-timeout.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-mcp-timeout.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-mcp-timeout.mjs --self-test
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

const HELPER_MARKER = "deepsand: prompt tools wait for the operator";
const CALL_MARKER = "deepsand: prompt tool timeout";
const TIMER_MARKER = "deepsand: no MCP timer for a prompt tool";
const RESUME_MARKER = "deepsand: do not replay a prompt tool on resume";

const PROMPT_TOOL_NAMES = [
  "deepsand_present_html",
  "deepsand_show_image",
  "deepsand_request_directory_access",
  "deepsand_request_network_access",
  "deepsand_request_packages",
  "deepsand_request_resource",
  "deepsand_request_secret",
  "deepsand_request_tool",
];

const PROMPT_TOOL_PREFIX = "mcp__deepsand__";

const PROMPT_HELPER = [
  `/* ${HELPER_MARKER}. Only the bridge's prompt tools may wait without a timer; every`,
  `   other MCP call keeps DeepCode's 60 s budget. */`,
  `var DEEPSAND_PROMPT_TOOL_NAMES = /* @__PURE__ */ new Set([`,
  ...PROMPT_TOOL_NAMES.map((name) => `  ${JSON.stringify(name)},`),
  `]);`,
  `function deepsandIsPromptTool(name) {`,
  `  return name.startsWith(${JSON.stringify(PROMPT_TOOL_PREFIX)}) &&`,
  `    DEEPSAND_PROMPT_TOOL_NAMES.has(name.slice(${JSON.stringify(PROMPT_TOOL_PREFIX)}.length));`,
  `}`,
].join("\n");

const UPSTREAM_CONST_RE = /(?:var|const|let) MCP_CALL_TOOL_TIMEOUT_MS = (?:6e4|60_000);/;

const UPSTREAM_CALL =
  "      const result = await tool.client.callTool(tool.originalName, args, timeoutMs, signal);";
const PATCHED_CALL = [
  `      /* ${CALL_MARKER}: a prompt tool is a conversation, not a request that has`,
  `         already timed out. Every other MCP tool keeps the normal budget. */`,
  "      const promptTimeoutMs = deepsandIsPromptTool(name) ? 0 : timeoutMs;",
  "      const result = await tool.client.callTool(tool.originalName, args, promptTimeoutMs, signal);",
].join("\n");

const UPSTREAM_TIMER = [
  "      const timer = setTimeout(() => {",
  "        this.pendingRequests.get(id)?.reject(",
  "          this.withStderr(",
  '            `Timed out after ${timeoutMs}ms waiting for MCP server "${this.serverName}" to respond to ${method}`',
  "          )",
  "        );",
  "      }, timeoutMs);",
].join("\n");

const PATCHED_TIMER = [
  `      /* ${TIMER_MARKER}. 0 means the prompt tool is waiting for a person, so there`,
  `         is no deadline to race the answer. */`,
  "      const timer =",
  "        timeoutMs > 0",
  "          ? setTimeout(() => {",
  "              this.pendingRequests.get(id)?.reject(",
  "                this.withStderr(",
  '                  `Timed out after ${timeoutMs}ms waiting for MCP server "${this.serverName}" to respond to ${method}`',
  "                )",
  "              );",
  "            }, timeoutMs)",
  "          : null;",
].join("\n");

const UPSTREAM_PENDING = [
  "  getTrailingPendingToolCallMessage(messages) {",
  "    const batch = getCurrentToolCallBatch(messages);",
  "    return batch.message && batch.pending.length ? { message: batch.message, toolCalls: batch.pending } : { message: null, toolCalls: [] };",
  "  }",
].join("\n");

const PATCHED_PENDING = [
  "  getTrailingPendingToolCallMessage(messages) {",
  "    const batch = getCurrentToolCallBatch(messages);",
  `    /* ${RESUME_MARKER}: a prompt tool left pending when the previous process ended already`,
  "       became a restored popup. Running it again would reopen the same dialog -- the saved",
  "       response and the replay prompt carry the answer instead. */",
  "    const pending = batch.pending.filter((call) => {",
  '      const fn = call && typeof call === "object" ? call.function : null;',
  '      const name = fn && typeof fn.name === "string" ? fn.name : "";',
  "      return !deepsandIsPromptTool(name);",
  "    });",
  "    return batch.message && pending.length ? { message: batch.message, toolCalls: pending } : { message: null, toolCalls: [] };",
  "  }",
].join("\n");

function fail(message) {
  console.error(`deepsand: patch-deepcode-mcp-timeout: ${message}`);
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
 * Every JavaScript file the CLI's entry point can load, transitively. The package
 * ships stale chunks nothing imports; following the entry point's own relative imports
 * patches what can actually run.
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
      source.includes("MCP_CALL_TOOL_TIMEOUT_MS") && source.includes("executeMcpTool"),
  );
  if (files.length === 0) {
    refuse("could not find the MCP manager; the bundle shape changed");
  }
  return files;
}

function occurrences(source, needle) {
  if (!needle) return 0;
  return source.split(needle).length - 1;
}

function constMatch(source) {
  const matches = [...source.matchAll(new RegExp(UPSTREAM_CONST_RE.source, "g"))];
  if (matches.length !== 1) {
    refuse(`expected one MCP_CALL_TOOL_TIMEOUT_MS declaration, found ${matches.length}`);
  }
  return matches[0][0];
}

function inspect(source) {
  const hasHelper = source.includes(HELPER_MARKER);
  const hasCall = source.includes(CALL_MARKER);
  const hasTimer = source.includes(TIMER_MARKER);
  const hasResume = source.includes(RESUME_MARKER);
  return {
    hasHelper,
    hasCall,
    hasTimer,
    hasResume,
    any: hasHelper || hasCall || hasTimer || hasResume,
    all: hasHelper && hasCall && hasTimer && hasResume,
  };
}

function syntaxCheck(source, file) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-mcp-syntax-"));
  const target = join(dir, "chunk.mjs");
  try {
    writeFileSync(target, source);
    execFileSync(process.execPath, ["--check", target], { stdio: "pipe" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function writeAtomically(file, contents) {
  const mode = statSync(file).mode;
  const staging = `${file}.deepsand-mcp-timeout`;
  writeFileSync(staging, contents);
  try {
    chmodSync(staging, mode);
  } catch {}
  renameSync(staging, file);
}

function apply(source) {
  const state = inspect(source);
  if (state.any && !state.all) {
    refuse("the MCP timeout patch is only half present; refusing to guess");
  }
  if (state.all) return { source, changed: false };

  const declaration = constMatch(source);
  if (occurrences(source, UPSTREAM_CALL) !== 1) {
    refuse(`expected one MCP callTool call, found ${occurrences(source, UPSTREAM_CALL)}`);
  }
  if (occurrences(source, UPSTREAM_TIMER) !== 1) {
    refuse(`expected one MCP request timer, found ${occurrences(source, UPSTREAM_TIMER)}`);
  }
  if (occurrences(source, UPSTREAM_PENDING) !== 1) {
    refuse(
      `expected one getTrailingPendingToolCallMessage method, found ${occurrences(source, UPSTREAM_PENDING)}`,
    );
  }

  let next = source.replace(declaration, `${declaration}\n${PROMPT_HELPER}`);
  next = next.replace(UPSTREAM_CALL, PATCHED_CALL);
  next = next.replace(UPSTREAM_TIMER, PATCHED_TIMER);
  next = next.replace(UPSTREAM_PENDING, PATCHED_PENDING);
  syntaxCheck(next, "MCP manager");
  return { source: next, changed: true };
}

function verify(source, file) {
  const state = inspect(source);
  if (!state.all) {
    refuse(`${file}: the MCP prompt timeout patch is incomplete`);
  }
  if (!source.includes("promptTimeoutMs = deepsandIsPromptTool(name) ? 0 : timeoutMs")) {
    refuse(`${file}: prompt tools are not exempted from the call budget`);
  }
  if (!source.includes("timeoutMs > 0")) {
    refuse(`${file}: sendRequest still arms a timer for every call`);
  }
  if (source.includes(UPSTREAM_CALL) || source.includes(UPSTREAM_TIMER)) {
    refuse(`${file}: an upstream timeout path survived the patch`);
  }
  if (source.includes(UPSTREAM_PENDING)) {
    refuse(`${file}: pending prompt tools are still re-executed on resume`);
  }
  if (!source.includes("return !deepsandIsPromptTool(name);")) {
    refuse(`${file}: the pending-tool filter is missing`);
  }
}

function argumentValue(flag) {
  const index = process.argv.indexOf(flag);
  if (index < 0) return null;
  const value = process.argv[index + 1];
  return value && !value.startsWith("--") ? value : null;
}

function fixture() {
  return [
    "var MCP_CALL_TOOL_TIMEOUT_MS = 6e4;",
    "class McpManager {",
    "  async executeMcpTool(name, args, timeoutMs = MCP_CALL_TOOL_TIMEOUT_MS, signal) {",
    "    signal?.throwIfAborted();",
    "    const tool = this.tools.find((t) => t.namespacedName === name);",
    "    if (!tool) {",
    "      return { ok: false, name, error: `Unknown MCP tool: ${name}` };",
    "    }",
    "    try {",
    UPSTREAM_CALL,
    "      const text = result.content.filter((c) => c.type === \"text\" && c.text).map((c) => c.text).join(\"\\n\");",
    "      return { ok: !result.isError, name, output: text };",
    "    } catch (err) {",
    "      return { ok: false, name, error: String(err) };",
    "    }",
    "  }",
    "}",
    "class McpClient {",
    "  sendRequest(method, params, timeoutMs = 3e4, signal) {",
    "    return new Promise((resolve, reject) => {",
    "      const id = this.nextId++;",
    "      const cleanup = () => {",
    "        this.pendingRequests.delete(id);",
    "        clearTimeout(timer);",
    "      };",
    UPSTREAM_TIMER,
    "      this.pendingRequests.set(id, { resolve, reject });",
    "    });",
    "  }",
    "}",
    "class OpenAIMessageConverter {",
    UPSTREAM_PENDING,
    "}",
  ].join("\n");
}

function assert(condition, message) {
  if (!condition) throw new Error(message);
}

function selfTest() {
  const shipped = fixture();
  assert(inspect(shipped).any === false, "the fixture must start unpatched");

  let refused = false;
  try {
    verify(shipped, "fixture");
  } catch {
    refused = true;
  }
  assert(refused, "an unpatched fixture must not verify");

  const first = apply(shipped);
  assert(first.changed, "the first apply must change the fixture");
  verify(first.source, "fixture");
  const second = apply(first.source);
  assert(!second.changed && second.source === first.source, "a second apply must be a no-op");

  const helper = new Function(`${PROMPT_HELPER}\nreturn deepsandIsPromptTool;`)();
  for (const name of [
    "mcp__deepsand__deepsand_present_html",
    "mcp__deepsand__deepsand_show_image",
    "mcp__deepsand__deepsand_request_directory_access",
    "mcp__deepsand__deepsand_request_secret",
  ]) {
    assert(helper(name), `${name} must be treated as a prompt tool`);
  }
  for (const name of [
    "mcp__deepsand__deepsand_check_request",
    "mcp__deepsand__deepsand_sandbox_info",
    "mcp__other__deepsand_present_html",
    "mcp__deepsand__deepsand_request_unknown",
  ]) {
    assert(!helper(name), `${name} must keep the normal MCP budget`);
  }

  // Resuming a session must not re-execute a pending prompt tool call: that is what
  // reopened the restored popup after the operator had already answered it.
  const converter = new Function(
    "getCurrentToolCallBatch",
    "deepsandIsPromptTool",
    `return { ${PATCHED_PENDING} };`,
  )(
    () => ({
      message: { id: "assistant" },
      pending: [
        { id: "call_prompt", function: { name: "mcp__deepsand__deepsand_present_html" } },
        { id: "call_other", function: { name: "mcp__deepsand__deepsand_check_request" } },
      ],
    }),
    helper,
  );
  const pendingOnlyPrompt = new Function(
    "getCurrentToolCallBatch",
    "deepsandIsPromptTool",
    `return { ${PATCHED_PENDING} };`,
  )(
    () => ({
      message: { id: "assistant" },
      pending: [
        { id: "call_prompt", function: { name: "mcp__deepsand__deepsand_request_resource" } },
      ],
    }),
    helper,
  );
  const kept = converter.getTrailingPendingToolCallMessage([]);
  assert(
    kept.toolCalls.length === 1 && kept.toolCalls[0].id === "call_other",
    "only the non-prompt pending tool call may be re-executed",
  );
  const none = pendingOnlyPrompt.getTrailingPendingToolCallMessage([]);
  assert(
    none.toolCalls.length === 0 && none.message === null,
    "a pending prompt tool call is treated as interrupted, not re-run",
  );

  // A bundle whose call, timer or pending-tool shape has changed is one nobody has checked.
  for (const [label, broken] of [
    ["an unknown executeMcpTool call", fixture().replace("timeoutMs, signal)", "timeoutMs, hook)")],
    ["an unknown request timer", fixture().replace("}, timeoutMs);", "}, timeoutMs + 1);")],
    [
      "an unknown pending-tool method",
      fixture().replace(
        "return batch.message && batch.pending.length ? { message: batch.message, toolCalls: batch.pending } : { message: null, toolCalls: [] };",
        "return { message: batch.message, toolCalls: batch.pending };",
      ),
    ],
    ["a half-patched bundle", fixture().replace("var MCP_CALL_TOOL_TIMEOUT_MS = 6e4;", `${HELPER_MARKER}\nvar MCP_CALL_TOOL_TIMEOUT_MS = 6e4;`)],
  ]) {
    let brokenRefused = false;
    try {
      apply(broken);
    } catch {
      brokenRefused = true;
    }
    assert(brokenRefused, `${label} must be refused`);
  }

  console.log("deepsand: patch-deepcode-mcp-timeout: self-test passed");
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
  try {
    selfTest();
  } catch (error) {
    fail(error.message);
  }
  process.exit(0);
}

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
  console.log(
    `deepsand: patch-deepcode-mcp-timeout: verified ${targets.length} file(s) under ${dirname(file)}`,
  );
  process.exit(0);
}

let changed = false;
for (const target of targets) {
  let result;
  try {
    result = apply(target.source);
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
  console.log(`deepsand: patch-deepcode-mcp-timeout: patched ${target.file}`);
}

if (!changed) {
  console.log(
    `deepsand: patch-deepcode-mcp-timeout: already applied to ${targets.length} file(s) under ${dirname(file)}`,
  );
}
