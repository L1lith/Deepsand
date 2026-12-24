#!/usr/bin/env node
/**
 * Make DeepCode's prompt input keep an unsent draft and delete whole words with Ctrl+Delete.
 *
 * Two small input-contract gaps in the installed CLI:
 *
 *   1. **An unsent draft is part of the history walk.** `useHistoryNavigation` already tries to
 *      save the current buffer when Up enters history, but it keeps the draft in React state
 *      beside `historyCursor`. Two quick keys (or an Up then Down in one render tick) both read
 *      the old closure: the cursor is still `-1` and the draft is still `null`, so Down rewrites
 *      the history entry instead of restoring what the operator typed. The draft is therefore
 *      kept in a ref alongside the cursor, so stepping past the newest history entry always
 *      restores it.
 *
 *   2. **Ctrl+Delete is a word delete, not an unknown escape.** xterm encodes Ctrl+Delete as
 *      CSI `3;5~` (and modifyOtherKeys terminals may use `27;5;3~`). `parseTerminalInput`
 *      recognised only plain `ESC[3~`, so the modified key was either ignored or treated as a
 *      plain delete. The parser now marks those sequences as delete + ctrl, and the prompt and
 *      free-text question views call `deleteWordAfter` for ctrl/meta delete (and
 *      `deleteWordBefore` for ctrl+backspace) instead of removing one character.
 *
 * The patch is exact and fail-closed: a bundle whose modules do not have the shape this
 * recognises fails the build rather than shipping a subtly unpatched CLI. `--apply` is
 * idempotent, `--check` proves the complete patch is present, and `--self-test` runs both the
 * patched history navigation and the patched key parser from the text that will be written.
 *
 * Usage:
 *   node patch-deepcode-prompt-input.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-prompt-input.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-prompt-input.mjs --self-test
 */

