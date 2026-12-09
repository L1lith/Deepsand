#!/usr/bin/env node
/**
 * Keep screenshots out of the session file, and out of the error log.
 *
 * DeepCode stores an `image_url` part as a base64 data URL in a session message. When a
 * message is compacted (`compacted: true`) it is filtered out of every later request, but
 * its bytes stay in the JSONL forever. Measured on a real 372 MB session: 560 of 589
 * images were inside compacted messages, 242 MB of the 264 MB decoded image data. Loading
 * the session still read and parsed all of it before the filter ran.
 *
 * This patch does four things:
 *
 *   1. When compaction marks a message, strip any base64 image payload and keep a text
 *      placeholder. The message is already excluded from requests, so the model sees no
 *      change; the session file stops carrying bytes nobody can use.
 *   2. On the first start after the image is built, stream every existing `*.jsonl`
 *      through the same transform, one line at a time, and atomically replace it. The
 *      whole file is never held in memory. A marker under `~/.deepcode` makes this a
 *      one-time migration; new compacted messages are stripped by (1).
 *   3. ReadImage's follow-up message is written to `images/<sessionId>/` and referenced
 *      with a `file://` URL. `attachPromptImagesForRequest` hydrates it to a data URL for
 *      the request only, so active images also stay out of the JSONL.
 *   4. The CLI's error logger redacts any `data:` string before writing `error.log`. The
 *      full request dump used to put base64 into that file and grew it to 381 MB.
 *
 * The patch is exact and fail-closed. A bundle whose compaction, ReadImage, request-image
 * or logger shapes this does not recognise fails the build instead of shipping a session
 * that silently keeps growing. `--apply` is idempotent; `--check` proves the installed
 * copy carries every edit; `--self-test` exercises the pure transforms, the streaming
 * migration and a fixture bundle without Docker.
 *
 * Usage:
 *   node patch-deepcode-session-images.mjs --apply [--file /path/to/cli.js]
 *   node patch-deepcode-session-images.mjs --check [--file /path/to/cli.js]
 *   node patch-deepcode-session-images.mjs --self-test
 */

import { execFileSync } from "node:child_process";
import * as fsNs from "node:fs";
import * as pathNs from "node:path";
import * as cryptoNs from "node:crypto";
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
import { fileURLToPath, pathToFileURL } from "node:url";

const HELPER_MARKER = "deepsand: compacted-session images";
const COMPACT_MARKER = "deepsand: strip compacted image payloads";
const READIMAGE_MARKER = "deepsand: externalize ReadImage payloads";
const HYDRATE_MARKER = "deepsand: hydrate file-backed session images";
const LOG_MARKER = "deepsand: redact data URLs from error logs";

const CRYPTO_IMPORT = 'import * as crypto3 from "crypto";';
const COMPACT_ANCHOR =
  "const marked = selectedIds.has(message.id) ? { ...message, compacted: true, updateTime: now } : message;";
const COMPACT_PATCHED =
  "const marked = selectedIds.has(message.id) ? __deepsandStripCompactedMessage({ ...message, compacted: true, updateTime: now }) : message;";
const FOLLOW_UP_ANCHOR = "followUpMessages: [buildImageFollowUpMessage(filePath, image)]";
const FOLLOW_UP_PATCHED = "followUpMessages: [buildImageFollowUpMessage(filePath, image, context)]";
const FUNCTION_ANCHOR = "function buildImageFollowUpMessage(filePath, image) {";
const FUNCTION_PATCHED = "function buildImageFollowUpMessage(filePath, image, context) {";
const URL_ANCHOR = 'url: `data:${image.mediaType};base64,${image.data.toString("base64")}`';
const URL_PATCHED = "url: __deepsandPersistReadImage(filePath, image, context)";
const RETURN_ANCHOR =
  "        return contentParams.length || params.length ? { ...message, contentParams } : message;";
