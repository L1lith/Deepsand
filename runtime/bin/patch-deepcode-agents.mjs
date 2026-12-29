#!/usr/bin/env node
/**
 * Publish the DeepCode agent tree, bounded transcript feeds, and a host-driven focus watcher.
 *
 * DeepCode 0.8.0 runs subagents as sessions inside one CLI process. The terminal can render only
 * one of them at a time, so the desktop UI needs a small read-only view of the whole tree:
 *
 *   /deepsand/ipc/requests/activity/agents.json
 *   /deepsand/ipc/requests/activity/feeds/<sessionId>.json
 *
 * The snapshot lists the active tree (lead + descendants) with status, ownership, token counts,
 * pending tool and attention flags. Feeds contain the most recent visible messages of a session,
 * bounded and with image payloads omitted. Both live under the already-writable request mount in
 * a directory the request scanner ignores, so no new mount or privilege is introduced.
 *
 * The opposite direction is a host-written focus request:
 *
 *   /deepsand/state/agents/focus.json   { "v": 1, "seq": 1, "sessionId": "..." }
 *
 * The state mount is read-only inside the container, so only the host can ask the CLI to switch
 * which session its terminal shows. The injected effect validates the target against the live
 * agent tree and calls the CLI's own session selector; it is view-only, never a permission.
 *
 * Everything published from inside the sandbox is a hint for the UI. The host validates sizes and
 * identifiers and treats the content as untrusted text.
 *
 * Usage:
 *   node patch-deepcode-agents.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-agents.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-agents.mjs --self-test
 */

import { execFileSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdtempSync,
  mkdirSync as __deepsandAgentsMkdir,
  readFileSync as __deepsandAgentsRead,
  renameSync as __deepsandAgentsRename,
  rmSync,
  statSync,
  writeFileSync as __deepsandAgentsWrite,
} from "node:fs";
import { dirname, join, join as __deepsandAgentsJoin, resolve } from "node:path";
import { tmpdir } from "node:os";

const SNAPSHOT_MARKER = "deepsand: publish agent tree and transcript feed";
const FOCUS_MARKER = "deepsand: focus agent request watcher";
const IMPORTS_MARKER = "deepsand: agent tree imports";
const REFS_MARKER = "deepsand: agent tree refs";

const BUSY_ANCHOR =
  /const \[runningProcesses, setRunningProcesses\] = \(0, (import_react\d+)\.useState\)\(null\);/;
const PENDING_DIALOG_ANCHOR = /\n([ \t]*)const pendingPromptDialog = [^;]+;\n/;

/**
 * The snapshot/feed effect. It is serialized into the patched CLI, so it must only use the
 * injected fs/path aliases and the values passed to it.
 */
