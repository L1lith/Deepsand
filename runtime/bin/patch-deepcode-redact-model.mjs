#!/usr/bin/env node
/**
 * Redact known secret values from model requests before DeepCode sends them.
 *
 * The model request is the one place plaintext leaves the sandbox on its way to the provider.
 * DeepCode's OpenAI client supplies its own `fetch` so requests reuse a keep-alive undici
 * agent; this patch wraps that `fetch` and rewrites only the request body. Headers are not
 * touched: the model API key lives in an Authorization header, and redacting it there would
 * break the request while removing nothing from the conversation.
 *
 * The values come from two places already present inside the sandbox:
 *
 *   * `deepsandRedactionNames` in `/etc/deepsand/settings.json` names project secrets whose
 *     values the CLI can read from its environment;
 *   * `env.API_KEY` is the model key in the generated settings.
 *
 * The settings file carries names and the key it already carries; this patch does not create a
 * new secret-bearing file. A secret added to the project mid-session is picked up on the next
 * start, the same boundary as the environment file.
 *
 * This is accident reduction, not a boundary. An agent can encode, split or transform a value,
 * and a different HTTP client is outside this wrapper. The server is still the control; this
 * just stops the common accidental echo from reaching the provider.
 *
 * The patch is exact and fail-closed. A bundle whose OpenAI fetch shape this does not recognise
 * fails the build rather than shipping an image with no redaction.
 *
 * Usage:
 *   node patch-deepcode-redact-model.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-redact-model.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-redact-model.mjs --self-test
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

const IMPORT_MARKER = "deepsand: model redaction imports";
const HELPER_MARKER = "deepsand: redact known secrets from model requests";
const FETCH_MARKER = "deepsand: model request redaction";
const PLACEHOLDER = "[SECRET REDACTED]";
const MIN_SECRET_LEN = 8;

const UPSTREAM_FETCH =
  '    fetch: /* @__PURE__ */ __name((url2, init) => (0, import_undici.fetch)(url2, { ...init, dispatcher: keepAliveAgent }), "fetch")';

const PATCHED_FETCH =
  '    fetch: /* @__PURE__ */ __name((url2, init) => (0, import_undici.fetch)(url2, { ...__deepsandRedactFetchInit(init), dispatcher: keepAliveAgent }), "fetch")';

const IMPORTS = `/* ${IMPORT_MARKER} */\nimport { readFileSync as __deepsandRedactRead } from "node:fs";`;