const RETURN_PATCHED = `        /* ${HYDRATE_MARKER}. The bytes live in images/<sessionId>/ and are loaded
           only while this request is being built; the session file keeps a file URL. */
        const hydratedParams = await Promise.all(contentParams.map(async (part) => {
          if (!part || part.type !== "image_url" || !part.image_url || typeof part.image_url.url !== "string" || !part.image_url.url.startsWith("file:")) return part;
          const filePath = this.getLocalPromptImagePath(part.image_url.url);
          if (!filePath) return part;
          try {
            const { image } = await loadImageFile(filePath, this.loadSharp);
            return { ...part, image_url: { ...part.image_url, url: \`data:\${image.mediaType};base64,\${image.data.toString("base64")}\` } };
          } catch {
            return { type: "text", text: \`[Image unavailable: \${filePath}]\` };
          }
        }));
        return hydratedParams.length || params.length ? { ...message, contentParams: hydratedParams } : message;`;
const LOG_ANCHOR = `      if (key === "content" && typeof val === "string") {
        result[key] = truncateContent(val);
      } else {
        result[key] = walk(val);
      }`;
const LOG_PATCHED = `      if (typeof val === "string" && /^data:[^,]*,/i.test(val)) {
        /* ${LOG_MARKER}. A request dump containing an image used to be the largest thing
           in error.log; the URL prefix and size stay, the base64 does not. */
        result[key] = __deepsandRedactDataUrl(val);
      } else if (key === "content" && typeof val === "string") {
        result[key] = truncateContent(val);
      } else {
        result[key] = walk(val);
      }`;

/**
 * Remove base64 images from a message that has been marked compacted.
 *
 * The message is not sent any more. Keeping a placeholder, rather than deleting the part,
 * means a reader still sees that an image was there and the array indices used by
 * `meta.omittedImages` do not shift.
 */
function __deepsandStripCompactedMessage(message) {
  if (!message || message.compacted !== true) return message;
  const placeholder = "[Image omitted: compacted session message]";
  let changed = false;
  const stripUrl = (value) => {
    if (typeof value !== "string" || !/^data:/i.test(value)) return value;
    changed = true;
    return placeholder;
  };
  const stripPart = (part) => {
    if (!part || typeof part !== "object") return part;
    if (part.type === "image_url" && part.image_url && typeof part.image_url.url === "string") {
      const url = stripUrl(part.image_url.url);
      if (url !== part.image_url.url) return { type: "text", text: url };
    }
    if (part.type === "image" && typeof part.url === "string") {
      const url = stripUrl(part.url);
      if (url !== part.url) return { type: "text", text: url };
    }
    return part;
  };

  let contentParams = message.contentParams;
  if (Array.isArray(contentParams)) {
    contentParams = contentParams.map(stripPart);
  } else if (contentParams) {
    contentParams = stripPart(contentParams);
  }

  let meta = message.meta;
  const promptUrls = meta && meta.userPrompt ? meta.userPrompt.imageUrls : null;
  if (
    Array.isArray(promptUrls) &&
    promptUrls.some((url) => typeof url === "string" && /^data:/i.test(url))
  ) {
    meta = {
      ...meta,
      userPrompt: { ...meta.userPrompt, imageUrls: promptUrls.map(stripUrl) },
    };
  }

  if (!changed) return message;
  const next = { ...message };
  if (contentParams !== undefined) next.contentParams = contentParams;
  if (meta !== message.meta) next.meta = meta;
  return next;
}

/** Keep the shape of a data URL and its size, but not the base64. */
function __deepsandRedactDataUrl(value) {
  const comma = value.indexOf(",");
  if (comma < 0) return value;
  return `${value.slice(0, comma + 1)}[base64 omitted: ${value.length} chars]`;
}

function __deepsandStripCompactedLine(line) {
  if (!line.trim()) return { text: line, changed: false };
  try {
    const parsed = JSON.parse(line);
    const next = __deepsandStripCompactedMessage(parsed);
    if (next === parsed) return { text: line, changed: false };
    const text = JSON.stringify(next);
    return { text, changed: text !== line };
  } catch {
    // A line that is not JSON is left exactly as it was; a damaged line is not this
    // patch's to repair.
    return { text: line, changed: false };
  }
}

/**
 * Stream one JSONL file through the transform and replace it atomically.
 *
 * The file is read in 1 MiB chunks and one line is decoded at a time. A 355 MB session
 * therefore does not become a 355 MB string plus a parsed object graph before the compacted
 * filter can run. A temp file is synced and renamed only when a line changed; the original
 * remains untouched if anything fails.
 */