const AGENTS_SNAPSHOT_EFFECT = (sessions, activeSessionId, rootId, activeStatus, sessionManager, feedCache) => {
  const baseDir = process.env.DEEPSAND_ACTIVITY_DIR || "/deepsand/ipc/requests/activity";
  const feedDir = __deepsandAgentsJoin(baseDir, "feeds");
  const writeJson = (file, value) => {
    const staging = `${file}.${process.pid}.partial`;
    __deepsandAgentsWrite(staging, JSON.stringify(value));
    __deepsandAgentsRename(staging, file);
  };
  const flatten = (value, limit) => {
    const text = String(value ?? "")
      .replace(/\0/g, "")
      .replace(/\s+/g, " ")
      .trim();
    return text.length > limit ? `${text.slice(0, limit - 1)}…` : text;
  };
  const clip = (value, limit) => {
    const text = String(value ?? "").replace(/\0/g, "").trim();
    return text.length > limit ? `${text.slice(0, limit - 1)}…` : text;
  };
  try {
    const list = Array.isArray(sessions) ? sessions : [];
    const activeEntry = list.find((entry) => entry && entry.id === activeSessionId);
    const root = rootId || activeEntry?.subagent?.rootSessionId || activeSessionId || null;
    const tree = activeSessionId
      ? list.filter(
          (entry) =>
            entry &&
            (entry.id === root || (entry.subagent && entry.subagent.rootSessionId === root)),
        )
      : [];
    const agents = tree.map((entry) => {
      const subagent = entry.subagent;
      const isMain = !subagent || entry.id === root;
      const status = String(entry.status || "pending");
      const attention =
        status === "ask_permission" ||
        (Array.isArray(entry.askPermissions) && entry.askPermissions.length > 0)
          ? "permission"
          : status === "waiting_for_user"
            ? "question"
            : null;
      let tool = null;
      if (Array.isArray(entry.toolCalls)) {
        const pending = entry.toolCalls.find(
          (call) => call && call.function && typeof call.function.name === "string",
        );
        if (pending) tool = pending.function.name;
      }
      return {
        sessionId: entry.id,
        parentSessionId: isMain ? null : (subagent?.parentSessionId ?? null),
        rootSessionId: isMain ? entry.id : (subagent?.rootSessionId ?? root),
        name: isMain ? "lead" : (subagent?.name || "agent"),
        depth: isMain ? 0 : Number(subagent?.depth ?? 1),
        description: flatten(isMain ? "Main agent" : (subagent?.description || entry.summary || ""), 240),
        status,
        activeTokens: Number.isFinite(entry.activeTokens) ? entry.activeTokens : null,
        updateTime: typeof entry.updateTime === "string" ? entry.updateTime : null,
        summary: flatten(entry.summary || "", 240) || null,
        assistantReply: flatten(entry.assistantReply || "", 600) || null,
        tool,
        attention,
      };
    });
    __deepsandAgentsMkdir(baseDir, { recursive: true });
    writeJson(__deepsandAgentsJoin(baseDir, "agents.json"), {
      v: 1,
      rootSessionId: root,
      activeSessionId: activeSessionId || null,
      activeStatus: activeStatus || null,
      updatedAtMs: Date.now(),
      agents,
    });

    if (tree.length === 0) return;
    __deepsandAgentsMkdir(feedDir, { recursive: true });
    const seen = new Set();
    for (const entry of tree) {
      const id = entry && typeof entry.id === "string" ? entry.id : "";
      if (!/^[A-Za-z0-9_-]{1,80}$/.test(id)) continue;
      seen.add(id);
      const signature = [
        entry.updateTime || "",
        entry.status || "",
        entry.activeTokens ?? "",
        entry.assistantReply ?? "",
        entry.subagent?.delivery ?? "",
      ].join("|");
      if (feedCache.get(id) === signature) continue;
      feedCache.set(id, signature);
      let messages = [];
      try {
        const page = sessionManager.readSessionHistoryPage(id, void 0, 64 * 1024);
        messages = Array.isArray(page?.messages) ? page.messages : [];
      } catch {
        messages = [];
      }
      const events = [];
      for (const message of messages) {
        if (!message || message.visible === false) continue;
        const role = String(message.role || "");
        if (!["user", "assistant", "tool"].includes(role)) continue;
        let text = typeof message.content === "string" ? message.content : "";
        let toolName = null;
        if (role === "tool") {
          const fn = message.meta && message.meta.function;
          if (fn && typeof fn.name === "string") toolName = fn.name;
        }
        if (role === "assistant") {
          const calls =
            message.messageParams && Array.isArray(message.messageParams.tool_calls)
              ? message.messageParams.tool_calls
              : null;
          if (calls && calls.length > 0) {
            const names = calls
              .map((call) =>
                call && call.function && typeof call.function.name === "string"
                  ? call.function.name
                  : "",
              )
              .filter(Boolean);
            if (names.length > 0) {
              toolName = names.join(", ");
              if (!text.trim()) text = `Calling ${names.join(", ")}`;
            }
          }
        }
        if (
          !text.trim() &&
          Array.isArray(message.contentParams) &&
          message.contentParams.some((part) => part && part.type === "image_url")
        ) {
          text = "[image]";
        }
        const cleaned = clip(text, 2000);
        if (!cleaned) continue;
        const kind =
          role === "assistant" && message.meta && message.meta.asThinking ? "thinking" : role;
        events.push({
          id:
            typeof message.id === "string" && message.id
              ? message.id
              : `${id}:${events.length}`,
          role,
          kind,
          text: cleaned,
          toolName,
          at: typeof message.createTime === "string" ? message.createTime : null,
        });
      }
      writeJson(__deepsandAgentsJoin(feedDir, `${id}.json`), {
        v: 1,
        sessionId: id,
        updatedAtMs: Date.now(),
        events: events.slice(-80),
      });
    }
    for (const key of [...feedCache.keys()]) {
      if (!seen.has(key)) feedCache.delete(key);
    }
  } catch {
    // A view hint that cannot be written must never break the prompt.
  }
};