import { chmodSync, existsSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { tmpdir } from "node:os";

const PREFIX = "deepsand: patch-deepcode-prompt-input:";

const HISTORY_HEADER = "// packages/cli/src/ui/hooks/useHistoryNavigation.ts";
const INPUT_HEADER = "// packages/cli/src/ui/hooks/useTerminalInput.ts";
const PROMPT_HEADER = "// packages/cli/src/ui/views/PromptInput.tsx";
const QUESTION_HEADER = "// packages/cli/src/ui/views/AskUserQuestionPrompt.tsx";
// 0.7.2 moved single-line editing (including the free-text question answer) into this shared
// component, so the delete branch now lives here instead of in AskUserQuestionPrompt.
const SINGLE_LINE_HEADER = "// packages/cli/src/ui/components/SingleLineInput/index.tsx";
const REQUIRED_HEADERS = [HISTORY_HEADER, INPUT_HEADER, PROMPT_HEADER];
const QUESTION_HEADERS = [SINGLE_LINE_HEADER, QUESTION_HEADER];

const HISTORY_MARKER = "deepsand: the unsent draft survives history browsing";
const DELETE_MARKER = "deepsand: ctrl+delete removes the next word";
const PROMPT_MARKER = "deepsand: ctrl+delete and ctrl+backspace delete whole words";
const QUESTION_MARKER = "deepsand: word delete in the free-text answer";

const INPUT_DELETE_UPSTREAM = "delete: FORWARD_DELETE_SEQUENCES.has(raw),";
const INPUT_DELETE_PATCHED = "delete: FORWARD_DELETE_SEQUENCES.has(raw) || deepsandDeleteModifier >= 0,";
const INPUT_CTRL_RE =
  /ctrl:\s*CTRL_LEFT_SEQUENCES\.has\(raw\)\s*\|\|\s*CTRL_RIGHT_SEQUENCES\.has\(raw\)\s*\|\|\s*CTRL_HOME_SEQUENCES\.has\(raw\)\s*\|\|\s*CTRL_END_SEQUENCES\.has\(raw\)/;
const INPUT_CTRL_PATCHED_CHECK =
  "(deepsandDeleteModifier >= 0 && (deepsandDeleteModifier & 4) !== 0)";

const PROMPT_UPSTREAM_RE =
  /([ \t]*)if \(key\.delete\) \{\s*updateBuffer\(\(s\) => deletePasteMarkerForward\(s, pastesRef\.current\) \?\? deleteForward\(s\)\);\s*return;\s*\}\s*if \(key\.backspace\) \{\s*updateBuffer\(\(s\) => deletePasteMarkerBackward\(s, pastesRef\.current\) \?\? backspace\(s\)\);\s*return;\s*\}/;

const QUESTION_UPSTREAM_RE =
  /([ \t]*)if \(key\.delete\) \{\s*return deleteForward\(state\);\s*\}\s*if \(key\.backspace\) \{\s*return backspace\(state\);\s*\}/;

/** The parser helper inserted into `useTerminalInput.ts`. */
const DELETE_HELPER = [
  `/* ${DELETE_MARKER}. xterm sends CSI 3;5~ for Ctrl+Delete, which upstream left unhandled. */`,
  "function deepsandDeleteModifiers(raw) {",
  String.raw`  let match = /^\x1B\[3;(\d+)[~u]$/.exec(raw);`,
  "  if (match) return Number(match[1]) - 1;",
  String.raw`  match = /^\x1B\[27;(\d+);(?:3|127)~$/.exec(raw);`,
  "  if (match) return Number(match[1]) - 1;",
  "  return -1;",
  "}",
  '__name(deepsandDeleteModifiers, "deepsandDeleteModifiers");',
].join("\n");

// --------------------------------------------------------------------------- mechanics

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

/** Every JavaScript file the CLI's entry point can load, transitively. */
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

/** The files carrying any of the prompt-input modules, with each required module found once. */
function promptFiles(entry) {
  const allHeaders = [...REQUIRED_HEADERS, ...QUESTION_HEADERS];
  const files = bundleFiles(entry).filter(({ source }) =>
    allHeaders.some((header) => source.includes(header)),
  );
  if (files.length === 0) {
    refuse(`the bundle has none of the prompt-input modules this patch knows`);
  }
  const seen = new Map();
  for (const { file, source } of files) {
    for (const header of allHeaders) {
      if (!source.includes(header)) continue;
      if (seen.has(header) && seen.get(header) !== file) {
        refuse(`module ${header} appears in both ${seen.get(header)} and ${file}`);
      }
      seen.set(header, file);
    }
  }
  const missing = REQUIRED_HEADERS.filter((header) => !seen.has(header));
  if (missing.length > 0) {
    refuse(`the bundle is missing ${missing.join(", ")}; refusing to patch a partial input layer`);
  }
  if (!QUESTION_HEADERS.some((header) => seen.has(header))) {
    refuse(
      `the bundle is missing a free-text answer input module (${QUESTION_HEADERS.join(" or ")}); refusing to patch a partial input layer`,
    );
  }
  return files;
}

/**
 * One module body, from its bundle header to the next module's.
 *
 * esbuild can repeat a module's boundary comment between a hoisted import and the module's
 * real body (PromptInput's header appears three times in 0.7.1's chunk). The slice that
 * carries the target anchor is the real one; every candidate is checked rather than taking
 * the first, so a header emitted only for imports cannot be mistaken for the body.
 */
function moduleSlice(source, header, anchor, required = true) {
  let found = null;
  let sawHeader = false;
  let from = 0;
  while (true) {
    const start = source.indexOf(header, from);
    if (start === -1) break;
    sawHeader = true;
    const rest = source.slice(start + header.length);
    const nextModule = rest.search(/\n\/\/ packages\//);
    const end = nextModule === -1 ? source.length : start + header.length + nextModule;
    const slice = { start, end, text: source.slice(start, end) };
    if (!anchor || slice.text.includes(anchor)) {
      if (found) {
        refuse(`module ${header} has more than one slice carrying ${anchor}; refusing to guess`);
      }
      found = slice;
    }
    from = start + header.length;
  }
  if (!sawHeader) return null;
  if (!found) {
    if (!required) return null;
    refuse(`module ${header} does not carry ${anchor}; the module shape changed`);
  }
  return found;
}

function skipNonCode(source, i) {
  const c = source[i];
  if (c === "/" && source[i + 1] === "/") {
    const end = source.indexOf("\n", i + 2);
    return end === -1 ? source.length : end + 1;
  }
  if (c === "/" && source[i + 1] === "*") {
    const end = source.indexOf("*/", i + 2);
    return end === -1 ? source.length : end + 2;
  }
  if (c === "'" || c === '"' || c === "`") {
    const quote = c;
    let j = i + 1;
    while (j < source.length) {
      if (source[j] === "\\") {
        j += 2;
        continue;
      }
      if (source[j] === quote) return j + 1;
      j++;
    }
    return source.length;
  }
  return i + 1;
}

function braceBody(source, open, what) {
  let depth = 0;
  let i = open;
  while (i < source.length) {
    const c = source[i];
    if (c === "'" || c === '"' || c === "`" || (c === "/" && (source[i + 1] === "/" || source[i + 1] === "*"))) {
      i = skipNonCode(source, i);
      continue;
    }
    if (c === "{") depth++;
    if (c === "}") {
      depth--;
      if (depth === 0) return { start: open, end: i + 1 };
    }
    i++;
  }
  refuse(`unterminated ${what} body; the prompt-input shape changed`);
}

/** The declaration and body range of `function name(...) {...}` inside `source`. */
function functionRange(source, name, what = name) {
  const declaration = source.indexOf(`function ${name}(`);
  if (declaration < 0) {
    refuse(`could not find function ${name} in the bundle; the ${what} shape changed`);
  }
  const open = source.indexOf("{", source.indexOf(")", declaration));
  if (open < 0) {
    refuse(`no body after function ${name}; the ${what} shape changed`);
  }
  return { declaration, ...braceBody(source, open, what) };
}

function countOf(source, needle) {
  return source.split(needle).length - 1;
}

function countRegex(source, pattern) {
  return (source.match(new RegExp(pattern.source, `${pattern.flags.replace("g", "")}g`)) ?? []).length;
}

function cliVersion(cliJs) {
  let dir = dirname(resolve(cliJs));
  while (true) {
    try {
      const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
      if (typeof pkg.version === "string") return pkg.version;
    } catch {}
    const parent = dirname(dir);
    if (parent === dir) return "unknown";
    dir = parent;
  }
}

function syntaxCheck(source) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-prompt-input-"));
  const target = join(dir, "chunk.mjs");
  try {
    writeFileSync(target, source, "utf8");
    execFileSync(process.execPath, ["--check", target], { stdio: "pipe" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function writeAtomically(file, contents) {
  const mode = statSync(file).mode & 0o777;
  const tmp = `${file}.deepsand-patch-${process.pid}`;
  writeFileSync(tmp, contents, { mode });
  chmodSync(tmp, mode);
  renameSync(tmp, file);
}

// --------------------------------------------------------------------------- module states

function historyState(source) {
  const mod = moduleSlice(source, HISTORY_HEADER, "function useHistoryNavigation(");
  if (!mod) return null;
  if (!mod.text.includes("function useHistoryNavigation(")) {
    refuse("the history module has no useHistoryNavigation function");
  }
  const range = functionRange(mod.text, "useHistoryNavigation", "history");
  const body = mod.text.slice(range.declaration, range.end);
  const patched = body.includes(HISTORY_MARKER);
  const complete =
    patched &&
    body.includes("draftBeforeHistoryRef") &&
    body.includes("historyCursorRef") &&
    body.includes("navigateHistory");
  const upstream =
    body.includes("draftBeforeHistory") &&
    body.includes("function navigateHistory(direction)") &&
    body.includes("setBuffer({ text");
  return { mod, range, body, patched, complete, upstream };
}

function inputState(source) {
  const mod = moduleSlice(source, INPUT_HEADER, "function parseTerminalInput(");
  if (!mod) return null;
  if (!mod.text.includes("function parseTerminalInput(")) {
    refuse("the terminal-input module has no parseTerminalInput function");
  }
  const range = functionRange(mod.text, "parseTerminalInput", "terminal input");
  const body = mod.text.slice(range.declaration, range.end);
  const patched = mod.text.includes(DELETE_MARKER);
  const helper = mod.text.includes("function deepsandDeleteModifiers(raw)");
  const complete =
    patched &&
    helper &&
    body.includes(INPUT_DELETE_PATCHED) &&
    body.includes(INPUT_CTRL_PATCHED_CHECK);
  const upstream =
    countOf(body, INPUT_DELETE_UPSTREAM) === 1 && countRegex(body, INPUT_CTRL_RE) === 1;
  return { mod, range, body, patched, complete, upstream };
}

function promptState(source) {
  const mod = moduleSlice(source, PROMPT_HEADER, "deletePasteMarkerForward");
  if (!mod) return null;
  const patched =
    mod.text.includes(PROMPT_MARKER) &&
    mod.text.includes("key.ctrl || key.meta ? deleteWordAfter(s) : deleteForward(s)") &&
    mod.text.includes("key.ctrl || key.meta ? deleteWordBefore(s) : backspace(s)");
  const upstream = countRegex(mod.text, PROMPT_UPSTREAM_RE) === 1;
  return { mod, patched, upstream };
}

function questionState(source) {
  const hasQuestionModule = QUESTION_HEADERS.some((header) => source.includes(header));
  if (!hasQuestionModule) return null;
  for (const header of QUESTION_HEADERS) {
    const mod = moduleSlice(source, header, "deleteForward(state)", false);
    if (!mod) continue;
    const patched =
      mod.text.includes(QUESTION_MARKER) &&
      mod.text.includes("key.ctrl || key.meta ? deleteWordAfter(state) : deleteForward(state)") &&
      mod.text.includes("key.ctrl || key.meta ? deleteWordBefore(state) : backspace(state)");
    const upstream = countRegex(mod.text, QUESTION_UPSTREAM_RE) === 1;
    return { mod, patched, upstream, header };
  }
  refuse("the free-text answer input module does not carry the delete/backspace branch; the module shape changed");
}

function inspect(source) {
  const state = {
    history: historyState(source),
    input: inputState(source),
    prompt: promptState(source),
    question: questionState(source),
  };
  if (!state.history && !state.input && !state.prompt && !state.question) {
    refuse("no prompt-input module is present in this file");
  }
  return state;
}

// --------------------------------------------------------------------------- edits

function patchedHistoryFunction(namespace, params, historyParam) {
  return `function useHistoryNavigation(${params}) {
  /* ${HISTORY_MARKER}. Refs keep the cursor and draft current in one render tick, so a
     quick Up then Down cannot read a stale null draft and lose what was typed. */
  const [historyCursor, setHistoryCursor] = (0, ${namespace}.useState)(-1);
  const historyCursorRef = (0, ${namespace}.useRef)(-1);
  const draftBeforeHistoryRef = (0, ${namespace}.useRef)(null);
  const exitHistoryBrowsing = (0, ${namespace}.useCallback)(() => {
    historyCursorRef.current = -1;
    draftBeforeHistoryRef.current = null;
    setHistoryCursor(-1);
  }, []);
  function navigateHistory(direction) {
    const promptHistory = typeof ${historyParam} === "function" ? ${historyParam}() : ${historyParam};
    if (promptHistory.length === 0) {
      return;
    }
    const cursor = historyCursorRef.current;
    if (cursor === -1 && direction > 0) {
      if (draftBeforeHistoryRef.current !== null) {
        const saved2 = draftBeforeHistoryRef.current;
        draftBeforeHistoryRef.current = null;
        setBuffer({ text: saved2, cursor: saved2.length });
      }
      return;
    }
    const previousCursor = cursor === -1 ? promptHistory.length : cursor;
    const nextCursor = Math.max(0, Math.min(promptHistory.length, previousCursor + direction));
    if (cursor === -1) {
      draftBeforeHistoryRef.current = buffer.text;
    }
    if (nextCursor === promptHistory.length) {
      const saved = draftBeforeHistoryRef.current ?? "";
      draftBeforeHistoryRef.current = null;
      historyCursorRef.current = -1;
      setBuffer({ text: saved, cursor: saved.length });
      setHistoryCursor(-1);
      return;
    }
    const text = nextCursor === promptHistory.length ? "" : promptHistory[nextCursor] ?? "";
    historyCursorRef.current = nextCursor;
    setBuffer({ text, cursor: text.length });
    setHistoryCursor(nextCursor);
  }
  __name(navigateHistory, "navigateHistory");
  return {
    historyCursor,
    draftBeforeHistory: draftBeforeHistoryRef.current,
    navigateHistory,
    exitHistoryBrowsing
  };
}`;
}

function applyHistory(source) {
  const state = historyState(source);
  if (!state) return { source, changed: false };
  if (state.patched) {
    if (!state.complete) refuse("the history draft patch is half applied; rebuild the image rather than patching over it");
    return { source, changed: false };
  }
  if (!state.upstream) {
    refuse("useHistoryNavigation does not have the draft-and-history shape this patch recognises");
  }
  const namespace = state.body.match(/([\w$]+)\.useState/)?.[1];
  if (!namespace) refuse("could not find the React namespace in useHistoryNavigation");
  const params = state.mod.text.match(/function useHistoryNavigation\(([^)]*)\)/)?.[1];
  if (params === undefined) refuse("could not read useHistoryNavigation's parameters");
  const historyParam = params.split(",").map((part) => part.trim()).filter(Boolean).pop();
  if (!historyParam) refuse("useHistoryNavigation has no history parameter");
  const replacement = patchedHistoryFunction(namespace, params, historyParam);
  const nextText =
    state.mod.text.slice(0, state.range.declaration) +
    replacement +
    state.mod.text.slice(state.range.end);
  return {
    source: source.slice(0, state.mod.start) + nextText + source.slice(state.mod.end),
    changed: true,
  };
}

function applyInput(source) {
  const state = inputState(source);
  if (!state) return { source, changed: false };
  if (state.patched) {
    if (!state.complete) refuse("the Ctrl+Delete parser patch is half applied; rebuild the image rather than patching over it");
    return { source, changed: false };
  }
  if (!state.upstream) {
    refuse("parseTerminalInput does not have the delete/ctrl shape this patch recognises");
  }
  let modText = state.mod.text;
  if (!modText.includes("function deepsandDeleteModifiers(raw)")) {
    const declaration = /^((?:var|const|let) FORWARD_DELETE_SEQUENCES = .*;)$/m;
    if (countRegex(modText, declaration) !== 1) {
      refuse("could not find exactly one FORWARD_DELETE_SEQUENCES declaration");
    }
    modText = modText.replace(declaration, (line) => `${line}\n${DELETE_HELPER}`);
  }
  const range = functionRange(modText, "parseTerminalInput", "terminal input");
  let body = modText.slice(range.declaration, range.end);
  if (countOf(body, "const key = {") !== 1) {
    refuse("parseTerminalInput no longer builds one `const key = {` object");
  }
  body = body.replace(
    "const key = {",
    "const deepsandDeleteModifier = deepsandDeleteModifiers(raw);\n  const key = {",
  );
  if (countOf(body, INPUT_DELETE_UPSTREAM) !== 1) {
    refuse("could not find the single forward-delete entry in parseTerminalInput");
  }
  body = body.replace(INPUT_DELETE_UPSTREAM, INPUT_DELETE_PATCHED);
  if (countRegex(body, INPUT_CTRL_RE) !== 1) {
    refuse("could not find the single ctrl-arrow expression in parseTerminalInput");
  }
  body = body.replace(
    INPUT_CTRL_RE,
    (match) => `${match} || ${INPUT_CTRL_PATCHED_CHECK}`,
  );
  modText = modText.slice(0, range.declaration) + body + modText.slice(range.end);
  return {
    source: source.slice(0, state.mod.start) + modText + source.slice(state.mod.end),
    changed: true,
  };
}

function applyPrompt(source) {
  const state = promptState(source);
  if (!state) return { source, changed: false };
  if (state.patched) return { source, changed: false };
  if (!state.upstream) {
    refuse("PromptInput does not have the delete/backspace branch this patch recognises");
  }
  const nextText = state.mod.text.replace(PROMPT_UPSTREAM_RE, (match, indent) =>
    `${indent}if (key.delete) {\n${indent}  // ${PROMPT_MARKER}.\n${indent}  updateBuffer((s) => deletePasteMarkerForward(s, pastesRef.current) ?? (key.ctrl || key.meta ? deleteWordAfter(s) : deleteForward(s)));\n${indent}  return;\n${indent}}\n${indent}if (key.backspace) {\n${indent}  updateBuffer((s) => deletePasteMarkerBackward(s, pastesRef.current) ?? (key.ctrl || key.meta ? deleteWordBefore(s) : backspace(s)));\n${indent}  return;\n${indent}}`,
  );
  return {
    source: source.slice(0, state.mod.start) + nextText + source.slice(state.mod.end),
    changed: true,
  };
}

function applyQuestion(source) {
  const state = questionState(source);
  if (!state) return { source, changed: false };
  if (state.patched) return { source, changed: false };
  if (!state.upstream) {
    refuse("the free-text answer input does not have the delete/backspace branch this patch recognises");
  }
  const nextText = state.mod.text.replace(QUESTION_UPSTREAM_RE, (match, indent) =>
    `${indent}if (key.delete) {\n${indent}  // ${QUESTION_MARKER}.\n${indent}  return key.ctrl || key.meta ? deleteWordAfter(state) : deleteForward(state);\n${indent}}\n${indent}if (key.backspace) {\n${indent}  return key.ctrl || key.meta ? deleteWordBefore(state) : backspace(state);\n${indent}}`,
  );
  return {
    source: source.slice(0, state.mod.start) + nextText + source.slice(state.mod.end),
    changed: true,
  };
}

/** Apply every module present in one file. Never returns a half-patched module. */
function apply(source) {
  const state = inspect(source);
  let next = source;
  let changed = false;
  for (const step of [applyHistory, applyInput, applyPrompt, applyQuestion]) {
    const result = step(next);
    if (result.changed) changed = true;
    next = result.source;
  }
  // Re-inspect so an impossible combination cannot escape a per-module check.
  inspect(next);
  return { source: next, changed, present: state };
}

function verify(source, file, version) {
  const state = inspect(source);
  if (state.history && (!state.history.complete || !state.history.patched)) {
    refuse(`${file} (DeepCode ${version}) does not keep the unsent draft across history browsing`);
  }
  if (state.input && (!state.input.complete || !state.input.patched)) {
    refuse(`${file} (DeepCode ${version}) does not parse Ctrl+Delete as a word delete`);
  }
  if (state.prompt && (!state.prompt.patched || state.prompt.upstream)) {
    refuse(`${file} (DeepCode ${version}) does not delete whole words in the prompt`);
  }
  if (state.question && (!state.question.patched || state.question.upstream)) {
    refuse(`${file} (DeepCode ${version}) does not delete whole words in the question answer`);
  }
}

// --------------------------------------------------------------------------- self-test

const FIXTURE = String.raw`// packages/cli/src/ui/hooks/useHistoryNavigation.ts
init_esbuild_shims();
var import_react43 = __toESM(require_react(), 1);
function useHistoryNavigation(buffer, setBuffer, history) {
  const [historyCursor, setHistoryCursor] = (0, import_react43.useState)(-1);
  const [draftBeforeHistory, setDraftBeforeHistory] = (0, import_react43.useState)(null);
  const exitHistoryBrowsing = (0, import_react43.useCallback)(() => {
    setHistoryCursor(-1);
    setDraftBeforeHistory(null);
  }, []);
  function navigateHistory(direction) {
    const promptHistory = typeof history === "function" ? history() : history;
    if (promptHistory.length === 0) {
      return;
    }
    const previousCursor = historyCursor === -1 ? promptHistory.length : historyCursor;
    const nextCursor = Math.max(0, Math.min(promptHistory.length, previousCursor + direction));
    const draft = historyCursor === -1 ? buffer.text : draftBeforeHistory;
    if (historyCursor === -1) {
      setDraftBeforeHistory(buffer.text);
    }
    if (nextCursor === promptHistory.length) {
      const text2 = draft ?? "";
      setBuffer({ text: text2, cursor: text2.length });
      setHistoryCursor(-1);
      setDraftBeforeHistory(null);
      return;
    }
    const text = promptHistory[nextCursor] ?? "";
    setBuffer({ text, cursor: text.length });
    setHistoryCursor(nextCursor);
  }
  __name(navigateHistory, "navigateHistory");
  return {
    historyCursor,
    draftBeforeHistory,
    navigateHistory,
    exitHistoryBrowsing
  };
}
__name(useHistoryNavigation, "useHistoryNavigation");

// packages/cli/src/ui/hooks/useTerminalInput.ts
init_esbuild_shims();
var BACKSPACE_BYTES = new Set(["\x7F", "\b"]);
var FORWARD_DELETE_SEQUENCES = /* @__PURE__ */ new Set(["\x1B[3~", "\x1B[P"]);
var HOME_SEQUENCES = new Set(["\x1B[H"]);
var END_SEQUENCES = new Set(["\x1B[F"]);
var SHIFT_RETURN_SEQUENCES = new Set(["\x1B\r"]);
var META_RETURN_SEQUENCES = new Set(["\x1B[13;3u"]);
var CTRL_LEFT_SEQUENCES = new Set(["\x1B[1;5D"]);
var CTRL_RIGHT_SEQUENCES = new Set(["\x1B[1;5C"]);
var META_LEFT_SEQUENCES = new Set(["\x1B[1;3D"]);
var META_RIGHT_SEQUENCES = new Set(["\x1B[1;3C"]);
var CTRL_HOME_SEQUENCES = new Set(["\x1B[1;5H"]);
var CTRL_END_SEQUENCES = new Set(["\x1B[1;5F"]);
function parseTerminalInput(data) {
  const raw = String(data);
  let input = raw;
  const key = {
    upArrow: raw === "\x1B[A",
    downArrow: raw === "\x1B[B",
    leftArrow: raw === "\x1B[D" || CTRL_LEFT_SEQUENCES.has(raw) || META_LEFT_SEQUENCES.has(raw),
    rightArrow: raw === "\x1B[C" || CTRL_RIGHT_SEQUENCES.has(raw) || META_RIGHT_SEQUENCES.has(raw),
    home: HOME_SEQUENCES.has(raw) || CTRL_HOME_SEQUENCES.has(raw),
    end: END_SEQUENCES.has(raw) || CTRL_END_SEQUENCES.has(raw),
    pageDown: raw === "\x1B[6~",
    pageUp: raw === "\x1B[5~",
    return: raw === "\r" || SHIFT_RETURN_SEQUENCES.has(raw) || META_RETURN_SEQUENCES.has(raw),
    escape: raw === "\x1B",
    ctrl: CTRL_LEFT_SEQUENCES.has(raw) || CTRL_RIGHT_SEQUENCES.has(raw) || CTRL_HOME_SEQUENCES.has(raw) || CTRL_END_SEQUENCES.has(raw),
    shift: SHIFT_RETURN_SEQUENCES.has(raw),
    tab: raw === "\t" || raw === "\x1B[Z",
    backspace: BACKSPACE_BYTES.has(raw),
    delete: FORWARD_DELETE_SEQUENCES.has(raw),
    meta: META_LEFT_SEQUENCES.has(raw) || META_RIGHT_SEQUENCES.has(raw) || META_RETURN_SEQUENCES.has(raw),
    focusIn: raw === "\x1B[I",
    focusOut: raw === "\x1B[O",
    paste: false
  };
  if (input <= "\u001A" && !key.return) {
    input = String.fromCharCode(input.charCodeAt(0) + "a".charCodeAt(0) - 1);
    key.ctrl = true;
  }
  const isKnownEscapeSequence = key.upArrow || key.downArrow || key.leftArrow || key.rightArrow || key.home || key.end || key.pageDown || key.pageUp || key.tab || key.delete || key.return || key.ctrl || key.meta || key.focusIn || key.focusOut;
  if (raw.startsWith("\x1B")) {
    input = raw.slice(1);
    key.meta = key.meta || !isKnownEscapeSequence;
  }
  if (key.tab || key.backspace || key.delete) {
    input = "";
  }
  return { input, key };
}
__name(parseTerminalInput, "parseTerminalInput");

// packages/cli/src/ui/views/PromptInput.tsx
function PromptInput() {
      if (key.delete) {
        updateBuffer((s) => deletePasteMarkerForward(s, pastesRef.current) ?? deleteForward(s));
        return;
      }
      if (key.backspace) {
        updateBuffer((s) => deletePasteMarkerBackward(s, pastesRef.current) ?? backspace(s));
        return;
      }
}

// packages/cli/src/ui/components/SingleLineInput/index.tsx
function applySingleLineEdit(state, input, key) {
  if (key.delete) {
    return deleteForward(state);
  }
  if (key.backspace) {
    return backspace(state);
  }
}
// packages/cli/src/ui/views/NextModule.tsx
`;

function assert(condition, message) {
  if (!condition) throw new Error(message);
}

function makeReact() {
  const cells = [];
  let cursor = 0;
  return {
    beginRender() {
      cursor = 0;
    },
    useState(initial) {
      const index = cursor++;
      if (!(index in cells)) cells[index] = initial;
      return [
        cells[index],
        (value) => {
          cells[index] = typeof value === "function" ? value(cells[index]) : value;
        },
      ];
    },
    useRef(initial) {
      const index = cursor++;
      if (!(index in cells)) cells[index] = { current: initial };
      return cells[index];
    },
    useCallback(fn) {
      cursor++;
      return fn;
    },
  };
}

function selfTest() {
  // --- structural: every module must be present, the patch idempotent, unknown shapes refused
  let state = inspect(FIXTURE);
  assert(state.history?.upstream, "the fixture must start with the shipped history navigation");
  assert(state.input?.upstream, "the fixture must start with the shipped input parser");
  assert(state.prompt?.upstream, "the fixture must start with the shipped prompt delete branch");
  assert(state.question?.upstream, "the fixture must start with the shipped answer delete branch");

  let refused = false;
  try {
    verify(FIXTURE, "fixture", "fixture");
  } catch {
    refused = true;
  }
  assert(refused, "an unpatched fixture must not verify");

  const first = apply(FIXTURE);
  assert(first.changed, "the first apply must change the fixture");
  syntaxCheck(first.source);
  verify(first.source, "fixture", "fixture");
  const second = apply(first.source);
  assert(!second.changed && second.source === first.source, "a second apply must be a no-op");

  for (const [label, broken] of [
    ["a missing history function", FIXTURE.replace("function useHistoryNavigation(", "function otherNav(")],
    ["an unknown parser delete entry", FIXTURE.replace('delete: FORWARD_DELETE_SEQUENCES.has(raw),', "delete: false,")],
    [
      "an unknown prompt delete branch",
      FIXTURE.replace("?? deleteForward(s)", "?? deleteOneCharacter(s)"),
    ],
    [
      "an unknown question delete branch",
      FIXTURE.replace("return deleteForward(state);", "return deleteSingleCharacter(state);"),
    ],
  ]) {
    let rejected = false;
    try {
      apply(broken);
    } catch {
      rejected = true;
    }
    assert(rejected, `${label} must be refused`);
  }

  // --- semantic: the patched history hook, compiled from the file text, keeps the draft
  const patched = first.source;
  const historyModule = moduleSlice(patched, HISTORY_HEADER, "function useHistoryNavigation(");
  const react = makeReact();
  const historyFactory = new Function(
    "init_esbuild_shims",
    "__toESM",
    "require_react",
    "__name",
    `${historyModule.text}\nreturn { useHistoryNavigation };`,
  );
  const { useHistoryNavigation } = historyFactory(
    () => {},
    (module) => module,
    () => react,
    (fn) => fn,
  );
  let buffer = { text: "unsent draft", cursor: 12 };
  const setBuffer = (next) => {
    buffer = typeof next === "function" ? next(buffer) : next;
  };
  const render = () => {
    react.beginRender();
    return useHistoryNavigation(buffer, setBuffer, ["older prompt", "newer prompt"]);
  };

  let hook = render();
  hook.navigateHistory(-1);
  assert(buffer.text === "newer prompt", "Up must show the newest history entry");
  // Same render tick: the old closure would still see historyCursor === -1 and lose the draft.
  hook.navigateHistory(1);
  assert(
    buffer.text === "unsent draft" && buffer.cursor === 12,
    "Down must restore the unsent draft even before React re-renders",
  );

  buffer = { text: "second draft", cursor: 12 };
  hook = render();
  hook.navigateHistory(-1);
  assert(buffer.text === "newer prompt", "Up from a fresh draft must show the newest entry");
  hook = render();
  hook.navigateHistory(-1);
  assert(buffer.text === "older prompt", "a second Up must walk back one entry");
  hook = render();
  hook.navigateHistory(1);
  assert(buffer.text === "newer prompt", "Down must walk forward one entry");
  hook = render();
  hook.navigateHistory(1);
  assert(
    buffer.text === "second draft" && buffer.cursor === 12,
    "Down past the newest entry must restore the draft",
  );

  // --- semantic: the patched parser, compiled from the file text, marks Ctrl+Delete
  const inputModule = moduleSlice(patched, INPUT_HEADER, "function parseTerminalInput(");
  const inputFactory = new Function(
    "init_esbuild_shims",
    "__name",
    `${inputModule.text}\nreturn { parseTerminalInput };`,
  );
  const { parseTerminalInput } = inputFactory(() => {}, (fn) => fn);
  const plainDelete = parseTerminalInput("\x1B[3~");
  assert(plainDelete.key.delete && !plainDelete.key.ctrl, "plain Delete is still a single-character delete");
  for (const sequence of ["\x1B[3;5~", "\x1B[3;6~", "\x1B[3;5u", "\x1B[27;5;3~"]) {
    const parsed = parseTerminalInput(sequence);
    assert(parsed.key.delete, `${JSON.stringify(sequence)} must parse as Delete`);
    assert(parsed.key.ctrl, `${JSON.stringify(sequence)} must carry the Ctrl modifier`);
    assert(!parsed.key.meta, `${JSON.stringify(sequence)} must not become an unknown meta sequence`);
    assert(parsed.input === "", `${JSON.stringify(sequence)} must not insert text`);
  }
  const shiftDelete = parseTerminalInput("\x1B[3;2~");
  assert(shiftDelete.key.delete && !shiftDelete.key.ctrl, "Shift+Delete is a plain delete");
  const ctrlBackspace = parseTerminalInput("\b");
  assert(ctrlBackspace.key.backspace && ctrlBackspace.key.ctrl, "Ctrl+Backspace carries Ctrl");

  // --- structural: the prompt and question branches route modified delete to word helpers
  const promptModule = moduleSlice(patched, PROMPT_HEADER, "deletePasteMarkerForward");
  assert(
    promptModule.text.includes("key.ctrl || key.meta ? deleteWordAfter(s) : deleteForward(s)"),
    "the prompt does not delete a word on Ctrl+Delete",
  );
  assert(
    promptModule.text.includes("key.ctrl || key.meta ? deleteWordBefore(s) : backspace(s)"),
    "the prompt does not delete a word on Ctrl+Backspace",
  );
  const questionModule = moduleSlice(patched, SINGLE_LINE_HEADER, "function applySingleLineEdit(");
  assert(
    questionModule.text.includes("key.ctrl || key.meta ? deleteWordAfter(state) : deleteForward(state)"),
    "the question answer does not delete a word on Ctrl+Delete",
  );

  // Older bundles keep the free-text answer branch in AskUserQuestionPrompt; the patch must
  // still recognise that shape instead of requiring the newer shared SingleLineInput module.
  const legacyQuestion = FIXTURE
    .replace(SINGLE_LINE_HEADER, QUESTION_HEADER)
    .replace(
      "function applySingleLineEdit(state, input, key)",
      "function applyOtherAnswerEdit(state, input, key)",
    );
  const legacyApplied = apply(legacyQuestion);
  assert(legacyApplied.changed, "the legacy question-answer shape must still patch");
  verify(legacyApplied.source, "legacy fixture", "legacy fixture");
  const legacyQuestionModule = moduleSlice(legacyApplied.source, QUESTION_HEADER, "deleteForward(state)");
  assert(
    legacyQuestionModule.text.includes("key.ctrl || key.meta ? deleteWordBefore(state) : backspace(state)"),
    "the legacy question answer does not delete a word on Ctrl+Backspace",
  );

  console.log("deepsand: patch-deepcode-prompt-input: self-test passed");
}

// --------------------------------------------------------------------------- CLI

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

const fileIndex = args.indexOf("--file");
const entry = fileIndex >= 0 && args[fileIndex + 1] ? args[fileIndex + 1] : defaultCliJs();
if (!existsSync(entry)) fail(`could not read ${entry}: no such file`);
const version = cliVersion(entry);

let targets;
try {
  targets = promptFiles(entry);
} catch (error) {
  fail(error.message);
}

if (mode === "check") {
  try {
    for (const { file, source } of targets) verify(source, file, version);
  } catch (error) {
    fail(error.message);
  }
  console.log(
    `${PREFIX} verified DeepCode ${version} in ${targets.length} file(s) under ${dirname(entry)}`,
  );
  process.exit(0);
}

// Validate every target in memory before writing any of them: a bundle this patch does not
// know must not leave the CLI half patched.
let results;
try {
  results = targets.map(({ file, source }) => ({ file, ...apply(source) }));
} catch (error) {
  fail(error.message);
}

let changed = false;
for (const result of results) {
  if (!result.changed) continue;
  changed = true;
  try {
    syntaxCheck(result.source);
  } catch (error) {
    fail(`the patched JavaScript does not parse: ${error.message}`);
  }
  writeAtomically(result.file, result.source);
  try {
    verify(readFileSync(result.file, "utf8"), result.file, version);
  } catch (error) {
    fail(`the patch did not survive being written back: ${error.message}`);
  }
  console.log(`${PREFIX} patched DeepCode ${version} at ${result.file}`);
}

if (!changed) {
  console.log(
    `${PREFIX} already applied to DeepCode ${version} in ${results.length} file(s) under ${dirname(entry)}`,
  );
}