function __deepsandStripCompactedSessionFile(file, api) {
  const { fs16, crypto3 } = api;
  const stat = fs16.statSync(file);
  if (!stat.isFile() || stat.size === 0) return false;
  const temp = `${file}.${crypto3.randomUUID()}.tmp`;
  const input = fs16.openSync(file, "r");
  let output = 0;
  let changed = false;
  const buffer = Buffer.allocUnsafe(1024 * 1024);
  const decoder = new TextDecoder("utf-8");
  let pending = "";
  try {
    output = fs16.openSync(temp, "w", 0o600);
    while (true) {
      const read = fs16.readSync(input, buffer, 0, buffer.length, null);
      if (read === 0) break;
      pending += decoder.decode(buffer.subarray(0, read), { stream: true });
      let newline;
      while ((newline = pending.indexOf("\n")) >= 0) {
        const line = pending.slice(0, newline);
        pending = pending.slice(newline + 1);
        const result = __deepsandStripCompactedLine(line);
        if (result.changed) changed = true;
        fs16.writeSync(output, `${result.text}\n`);
      }
    }
    pending += decoder.decode();
    if (pending.length > 0) {
      const result = __deepsandStripCompactedLine(pending);
      if (result.changed) changed = true;
      fs16.writeSync(output, result.text);
    }
    if (changed) fs16.fsyncSync(output);
  } catch (error) {
    try {
      fs16.closeSync(input);
    } catch {}
    try {
      if (output) fs16.closeSync(output);
    } catch {}
    try {
      fs16.rmSync(temp, { force: true });
    } catch {}
    throw error;
  }

  fs16.closeSync(input);
  fs16.closeSync(output);
  if (!changed) {
    fs16.rmSync(temp, { force: true });
    return false;
  }
  try {
    fs16.chmodSync(temp, stat.mode & 0o777);
  } catch {}
  fs16.renameSync(temp, file);
  return true;
}

/**
 * One-time migration of sessions written before this image existed. The marker is only
 * written when every project directory could be read; a transient filesystem error retries
 * on the next start rather than silently leaving the large sessions behind.
 */
function __deepsandMigrateCompactedSessions(api) {
  const { fs16, path16, os7 } = api;
  const marker = path16.join(os7.homedir(), ".deepcode", ".deepsand-session-images-v1");
  try {
    if (fs16.existsSync(marker)) return;
  } catch {
    return;
  }
  const root = path16.join(os7.homedir(), ".deepcode", "projects");
  let exists = true;
  try {
    exists = fs16.existsSync(root);
  } catch {
    exists = false;
  }
  if (!exists) {
    try {
      fs16.mkdirSync(path16.dirname(marker), { recursive: true });
      fs16.writeFileSync(marker, "v1\n");
    } catch {}
    return;
  }

  let ok = true;
  try {
    for (const project of fs16.readdirSync(root, { withFileTypes: true })) {
      if (!project.isDirectory()) continue;
      const dir = path16.join(root, project.name);
      let entries;
      try {
        entries = fs16.readdirSync(dir, { withFileTypes: true });
      } catch {
        ok = false;
        continue;
      }
      for (const entry of entries) {
        if (!entry.isFile() || !entry.name.endsWith(".jsonl")) continue;
        try {
          __deepsandStripCompactedSessionFile(path16.join(dir, entry.name), api);
        } catch {
          ok = false;
        }
      }
    }
  } catch {
    ok = false;
  }
  if (ok) {
    try {
      fs16.mkdirSync(path16.dirname(marker), { recursive: true });
      fs16.writeFileSync(marker, "v1\n");
    } catch {}
  }
}

/**
 * Persist a ReadImage payload next to the session and return its file URL.
 *
 * `handleReadImageTool` already has `context.sessionId` and `context.projectRoot`, and the
 * project code is the same one `getProjectStorage()` uses. The session-images directory is
 * also in `getReadPermissionExemptPaths`, so the CLI can read what it wrote. If anything
 * fails, the old data URL is returned: an image the model can see is more important than a
 * smaller session file.
 */