/**
 * Watch the host-written focus request. The state mount is read-only inside the container, so
 * only the host can create this file. The target is checked against the live tree before the
 * CLI's own session selector is called.
 */
const AGENTS_FOCUS_EFFECT = (handleSelectSession, sessionManager, activeSessionId, view, focusSeq) => {
  const stateDir = process.env.DEEPSAND_STATE_DIR || "/deepsand/state";
  const file = __deepsandAgentsJoin(stateDir, "agents", "focus.json");
  let inFlight = false;
  const tick = () => {
    if (inFlight || view !== "chat") return;
    let raw;
    try {
      raw = __deepsandAgentsRead(file, "utf8");
    } catch {
      return;
    }
    let request;
    try {
      request = JSON.parse(raw);
    } catch {
      return;
    }
    const seq = Number(request && request.seq);
    if (!Number.isFinite(seq) || seq <= focusSeq.current) return;
    const target = request && typeof request.sessionId === "string" ? request.sessionId : "";
    if (!/^[A-Za-z0-9_-]{1,80}$/.test(target)) {
      focusSeq.current = seq;
      return;
    }
    if (target === activeSessionId) {
      focusSeq.current = seq;
      return;
    }
    const active =
      sessionManager && typeof sessionManager.getActiveSessionId === "function"
        ? sessionManager.getActiveSessionId()
        : activeSessionId;
    if (!active) return;
    let tree = [];
    try {
      tree = sessionManager.listAgentTree(active) || [];
    } catch {
      tree = [];
    }
    if (!tree.some((entry) => entry && entry.id === target)) {
      focusSeq.current = seq;
      return;
    }
    focusSeq.current = seq;
    inFlight = true;
    try {
      const result = handleSelectSession(target);
      if (result && typeof result.then === "function") {
        result.catch(() => {}).finally(() => {
          inFlight = false;
        });
      } else {
        inFlight = false;
      }
    } catch {
      inFlight = false;
    }
  };
  const timer = setInterval(tick, 350);
  tick();
  return () => clearInterval(timer);
};

const AGENTS_IMPORTS = `/* ${IMPORTS_MARKER} */
import { mkdirSync as __deepsandAgentsMkdir, writeFileSync as __deepsandAgentsWrite, renameSync as __deepsandAgentsRename, readFileSync as __deepsandAgentsRead } from "node:fs";
import { join as __deepsandAgentsJoin } from "node:path";`;