const HELPER = String.raw`/* ${HELPER_MARKER}. Only the request body is rewritten; an Authorization header is
   left alone so the model call still authenticates. */
const __deepsandRedactSettings = process.env.DEEPSAND_REDACTION_SETTINGS || "/etc/deepsand/settings.json";
let __deepsandRedactCache = null;
function __deepsandRedactValues() {
  if (__deepsandRedactCache !== null) return __deepsandRedactCache;
  const values = new Set();
  let names = [];
  try {
    const settings = JSON.parse(__deepsandRedactRead(__deepsandRedactSettings, "utf8"));
    if (Array.isArray(settings.deepsandRedactionNames)) {
      names = settings.deepsandRedactionNames.filter((name) => typeof name === "string");
    }
    const key = settings && settings.env && settings.env.API_KEY;
    if (typeof key === "string" && key.length >= ${MIN_SECRET_LEN}) values.add(key);
  } catch {
    // No settings or a malformed settings file means no known value to protect.
  }
  for (const name of names) {
    const value = process.env[name];
    if (typeof value === "string" && value.length >= ${MIN_SECRET_LEN}) values.add(value);
  }
  // An older settings file has no name list; credential-shaped env names are a useful
  // fallback, but explicit names above are the normal path.
  for (const [name, value] of Object.entries(process.env)) {
    if (typeof value !== "string" || value.length < ${MIN_SECRET_LEN}) continue;
    if (/(TOKEN|SECRET|PASSWORD|PASSWD|APIKEY|API_KEY|PRIVATE_KEY|ACCESS_KEY|CREDENTIAL)/i.test(name)) {
      values.add(value);
    }
  }
  const variants = new Set();
  for (const value of values) {
    variants.add(value);
    try {
      const quoted = JSON.stringify(value);
      if (quoted.length >= 2) variants.add(quoted.slice(1, -1));
    } catch {
      // A value that cannot be JSON encoded is still matched in its raw form.
    }
    try {
      variants.add(encodeURIComponent(value));
    } catch {
      // The raw form remains.
    }
    try {
      variants.add(new URLSearchParams({ value }).toString().slice("value=".length));
    } catch {
      // The raw form remains.
    }
  }
  __deepsandRedactCache = [...variants]
    .filter((value) => value.length >= ${MIN_SECRET_LEN})
    .sort((a, b) => b.length - a.length);
  return __deepsandRedactCache;
}
function __deepsandRedactText(text) {
  let out = text;
  for (const value of __deepsandRedactValues()) {
    if (out.includes(value)) out = out.split(value).join(${JSON.stringify(PLACEHOLDER)});
  }
  return out;
}
function __deepsandRedactFetchInit(init) {
  if (!init || typeof init !== "object" || init.body === undefined || init.body === null) {
    return init;
  }
  let text = null;
  if (typeof init.body === "string") {
    text = init.body;
  } else if (init.body instanceof Uint8Array) {
    const headers = new Headers(init.headers || {});
    const type = headers.get("content-type") || "";
    if (!/json|text|xml|x-www-form-urlencoded/i.test(type)) return init;
    try {
      text = new TextDecoder("utf-8", { fatal: true }).decode(init.body);
    } catch {
      return init;
    }
  } else {
    // ReadableStream, FormData and other bodies are not safe to buffer or decode here.
    return init;
  }
  const redacted = __deepsandRedactText(text);
  if (redacted === text) return init;
  const headers = new Headers(init.headers || {});
  headers.set("content-length", String(new TextEncoder().encode(redacted).length));
  return { ...init, body: redacted, headers };
}`;

function fail(message) {
  console.error(`deepsand: patch-deepcode-redact-model: ${message}`);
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

/** Follow the entry point's own imports; stale chunks in the package are not runnable. */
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
    ({ source }) => source.includes("import_undici.fetch") && source.includes("keepAliveAgent"),
  );
  if (files.length === 0) {
    refuse("could not find the OpenAI fetch wrapper; the model request shape changed");
  }
  return files;
}

function inspect(source) {
  return {
    helper: source.includes(HELPER_MARKER),
    imports: source.includes(IMPORT_MARKER),
    fetch: source.includes(FETCH_MARKER),
    upstream: source.includes(UPSTREAM_FETCH),
  };
}

function syntaxCheck(source, file) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-redact-syntax-"));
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
  const staging = `${file}.deepsand-redact-model`;
  writeFileSync(staging, contents);
  try {
    chmodSync(staging, mode);
  } catch {}
  renameSync(staging, file);
}

function apply(source, file) {
  const state = inspect(source);
  const any = state.helper || state.imports || state.fetch;
  const all = state.helper && state.imports && state.fetch;
  if (any && !all) {
    refuse(`${file}: the model redaction patch is only half present; refusing to guess`);
  }
  if (all) return { source, changed: false };
  if (!state.upstream) {
    refuse(`${file}: the OpenAI fetch wrapper has an unknown shape`);
  }
  const firstImport = source.indexOf("\nimport ");
  const at = firstImport >= 0 ? firstImport + 1 : source.startsWith("#!") ? source.indexOf("\n") + 1 : 0;
  const withImports = source.slice(0, at) + `${IMPORTS}\n${HELPER}\n` + source.slice(at);
  const patched = withImports.replace(
    UPSTREAM_FETCH,
    `${PATCHED_FETCH} /* ${FETCH_MARKER} */`,
  );
  if (patched === withImports) {
    refuse(`${file}: the fetch wrapper was not replaced`);
  }
  syntaxCheck(patched, file);
  return { source: patched, changed: true };
}