function __deepsandPersistReadImage(filePath, image, context, api) {
  const fallback = `data:${image.mediaType};base64,${image.data.toString("base64")}`;
  try {
    const sessionId = context && typeof context.sessionId === "string" ? context.sessionId : "";
    const projectRoot = context && typeof context.projectRoot === "string" ? context.projectRoot : "";
    if (!sessionId || !projectRoot) return fallback;
    const { fs16, path16, os7, crypto3, getProjectCode, pathToFileURL } = api;
    const dir = path16.join(
      os7.homedir(),
      ".deepcode",
      "projects",
      getProjectCode(projectRoot),
      "images",
      sessionId,
    );
    fs16.mkdirSync(dir, { recursive: true });
    const extension =
      image.mediaType === "image/png"
        ? ".png"
        : image.mediaType === "image/jpeg"
          ? ".jpg"
          : image.mediaType === "image/webp"
            ? ".webp"
            : image.mediaType === "image/gif"
              ? ".gif"
              : ".bin";
    const target = path16.join(dir, `${crypto3.randomUUID()}${extension}`);
    fs16.writeFileSync(target, image.data, { flag: "wx", mode: 384 });
    return pathToFileURL(target).href;
  } catch {
    return fallback;
  }
}

const HELPER_BLOCK = `/* ${HELPER_MARKER}. Compacted messages are never sent, so their image bytes
   are dead weight; existing sessions are migrated once at startup, one line at a time, and
   new compacted messages are stripped by the compaction path. ReadImage payloads and
   request dumps are kept out of the session file and error.log respectively. */
const __deepsandSessionImagesApi = { fs16, path16, os7, crypto3, getProjectCode, pathToFileURL };
${__deepsandStripCompactedMessage.toString()}
${__deepsandRedactDataUrl.toString()}
${__deepsandStripCompactedLine.toString()}
${__deepsandStripCompactedSessionFile.toString()}
${__deepsandMigrateCompactedSessions.toString()}
${__deepsandPersistReadImage.toString()}
__deepsandMigrateCompactedSessions(__deepsandSessionImagesApi);`;