function fail(message) {
  console.error(`deepsand: patch-deepcode-agents: ${message}`);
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
      source = readFileSyncSafe(file);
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

function readFileSyncSafe(file) {
  return __deepsandAgentsRead(file, "utf8");
}

function carrying(entry) {
  const files = bundleFiles(entry).filter(
    ({ source }) =>
      source.includes("const [runningProcesses, setRunningProcesses]") &&
      /const pendingPromptDialog =/.test(source),
  );
  if (files.length === 0) {
    refuse("could not find the App component with runningProcesses and pendingPromptDialog");
  }
  return files;
}

function insertImports(source) {
  const firstImport = source.indexOf("\nimport ");
  const at = firstImport >= 0 ? firstImport + 1 : source.startsWith("#!") ? source.indexOf("\n") + 1 : 0;
  return source.slice(0, at) + AGENTS_IMPORTS + "\n" + source.slice(at);
}

function stateDeclaration(importName) {
  return `  /* ${REFS_MARKER}. Ref cells persist the feed cache and the last applied focus sequence. */
  const __deepsandAgentFeedCache = (0, ${importName}.useRef)(new Map());
  const __deepsandAgentFocusSeq = (0, ${importName}.useRef)(0);`;
}

function effectCall(importName) {
  return `  /* ${SNAPSHOT_MARKER}. Publishes the bounded agent tree and recent transcript feeds for the Agents tab. */
  (0, ${importName}.useEffect)(() => (${AGENTS_SNAPSHOT_EFFECT.toString()})(
    sessions,
    activeSessionId,
    rootId,
    activeStatus,
    sessionManager,
    __deepsandAgentFeedCache
  ), [sessions, activeSessionId, rootId, activeStatus, sessionManager]);
  /* ${FOCUS_MARKER}. Watches the host-only focus request and switches the CLI's own session view. */
  (0, ${importName}.useEffect)(() => (${AGENTS_FOCUS_EFFECT.toString()})(
    handleSelectSession,
    sessionManager,
    activeSessionId,
    view,
    __deepsandAgentFocusSeq
  ), [handleSelectSession, sessionManager, activeSessionId, view]);
`;
}

function syntaxCheck(source, file) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-agents-syntax-"));
  const target = join(dir, "chunk.mjs");
  try {
    __deepsandAgentsWrite(target, source);
    execFileSync(process.execPath, ["--check", target], { stdio: "pipe" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function writeAtomically(file, contents) {
  const mode = statSync(file).mode;
  const staging = `${file}.deepsand-agents`;
  __deepsandAgentsWrite(staging, contents);
  try {
    chmodSync(staging, mode);
  } catch {}
  __deepsandAgentsRename(staging, file);
}

function countOf(source, needle) {
  return source.split(needle).length - 1;
}

function requireAnchors(source, file) {
  const busy = [...source.matchAll(new RegExp(BUSY_ANCHOR.source, "g"))];
  if (busy.length !== 1) {
    refuse(`${file}: expected one runningProcesses state declaration, found ${busy.length}`);
  }
  const dialog = [...source.matchAll(new RegExp(PENDING_DIALOG_ANCHOR.source, "g"))];
  if (dialog.length !== 1) {
    refuse(`${file}: expected one pendingPromptDialog declaration, found ${dialog.length}`);
  }
  if (!source.includes("const handleSelectSession =")) {
    refuse(`${file}: could not find handleSelectSession; the CLI session selector changed`);
  }
  if (!source.includes("const rootId =")) {
    refuse(`${file}: could not find the active-agent root id; the subagent shape changed`);
  }
  if (!source.includes("sessionManager.readSessionHistoryPage(")) {
    refuse(`${file}: could not find session history reading; the session API changed`);
  }
  return busy[0][1];
}

function applyFile(file) {
  const source = readFileSyncSafe(file);
  const hasSnapshot = source.includes(SNAPSHOT_MARKER);
  const hasFocus = source.includes(FOCUS_MARKER);
  const hasImports = source.includes(IMPORTS_MARKER);
  const hasRefs = source.includes(REFS_MARKER);
  if (hasSnapshot || hasFocus || hasImports || hasRefs) {
    if (!(hasSnapshot && hasFocus && hasImports && hasRefs)) {
      refuse(`${file}: the agent-tree patch is only half present; refusing to guess`);
    }
    if (!source.includes("__deepsandAgentFeedCache")) {
      refuse(`${file}: the agent-tree patch predates the feed cache; rebuild the image`);
    }
    return false;
  }

  const importName = requireAnchors(source, file);
  let patched = source.replace(BUSY_ANCHOR, (line) => `${line}\n${stateDeclaration(importName)}`);
  patched = patched.replace(
    PENDING_DIALOG_ANCHOR,
    (line) => `${line}${effectCall(importName)}`,
  );
  const withImports = insertImports(patched);
  syntaxCheck(withImports, file);
  writeAtomically(file, withImports);
  return true;
}

function checkFile(file) {
  const source = readFileSyncSafe(file);
  for (const [marker, label] of [
    [SNAPSHOT_MARKER, "agent snapshot effect"],
    [FOCUS_MARKER, "focus watcher effect"],
    [IMPORTS_MARKER, "agent tree imports"],
    [REFS_MARKER, "agent tree refs"],
  ]) {
    if (!source.includes(marker)) refuse(`${file}: the ${label} is not there`);
  }
  if (!source.includes("__deepsandAgentFeedCache") || !source.includes("__deepsandAgentsRead")) {
    refuse(`${file}: the agent tree cache or focus reader is missing`);
  }
  if (!source.includes("agents.json") || !source.includes("feeds")) {
    refuse(`${file}: the agent snapshot or feed path is missing`);
  }
  const anchors = [...source.matchAll(new RegExp(BUSY_ANCHOR.source, "g"))];
  if (anchors.length !== 1) {
    refuse(`${file}: expected one runningProcesses state declaration, found ${anchors.length}`);
  }
  const dialogs = [...source.matchAll(new RegExp(PENDING_DIALOG_ANCHOR.source, "g"))];
  if (dialogs.length !== 1) {
    refuse(`${file}: expected one pendingPromptDialog declaration, found ${dialogs.length}`);
  }
  syntaxCheck(source, file);
}

function sleep(ms) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-agents-test-"));
  const activityDir = join(dir, "activity");
  const stateDir = join(dir, "state");
  const previousActivity = process.env.DEEPSAND_ACTIVITY_DIR;
  const previousState = process.env.DEEPSAND_STATE_DIR;
  process.env.DEEPSAND_ACTIVITY_DIR = activityDir;
  process.env.DEEPSAND_STATE_DIR = stateDir;
  try {
    const lead = "11111111-1111-1111-1111-111111111111";
    const child = "22222222-2222-2222-2222-222222222222";
    const sessions = [
      {
        id: lead,
        status: "waiting_for_agent",
        summary: "Main task",
        assistantReply: "waiting for the child",
        activeTokens: 100,
        updateTime: "2026-01-01T00:00:00Z",
      },
      {
        id: child,
        status: "ask_permission",
        summary: "Audit the renderer",
        assistantReply: "needs permission",
        activeTokens: 40,
        updateTime: "2026-01-01T00:00:01Z",
        askPermissions: [{ toolCallId: "t1" }],
        subagent: {
          parentSessionId: lead,
          rootSessionId: lead,
          name: "agent-1",
          depth: 1,
          description: "Audit the renderer",
        },
      },
    ];
    const sessionManager = {
      readSessionHistoryPage(sessionId) {
        if (sessionId === lead) {
          return {
            messages: [
              { id: "u1", role: "user", content: "start", visible: true, createTime: "t0" },
              {
                id: "a1",
                role: "assistant",
                content: "",
                visible: true,
                messageParams: { tool_calls: [{ function: { name: "subagent" } }] },
                createTime: "t1",
              },
            ],
          };
        }
        return {
          messages: [
            {
              id: "t1",
              role: "tool",
              content: "permission needed",
              visible: true,
              meta: { function: { name: "bash" } },
              createTime: "t2",
            },
          ],
        };
      },
    };
    const cache = new Map();
    AGENTS_SNAPSHOT_EFFECT(sessions, child, lead, "processing", sessionManager, cache);
    const snapshot = JSON.parse(
      __deepsandAgentsRead(join(activityDir, "agents.json"), "utf8"),
    );
    if (snapshot.rootSessionId !== lead || snapshot.activeSessionId !== child) {
      refuse("the agent snapshot did not carry the active tree");
    }
    if (snapshot.agents.length !== 2) refuse("the snapshot did not contain both agents");
    const childNode = snapshot.agents.find((agent) => agent.sessionId === child);
    if (!childNode || childNode.name !== "agent-1" || childNode.depth !== 1) {
      refuse("the snapshot did not preserve the subagent identity");
    }
    if (childNode.attention !== "permission") {
      refuse("a pending permission was not flagged on the agent node");
    }
    const leadFeed = JSON.parse(
      __deepsandAgentsRead(join(activityDir, "feeds", `${lead}.json`), "utf8"),
    );
    if (leadFeed.events.length !== 2) refuse("the lead transcript feed is incomplete");
    if (!leadFeed.events[1].text.includes("Calling subagent")) {
      refuse("an assistant tool call was not rendered into the feed");
    }
    const childFeed = JSON.parse(
      __deepsandAgentsRead(join(activityDir, "feeds", `${child}.json`), "utf8"),
    );
    if (childFeed.events[0].toolName !== "bash") {
      refuse("a tool message lost its tool name");
    }

    const focusDir = join(stateDir, "agents");
    __deepsandAgentsMkdir(focusDir, { recursive: true });
    __deepsandAgentsWrite(
      join(focusDir, "focus.json"),
      JSON.stringify({ v: 1, seq: 3, sessionId: child }),
    );
    const selected = [];
    const stopFocus = AGENTS_FOCUS_EFFECT(
      (id) => {
        selected.push(id);
      },
      {
        getActiveSessionId: () => lead,
        listAgentTree: () => [{ id: lead }, { id: child }],
      },
      lead,
      "chat",
      { current: 0 },
    );
    sleep(450);
    stopFocus();
    if (selected.length !== 1 || selected[0] !== child) {
      refuse("the focus watcher did not switch to the requested agent");
    }

    const fixture = join(dir, "bundle.mjs");
    __deepsandAgentsWrite(
      fixture,
      [
        "#!/usr/bin/env node",
        "const App = () => {",
        "  const [busy, setBusy] = (0, import_react7.useState)(false);",
        "  const [compacting, setCompacting] = (0, import_react7.useState)(false);",
        "  const [runningProcesses, setRunningProcesses] = (0, import_react7.useState)(null);",
        "  const [sessions, setSessions] = (0, import_react7.useState)([]);",
        "  const activeSessionId = sessionManager.getActiveSessionId();",
        "  const activeStatus = sessionManager.getSession(activeSessionId)?.status;",
        "  const rootId = activeSessionId;",
        "  const view = 'chat';",
        "  sessionManager.readSessionHistoryPage(activeSessionId, undefined, 1024);",
        "  const handleSelectSession = (id) => sessionManager.setActiveSessionId(id);",
        "  const pendingPromptDialog = !busy && !editingQueue && Boolean(",
        '    shouldShowQuestionPrompt || activeStatus === "ask_permission" || pendingPlanImplementation',
        "  );",
        "  return null;",
        "};",
        "export { App };",
        "",
      ].join("\n"),
    );
    if (!applyFile(fixture)) refuse("the fixture was not patched");
    checkFile(fixture);
    const patched = __deepsandAgentsRead(fixture, "utf8");
    if (!patched.includes("/^[A-Za-z0-9_-]{1,80}$/")) {
      refuse("the focus watcher does not validate the session id");
    }
    const once = patched;
    if (applyFile(fixture)) refuse("a second apply changed the file again");
    if (__deepsandAgentsRead(fixture, "utf8") !== once) refuse("the second apply rewrote the fixture");

    const unknown = join(dir, "unknown.mjs");
    __deepsandAgentsWrite(unknown, "const busy = false;\n");
    let refused = false;
    try {
      applyFile(unknown);
    } catch {
      refused = true;
    }
    if (!refused) refuse("an unrecognised bundle was patched anyway");
  } finally {
    if (previousActivity === undefined) delete process.env.DEEPSAND_ACTIVITY_DIR;
    else process.env.DEEPSAND_ACTIVITY_DIR = previousActivity;
    if (previousState === undefined) delete process.env.DEEPSAND_STATE_DIR;
    else process.env.DEEPSAND_STATE_DIR = previousState;
    rmSync(dir, { recursive: true, force: true });
  }
}

function argumentValue(flag) {
  const index = process.argv.indexOf(flag);
  if (index < 0) return null;
  const value = process.argv[index + 1];
  return value && !value.startsWith("--") ? value : null;
}

const mode = process.argv[2];
if (mode === "--self-test") {
  selfTest();
  console.log("patch-deepcode-agents: self-test passed");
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
  if (changed === 0 && mode === "--apply") console.log("already patched or no change");
} else {
  fail("usage: --apply | --check | --self-test [--file /path/to/cli.js]");
}