function verify(source, file) {
  const state = inspect(source);
  if (!state.helper || !state.imports || !state.fetch || state.upstream) {
    refuse(`${file}: the model request redaction patch is incomplete`);
  }
  if (!source.includes("__deepsandRedactFetchInit")) {
    refuse(`${file}: the fetch wrapper does not call the redactor`);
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
    "import { fetch as __undici } from \"undici\";",
    "const keepAliveAgent = {};",
    "const client = {",
    UPSTREAM_FETCH,
    "};",
  ].join("\n");
}

function assert(condition, message) {
  if (!condition) throw new Error(message);
}

function selfTest() {
  const shipped = fixture();
  assert(inspect(shipped).upstream, "the fixture must carry the shipped fetch wrapper");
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

  let broken = false;
  try {
    apply(fixture().replace("...init, dispatcher", "...somethingElse, dispatcher"), "broken");
  } catch {
    broken = true;
  }
  assert(broken, "an unrecognised fetch wrapper must be refused");

  // Compile the injected function from the text that will be written. The settings file is
  // supplied through the same environment override the helper reads.
  const dir = mkdtempSync(join(tmpdir(), "deepsand-redact-test-"));
  const settings = join(dir, "settings.json");
  const secret = "sk_live_supersecret";
  writeFileSync(
    settings,
    JSON.stringify({
      deepsandRedactionNames: ["TEST_SECRET"],
      env: { API_KEY: "model_key_supersecret" },
    }),
  );
  const previousSettings = process.env.DEEPSAND_REDACTION_SETTINGS;
  const previousSecret = process.env.TEST_SECRET;
  process.env.DEEPSAND_REDACTION_SETTINGS = settings;
  process.env.TEST_SECRET = secret;
  try {
    const helper = new Function(
      "__deepsandRedactRead",
      `${HELPER}\nreturn { init: __deepsandRedactFetchInit, values: __deepsandRedactValues };`,
    );
    const api = helper((path, encoding) => readFileSync(path, encoding));
    assert(api.values().includes(secret), "the named environment value must be loaded");
    const body = JSON.stringify({ messages: [{ role: "user", content: `token ${secret}` }] });
    const result = api.init({ method: "POST", body, headers: { "content-type": "application/json" } });
    assert(typeof result.body === "string", "the body must remain a string");
    assert(!result.body.includes(secret), "the secret survived redaction");
    assert(result.body.includes(PLACEHOLDER), "the placeholder is missing");
    assert(
      result.headers.get("content-length") === String(Buffer.byteLength(result.body, "utf8")),
      "the content-length must follow the redacted body",
    );
    assert(
      api.init({ method: "GET" }).method === "GET",
      "a bodiless request must be untouched",
    );
  } finally {
    if (previousSettings === undefined) delete process.env.DEEPSAND_REDACTION_SETTINGS;
    else process.env.DEEPSAND_REDACTION_SETTINGS = previousSettings;
    if (previousSecret === undefined) delete process.env.TEST_SECRET;
    else process.env.TEST_SECRET = previousSecret;
    rmSync(dir, { recursive: true, force: true });
  }

  console.log("deepsand: patch-deepcode-redact-model: self-test passed");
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
    `deepsand: patch-deepcode-redact-model: verified ${targets.length} file(s) under ${dirname(file)}`,
  );
  process.exit(0);
}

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
  console.log(`deepsand: patch-deepcode-redact-model: patched ${target.file}`);
}

if (!changed) {
  console.log(
    `deepsand: patch-deepcode-redact-model: already applied to ${targets.length} file(s) under ${dirname(file)}`,
  );
}