function fail(message) {
  console.error(`deepsand: patch-deepcode-session-images: ${message}`);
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
 * Every JavaScript file the CLI entry point can load, transitively. The package ships stale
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
    for (const match of source.matchAll(/[\"'`](\.{1,2}\/[^\"'`\n]+?\.(?:mjs|cjs|js))[\"'`]/g)) {
      queue.push(resolve(dirname(file), match[1]));
    }
  }
  return files;
}

function carrying(entry) {
  const files = bundleFiles(entry).filter(
    ({ source }) =>
      source.includes(HELPER_MARKER) ||
      (source.includes(FUNCTION_ANCHOR) && source.includes(COMPACT_ANCHOR)),
  );
  if (files.length === 0) {
    refuse("could not find DeepCode's compaction or ReadImage code; the bundle shape changed");
  }
  return files;
}

function assertOnce(source, anchor, label) {
  const matches = source.split(anchor).length - 1;
  if (matches !== 1) {
    refuse(`expected one ${label}, found ${matches}`);
  }
}

function syntaxCheck(source, file) {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-session-images-syntax-"));
  const target = join(dir, "chunk.mjs");
  try {
    writeFileSync(target, source);
    try {
      execFileSync(process.execPath, ["--check", target], { stdio: "pipe" });
    } catch (error) {
      const stderr = error && error.stderr ? error.stderr.toString("utf8") : String(error);
      refuse(`${file}: patched JavaScript does not parse: ${stderr}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function writeAtomically(file, contents) {
  const mode = statSync(file).mode;
  const staging = `${file}.deepsand-session-images`;
  writeFileSync(staging, contents);
  try {
    chmodSync(staging, mode);
  } catch {}
  renameSync(staging, file);
}

function checkFile(file) {
  const source = readFileSync(file, "utf8");
  for (const marker of [HELPER_MARKER, COMPACT_MARKER, READIMAGE_MARKER, HYDRATE_MARKER, LOG_MARKER]) {
    if (!source.includes(marker)) refuse(`${file}: missing ${marker}`);
  }
  for (const patched of [
    COMPACT_PATCHED,
    FOLLOW_UP_PATCHED,
    FUNCTION_PATCHED,
    URL_PATCHED,
    "__deepsandPersistReadImage(",
    "__deepsandRedactDataUrl(val)",
    "hydratedParams",
  ]) {
    if (!source.includes(patched)) refuse(`${file}: missing the patched form ${patched}`);
  }
  for (const [upstream, label] of [
    [COMPACT_ANCHOR, "compaction assignment"],
    [FOLLOW_UP_ANCHOR, "ReadImage follow-up"],
    [FUNCTION_ANCHOR, "ReadImage follow-up function"],
    [RETURN_ANCHOR, "request image return"],
    [LOG_ANCHOR, "error logger request walk"],
  ]) {
    if (source.includes(upstream)) refuse(`${file}: upstream ${label} was left behind`);
  }
  syntaxCheck(source, file);
}

/** Patch one bundle. Returns true when it changed, false when it was already patched. */
function applyFile(file) {
  const source = readFileSync(file, "utf8");
  if (source.includes(HELPER_MARKER)) {
    checkFile(file);
    return false;
  }

  for (const [anchor, label] of [
    [CRYPTO_IMPORT, "crypto import"],
    [COMPACT_ANCHOR, "compaction assignment"],
    [FOLLOW_UP_ANCHOR, "ReadImage follow-up"],
    [FUNCTION_ANCHOR, "ReadImage follow-up function"],
    [RETURN_ANCHOR, "request image return"],
    [LOG_ANCHOR, "error logger request walk"],
  ]) {
    assertOnce(source, anchor, label);
  }

  let next = source.replace(CRYPTO_IMPORT, `${CRYPTO_IMPORT}\n\n${HELPER_BLOCK}`);
  next = next.replace(COMPACT_ANCHOR, `/* ${COMPACT_MARKER} */\n        ${COMPACT_PATCHED}`);
  next = next.replace(FOLLOW_UP_ANCHOR, FOLLOW_UP_PATCHED);
  next = next.replace(FUNCTION_ANCHOR, FUNCTION_PATCHED);

  // The same data-URL shape also appears in `attachPromptImagesForRequest`, where it is
  // the correct request-time hydration. Patch only the ReadImage follow-up function; a
  // global replace would break prompt images.
  const readImageStart = next.indexOf(FUNCTION_PATCHED);
  const readImageEnd = next.indexOf(
    '__name(buildImageFollowUpMessage, "buildImageFollowUpMessage");',
    readImageStart,
  );
  if (readImageStart < 0 || readImageEnd < 0) {
    refuse("could not find the ReadImage follow-up function boundaries");
  }
  const readImageBody = next.slice(readImageStart, readImageEnd);
  const urlMatches = readImageBody.split(URL_ANCHOR).length - 1;
  if (urlMatches !== 1) {
    refuse(`expected one ReadImage data URL in its function, found ${urlMatches}`);
  }
  const patchedBody = readImageBody.replace(
    URL_ANCHOR,
    `/* ${READIMAGE_MARKER} */\n          ${URL_PATCHED}`,
  );
  next = next.slice(0, readImageStart) + patchedBody + next.slice(readImageEnd);
  next = next.replace(RETURN_ANCHOR, RETURN_PATCHED);
  next = next.replace(LOG_ANCHOR, LOG_PATCHED);
  syntaxCheck(next, file);
  writeAtomically(file, next);
  return true;
}

function argumentValue(flag) {
  const index = process.argv.indexOf(flag);
  if (index < 0) return null;
  const value = process.argv[index + 1];
  return value && !value.startsWith("--") ? value : null;
}

function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), "deepsand-session-images-test-"));
  try {
    const activeImage = "data:image/png;base64,QUJD";
    const compacted = __deepsandStripCompactedMessage({
      id: "m1",
      compacted: true,
      contentParams: [{ type: "image_url", image_url: { url: activeImage } }],
      meta: { userPrompt: { imageUrls: [activeImage] } },
    });
    const compactedText = JSON.stringify(compacted);
    if (compactedText.includes("QUJD")) refuse("a compacted image payload survived the strip");
    if (!compactedText.includes("Image omitted")) refuse("the compacted image left no placeholder");
    if (!Array.isArray(compacted.contentParams) || compacted.contentParams[0].type !== "text") {
      refuse("the compacted content part did not become text");
    }

    const active = {
      id: "m2",
      compacted: false,
      contentParams: [{ type: "image_url", image_url: { url: activeImage } }],
    };
    if (__deepsandStripCompactedMessage(active) !== active) {
      refuse("an active message was rewritten");
    }

    const redacted = __deepsandRedactDataUrl("data:image/png;base64,QUJD");
    if (redacted.includes("QUJD") || !redacted.includes("base64 omitted")) {
      refuse("the error-log data URL was not redacted");
    }

    const project = join(dir, "projects", "project");
    fsNs.mkdirSync(project, { recursive: true });
    const session = join(project, "session.jsonl");
    fsNs.writeFileSync(
      session,
      `${JSON.stringify({
        id: "m1",
        compacted: true,
        contentParams: [{ type: "image_url", image_url: { url: activeImage } }],
      })}\n${JSON.stringify(active)}\n`,
    );
    const api = { fs16: fsNs, crypto3: cryptoNs };
    if (!__deepsandStripCompactedSessionFile(session, api)) {
      refuse("the migration reported no change for a session with a compacted image");
    }
    const migrated = fsNs.readFileSync(session, "utf8").split("\n");
    if (migrated[0].includes("QUJD")) refuse("the compacted line still carries base64");
    if (!migrated[1].includes("QUJD")) refuse("the active line lost its image");
    if (__deepsandStripCompactedSessionFile(session, api)) {
      refuse("the migration changed an already-migrated file");
    }

    const imageApi = {
      fs16: fsNs,
      path16: pathNs,
      os7: { homedir: () => dir },
      crypto3: cryptoNs,
      getProjectCode: () => "project",
      pathToFileURL,
    };
    const url = __deepsandPersistReadImage(
      "x",
      { mediaType: "image/png", data: Buffer.from("abc") },
      { sessionId: "session", projectRoot: "/workspace" },
      imageApi,
    );
    if (!url.startsWith("file:")) refuse("ReadImage was not externalized");
    const bytes = fsNs.readFileSync(fileURLToPath(url));
    if (!bytes.equals(Buffer.from("abc"))) refuse("the externalized ReadImage bytes differ");

    const fixture = join(dir, "fixture.mjs");
    writeFileSync(
      fixture,
      `#!/usr/bin/env node
import * as fs16 from "fs";
import * as path16 from "path";
import * as os7 from "os";
import * as crypto3 from "crypto";
import { pathToFileURL } from "url";
function getProjectCode(root) { return root; }
function truncateContent(value) { return value.slice(0, 100); }
function fixture(message) {
  const marked = selectedIds.has(message.id) ? { ...message, compacted: true, updateTime: now } : message;
  return marked;
}
function follow(filePath, image) {
  return { followUpMessages: [buildImageFollowUpMessage(filePath, image)], };
}
function buildImageFollowUpMessage(filePath, image) {
  return {
    contentParams: [
      {
        type: "image_url",
        image_url: {
          ${URL_ANCHOR}
        },
      },
    ],
  };
}
__name(buildImageFollowUpMessage, "buildImageFollowUpMessage");
async function attach() {
  const contentParams = [];
  const params = [];
        return contentParams.length || params.length ? { ...message, contentParams } : message;
}
function sanitizeRequestPayload(request) {
  function walk(value) {
    if (!value || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map(walk);
    const result = {};
    for (const [key, val] of Object.entries(value)) {
${LOG_ANCHOR}
    }
    return result;
  }
  return walk(request);
}
`,
    );
    if (!applyFile(fixture)) refuse("the fixture was not patched");
    checkFile(fixture);
    const once = readFileSync(fixture, "utf8");
    if (applyFile(fixture)) refuse("a second apply changed the fixture");
    if (readFileSync(fixture, "utf8") !== once) refuse("the second apply rewrote the fixture");

    const unknown = join(dir, "unknown.mjs");
    writeFileSync(unknown, "const x = 1;\n");
    let refused = false;
    try {
      applyFile(unknown);
    } catch {
      refused = true;
    }
    if (!refused) refuse("an unrecognised bundle was patched anyway");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const mode = process.argv[2];
if (mode === "--self-test") {
  selfTest();
  console.log("patch-deepcode-session-images: self-test passed");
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
    console.log("patch-deepcode-session-images: already patched");
  }
} else {
  fail("usage: --apply | --check | --self-test [--file /path/to/cli.js]");
}
