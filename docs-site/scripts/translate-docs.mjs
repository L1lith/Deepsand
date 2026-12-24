/**
 * Regenerate the translated documentation pages.
 *
 * English Markdown in `docs-site/` is the source. This script writes one tree
 * per locale under `docs-site/<code>/` and the small label map the VitePress
 * configuration reads. Code fences, inline code, link targets and product names
 * are protected before anything is translated, so a translation cannot break a
 * command, a relative link or a brand name.
 *
 * Hand-written corrections belong in OVERRIDES below. They are applied after
 * the translator and before validation, so they survive every regeneration.
 * A path or line that no longer exists in the English source fails the run
 * instead of silently disappearing.
 *
 * Usage:
 *   npm run docs:translate
 *   DOCS_TRANSLATE_PAGES=download.md npm run docs:translate
 *   DOCS_TRANSLATE_LANGS=es npm run docs:translate
 *   npm run docs:check            # validate overrides without calling the translator
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { dump as yamlDump, load as yamlLoad } from "js-yaml";

const here = path.dirname(fileURLToPath(import.meta.url));
const siteRoot = path.resolve(here, "..");

const languages = [
  { code: "zh", target: "zh-CN" },
  { code: "hi", target: "hi" },
  { code: "es", target: "es" },
  { code: "ar", target: "ar" },
  { code: "fr", target: "fr" },
  { code: "ru", target: "ru" },
  { code: "ja", target: "ja" },
  { code: "ko", target: "ko" },
  { code: "vi", target: "vi" },
  { code: "pt", target: "pt" },
  { code: "id", target: "id" },
  { code: "bn", target: "bn" },
  { code: "sw", target: "sw" },
  { code: "ha", target: "ha" },
  { code: "yo", target: "yo" },
  { code: "am", target: "am" },
];

const allPages = [
  "index.md",
  "download.md",
  "guide/what-is-deepsand.md",
  "guide/deepseek-api.md",
  "guide/deepcode-terminal.md",
  "guide/getting-started.md",
  "guide/desktop.md",
  "guide/security.md",
  "guide/for-developers.md",
  "guide/faq.md",
];
const requestedPages = (process.env.DOCS_TRANSLATE_PAGES ?? "")
  .split(",")
  .map((page) => page.trim())
  .filter(Boolean);
const pages = requestedPages.length
  ? allPages.filter((page) => requestedPages.includes(page))
  : allPages;
if (pages.length === 0) {
  throw new Error("DOCS_TRANSLATE_PAGES named no known page");
}

const requestedLanguages = (process.env.DOCS_TRANSLATE_LANGS ?? "")
  .split(",")
  .map((code) => code.trim())
  .filter(Boolean);
const unknownLanguages = requestedLanguages.filter(
  (code) => !languages.some((language) => language.code === code),
);
if (unknownLanguages.length > 0) {
  const sourceNote = unknownLanguages.includes("en")
    ? ' ("en" is the source language and is not generated)'
    : "";
  throw new Error(
    `DOCS_TRANSLATE_LANGS named unknown language: ${unknownLanguages.join(", ")}${sourceNote}`,
  );
}
const selectedLanguages = requestedLanguages.length
  ? languages.filter((language) => requestedLanguages.includes(language.code))
  : languages;

const labels = {
  siteDescription: "Learn what Deepsand does, how it keeps your files private, and how to get started.",
  navDownload: "Download",
  navWhatIs: "What is Deepsand?",
  navApiKey: "Get an API key",
  navDesktop: "Desktop features",
  navGuide: "Guide",
  navSecurity: "Security",
  navDevelopers: "Under the hood",
  navFaq: "FAQ",
  navMore: "More",
  whatIsDeepsand: "What is Deepsand?",
  gettingStarted: "Getting started",
  sidebarDesktop: "Desktop features",
  sidebarTerminal: "Using the DeepCode terminal",
  security: "How the sandbox works",
  forDevelopers: "Under the hood",
  faq: "Frequently asked questions",
  downloadDetected: "Detected system:",
  downloadYourSystem: "your system",
  downloadNotRight: "Not right? Choose another system below.",
  downloadWindows: "Windows",
  downloadMacos: "macOS",
  downloadLinux: "Linux",
  downloadOsLabel: "Operating system",
  downloadLooking: "Looking up the latest release…",
  downloadCouldNotLoad: "The latest release could not be loaded.",
  downloadOpenReleases: "Open GitHub releases",
  downloadLatest: "Latest release:",
  downloadReleaseNotes: "Release notes",
  downloadNoBuild: "There is no download for this system in the latest release.",
  downloadFootnote: "The latest published release is used. If a build is still in progress, see",
  downloadAllReleases: "all releases",
  downloadWindowsInstaller: "Windows installer",
  downloadWindowsMsi: "Windows MSI package",
  downloadMacAppleSilicon: "macOS · Apple Silicon",
  downloadMacIntel: "macOS · Intel",
  downloadLinuxAppImage: "Linux AppImage",
  downloadLinuxAppImageArm: "Linux AppImage · ARM64",
  downloadDebian: "Debian / Ubuntu package",
  downloadDebianArm: "Debian / Ubuntu package · ARM64",
  downloadRpm: "Fedora / RPM package",
  downloadRpmArm: "Fedora / RPM package · ARM64",
  outlineTitle: "On this page",
  lastUpdated: "Last updated",
  prev: "Previous page",
  next: "Next page",
  darkModeSwitchLabel: "Appearance",
  sidebarMenuLabel: "Menu",
  returnToTopLabel: "Return to top",
  langMenuLabel: "Change language",
  notFoundTitle: "Page not found",
  notFoundQuote: "The page you are looking for does not exist.",
  notFoundLinkLabel: "Go to home",
  footerMessage: "Deepsand documentation.",
};

/**
 * Hand-written corrections for machine translations.
 *
 * These are applied after the translator and before the page is validated, so
 * they survive every regeneration. A locale page is generated output: edit this
 * map, never `docs-site/<locale>/...`.
 *
 * Shape:
 *   OVERRIDES[locale] = {
 *     pages: {
 *       [relative]: {
 *         frontmatter: { "hero.tagline": "...", "features.0.title": "..." },
 *         lines: { "The exact English source line": "The localized line" },
 *       },
 *     },
 *     labels: { navDownload: "..." },
 *   }
 *
 * `frontmatter` paths are dot-separated and may contain array indices. `lines`
 * keys are compared with the exact English source line, including any Markdown
 * prefix. A missing path, an unmatched line, an unknown page or label, or a line
 * inside a code fence is an error rather than a silent no-op. A path that still
 * exists keeps applying when the English sentence changes, so review the
 * override when the source text is revised.
 */
const OVERRIDES = {
  es: {
    pages: {
      "index.md": {
        frontmatter: {
          "hero.tagline":
            "Deepsand brinda a un asistente de codificación de IA su propio espacio de trabajo privado y seguro. Puede ver el proyecto que elijas, pedir permiso antes de acceder a cualquier otra cosa y dejar el resto de tus archivos en paz.",
        },
      },
    },
  },
  yo: {
    pages: {
      "guide/faq.md": {
        lines: {
          "### What are HTML previews and image display?":
            "### Kini awọn awotẹlẹ HTML ati ifihan aworan?",
        },
      },
    },
  },
};

const PROTECTED = [
  "Docker Desktop",
  "Cloudflare Pages",
  "Apple Silicon",
  "AppImage",
  "Debian",
  "Ubuntu",
  "Fedora",
  "ARM64",
  "Intel",
  "DeepCode CLI",
  "DeepCode",
  "Deepsand",
  "Docker Engine",
  "Dockerfile",
  "VitePress",
  "GitHub",
  "Windows",
  "macOS",
  "Linux",
  "Node.js",
  "Docker",
  "Rust",
  "WSL",
  "MCP",
  "API",
  "CLI",
  "JSON",
  "npm",
  "cargo",
  "MSI",
  "EXE",
  "RPM",
].sort((a, b) => b.length - a.length);

function protect(value) {
  const tokens = [];
  let text = value.replace(/`[^`]*`/g, (whole) => {
    const token = `@@C${tokens.length}@@`;
    tokens.push([token, whole]);
    return token;
  });
  // Vue components and HTML tags are markup, not prose. Translating
  // `<DownloadPicker />` into another language makes the page fail to render.
  //
  // The `\/?` is load-bearing. This used to match only opening tags, so a paired component
  // such as `<AppScreenshot>...</AppScreenshot>` kept its opening tag and had its *closing*
  // tag sent to the translator -- which produced `</应用程序屏幕截图>` in Chinese and
  // `</アプリのスクリーンショット>` in Japanese, in nine locales, because the docs had never
  // used a tag with a closing half before. `assertTagsSurvived` below now fails the run
  // instead of writing pages that cannot render.
  text = text.replace(/<\/?[A-Za-z][^>]*>/g, (whole) => {
    const token = `@@T${tokens.length}@@`;
    tokens.push([token, whole]);
    return token;
  });
  for (const term of PROTECTED) {
    const escaped = term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    text = text.replace(new RegExp(`\\b${escaped}\\b`, "g"), () => {
      const token = `@@B${tokens.length}@@`;
      tokens.push([token, term]);
      return token;
    });
  }
  return { text, tokens };
}

function extractLinks(value) {
  const links = [];
  const text = value.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (whole, label, url) => {
    const token = `@@L${links.length}@@`;
    links.push({ token, label, url });
    return token;
  });
  return { text, links };
}

function extractEmphasis(value) {
  const emphasis = [];
  const text = value.replace(/\*\*([^*]+)\*\*/g, (whole, label) => {
    const token = `@@E${emphasis.length}@@`;
    emphasis.push({ token, label });
    return token;
  });
  return { text, emphasis };
}

function restore(value, tokens) {
  let text = repairTokens(value);
  for (const [token, original] of tokens) {
    text = text.replace(new RegExp(token.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "g"), original);
  }
  return text;
}

function repairTokens(value) {
  return value
    // Engine output can include zero-width spaces inside a placeholder; they
    // survive as invisible corruption and stop an exact token replacement.
    .replace(/[\u200B-\u200D\u2060\uFEFF]/g, "")
    .replace(/@@\s*([CTBLEU])\s*(\d+)\s*@@/gi, (_, type, index) => {
      return `@@${type.toUpperCase()}${index}@@`;
    });
}

function cleanRestored(value) {
  return repairTokens(value).replace(/@@[CTBLEU]\d+@@/gi, "").trim();
}

/**
 * Resolve a dot path to its parent object/array and final key.
 *
 * Applied to frontmatter only. Array segments are numeric indices, so
 * `features.0.title` and `hero.actions.1.text` work.
 */
function frontmatterParent(root, dotted, where) {
  const parts = dotted.split(".");
  let node = root;
  for (const part of parts.slice(0, -1)) {
    const next = Array.isArray(node) ? node[Number(part)] : node?.[part];
    if (next === undefined || next === null) {
      throw new Error(`${where}: no frontmatter path "${dotted}"`);
    }
    node = next;
  }
  return { node, key: parts[parts.length - 1] };
}

function getFrontmatterPath(root, dotted, where) {
  const { node, key } = frontmatterParent(root, dotted, where);
  if (Array.isArray(node)) {
    const index = Number(key);
    if (!Number.isInteger(index) || index < 0 || index >= node.length) {
      throw new Error(`${where}: no frontmatter path "${dotted}"`);
    }
    return node[index];
  }
  if (typeof node !== "object" || node === null || !(key in node)) {
    throw new Error(`${where}: no frontmatter path "${dotted}"`);
  }
  return node[key];
}

function assertFrontmatterPath(root, dotted, where) {
  getFrontmatterPath(root, dotted, where);
}

function setFrontmatterPath(root, dotted, value, where) {
  const { node, key } = frontmatterParent(root, dotted, where);
  if (Array.isArray(node)) {
    const index = Number(key);
    if (!Number.isInteger(index) || index < 0 || index >= node.length) {
      throw new Error(`${where}: no frontmatter path "${dotted}"`);
    }
    node[index] = value;
    return;
  }
  if (typeof node !== "object" || node === null || !(key in node)) {
    throw new Error(`${where}: no frontmatter path "${dotted}"`);
  }
  node[key] = value;
}

const TRANSLATE_ATTEMPTS = 5;
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const TOKEN_RE = /@@[CTBLEU]\d+@@/gi;
const tokensIn = (value) =>
  (String(value).match(TOKEN_RE) ?? []).map((token) => token.toUpperCase());
const MAX_BATCH_CHARS = 160;
const MAX_BATCH_TOKENS = 1;

/**
 * Long lines and runs of several placeholders are where the endpoint starts mangling tokens.
 * Split at sentence boundaries first, then at clause punctuation when a sentence still carries
 * more than one placeholder. Most clauses then hold at most one placeholder.
 */
function splitTranslationChunks(value) {
  if (value.length <= MAX_BATCH_CHARS && tokensIn(value).length <= MAX_BATCH_TOKENS) {
    return [value];
  }
  const sentences = value.split(/(?<=[.!?])\s+/).filter(Boolean);
  const chunks = [];
  for (const sentence of sentences) {
    if (sentence.length <= MAX_BATCH_CHARS && tokensIn(sentence).length <= MAX_BATCH_TOKENS) {
      chunks.push(sentence);
      continue;
    }
    const clauses = sentence.split(/(?<=[,;:])\s+/).filter(Boolean);
    chunks.push(...(clauses.length > 1 ? clauses : [sentence]));
  }
  return chunks.length > 0 ? chunks : [value];
}


function tokenIntegrityOk(source, translated) {
  const expected = tokensIn(source);
  const expectedSet = new Set(expected);
  const actual = tokensIn(translated);
  const missing = expected.some((token) => !actual.includes(token));
  const unexpected = actual.some((token) => !expectedSet.has(token));
  const stripped = translated.replace(/@@[CTBLEU]\d+@@/gi, "");
  const malformed = /@@?[CTBLEU]\d+(?:@@?)?/i.test(stripped);
  return !(missing || unexpected || malformed);
}

async function requestRaw(values, target, attempt = 0) {
  const params = new URLSearchParams({ client: "dict-chrome-ex", sl: "en", tl: target });
  for (const value of values) params.append("q", value);
  const response = await fetch(`https://clients5.google.com/translate_a/t?${params}`, {
    headers: { "user-agent": "Mozilla/5.0 Deepsand docs translation" },
  });
  if (!response.ok) {
    if (attempt < TRANSLATE_ATTEMPTS) {
      await pause(1000 * (attempt + 1));
      return requestRaw(values, target, attempt + 1);
    }
    throw new Error(`translation failed for ${target}: HTTP ${response.status}`);
  }
  let payload;
  try {
    payload = await response.json();
  } catch {
    if (attempt < TRANSLATE_ATTEMPTS) {
      await pause(1000 * (attempt + 1));
      return requestRaw(values, target, attempt + 1);
    }
    throw new Error(`translation returned invalid JSON for ${target}`);
  }
  if (!Array.isArray(payload) || payload.length !== values.length) {
    if (attempt < TRANSLATE_ATTEMPTS) {
      await pause(1000 * (attempt + 1));
      return requestRaw(values, target, attempt + 1);
    }
    throw new Error(`translation shape changed for ${target}`);
  }
  const translated = payload.map((value) => repairTokens(String(value).trim()));
  // The endpoint rate-limits by returning HTTP 200 with empty strings. Writing those made
  // pages with blank bold labels and missing sections; retry the batch instead of accepting it.
  const emptied = values.findIndex(
    (value, index) => String(value).trim() !== "" && translated[index] === "",
  );
  if (emptied !== -1) {
    if (attempt < TRANSLATE_ATTEMPTS) {
      await pause(1000 * (attempt + 1));
      return requestRaw(values, target, attempt + 1);
    }
    throw new Error(
      `translation returned an empty value for ${target}: ${JSON.stringify(values[emptied])}`,
    );
  }
  return translated;
}

/**
 * Last-resort translation that never shows a placeholder to the engine: keep each token in
 * place and translate only the plain-text gaps between them. Used only for a target that
 * keeps mangling a placeholder even after a retry; grammar can be less fluent, but code
 * spans, links and product names stay exact.
 */
async function translateTokenSplit(value, target) {
  const parts = value.split(/(@@[CTBLEU]\d+@@)/gi);
  const output = [];
  for (const part of parts) {
    if (!part) continue;
    if (/^@@[CTBLEU]\d+@@$/i.test(part)) {
      output.push(part);
      continue;
    }
    const core = part.trim();
    if (!core || !/[A-Za-z]/.test(core)) {
      output.push(part);
      continue;
    }
    const start = part.indexOf(core);
    const lead = part.slice(0, start);
    const trail = part.slice(start + core.length);
    const [translated] = await requestRaw([core], target);
    output.push(`${lead}${translated}${trail}`);
    await pause(40);
  }
  return output.join("");
}

async function requestBatch(values, target) {
  const translated = await requestRaw(values, target);
  for (let index = 0; index < values.length; index += 1) {
    if (tokenIntegrityOk(values[index], translated[index])) continue;
    // One retry alone with its full context, then a token-free split as the safe fallback.
    const [retried] = await requestRaw([values[index]], target);
    if (tokenIntegrityOk(values[index], retried)) {
      translated[index] = retried;
      continue;
    }
    translated[index] = await translateTokenSplit(values[index], target);
    if (!tokenIntegrityOk(values[index], translated[index])) {
      throw new Error(
        `translation corrupted a protected token for ${target}: ${JSON.stringify(translated[index])}`,
      );
    }
  }
  return translated;
}

async function translate(values, target) {
  const result = new Array(values.length);
  const splitPieces = new Map();
  const batches = [];
  const individual = [];
  const assign = (valueIndex, pieceIndex, text) => {
    const pieces = splitPieces.get(valueIndex);
    if (pieces) pieces[pieceIndex] = text;
    else result[valueIndex] = text;
  };
  for (let valueIndex = 0; valueIndex < values.length; valueIndex += 1) {
    const chunks = splitTranslationChunks(values[valueIndex]);
    if (chunks.length > 1) {
      splitPieces.set(valueIndex, new Array(chunks.length).fill(""));
    }
    chunks.forEach((chunk, pieceIndex) => {
      if (!chunk.trim()) {
        assign(valueIndex, pieceIndex, chunk);
        return;
      }
      const item = { valueIndex, pieceIndex, value: chunk };
      if (chunk.length > MAX_BATCH_CHARS || tokensIn(chunk).length > MAX_BATCH_TOKENS) {
        individual.push(item);
      } else {
        batches.push(item);
      }
    });
  }
  for (const item of individual) {
    const [translated] = await requestBatch([item.value], target);
    assign(item.valueIndex, item.pieceIndex, translated);
    await pause(80);
  }
  for (let start = 0; start < batches.length; start += 10) {
    if (start > 0) await pause(200);
    const batch = batches.slice(start, start + 10);
    const translated = await requestBatch(
      batch.map((item) => item.value),
      target,
    );
    batch.forEach((item, offset) => {
      assign(item.valueIndex, item.pieceIndex, translated[offset]);
    });
  }
  for (const [valueIndex, pieces] of splitPieces) {
    result[valueIndex] = pieces.join(" ");
  }
  return result;
}

const SKIP_FRONTMATTER_KEYS = new Set(["layout", "link", "image", "icon", "theme", "lang", "dir"]);

function splitFrontmatter(source) {
  const match = source.match(/^---\n([\s\S]*?)\n---\n/);
  if (!match) return { fields: {}, body: source };
  return { fields: yamlLoad(match[1]) ?? {}, body: source.slice(match[0].length) };
}

/**
 * The body lines the translator will actually consider.
 *
 * Used to reject an override that points at a code fence or a `<script>` block
 * before any network call. It deliberately does not apply the "has an ASCII
 * letter" rule, because an override may legitimately target a line of
 * punctuation or numbers.
 */
function translatableLines(body) {
  const result = new Set();
  let inFence = false;
  let inScript = false;
  for (const line of body.split("\n")) {
    if (/^<script\b/i.test(line)) {
      inScript = true;
      continue;
    }
    if (inScript) {
      if (/<\/script>/i.test(line)) inScript = false;
      continue;
    }
    if (/^```/.test(line)) {
      inFence = !inFence;
      continue;
    }
    if (!inFence) result.add(line);
  }
  return result;
}

function collectFrontmatterStrings(value, key, holder, sink) {
  if (typeof value === "string") {
    if (holder && key && !SKIP_FRONTMATTER_KEYS.has(key)) sink.push({ holder, key, value });
    return;
  }
  if (Array.isArray(value)) {
    value.forEach((item, index) => collectFrontmatterStrings(item, key, value, sink));
    return;
  }
  if (value && typeof value === "object") {
    for (const [childKey, child] of Object.entries(value)) {
      collectFrontmatterStrings(child, childKey, value, sink);
    }
  }
}

async function translateFrontmatter(fields, target) {
  const entries = [];
  collectFrontmatterStrings(fields, "", null, entries);
  if (entries.length === 0) return fields;
  const protections = entries.map((entry) => protect(entry.value));
  const translated = await translate(
    protections.map((entry) => entry.text),
    target,
  );
  entries.forEach((entry, index) => {
    let restored = cleanRestored(
      restore(translated[index], protections[index].tokens),
    );
    // A title that loses the product name is a broken title, not a translation.
    if (
      entry.key === "title" &&
      entry.value.includes("Deepsand") &&
      !restored.includes("Deepsand")
    ) {
      restored = `${restored} Deepsand`;
    }
    entry.holder[entry.key] = restored;
  });
  return fields;
}

async function translatePage(source, language, relative) {
  const { code, target } = language;
  const pageOverride = OVERRIDES[code]?.pages?.[relative];
  const { fields, body } = splitFrontmatter(source);
  const translatedFields = await translateFrontmatter(fields, target);

  for (const [dotted, value] of Object.entries(pageOverride?.frontmatter ?? {})) {
    setFrontmatterPath(translatedFields, dotted, value, `${code}/${relative}`);
  }

  const lines = body.split("\n");
  const plan = [];
  const allLinks = [];
  const allEmphasis = [];
  let inFence = false;
  let inScript = false;
  const lineOverrides = pageOverride?.lines ?? {};
  const appliedLineOverrides = new Set();
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if (/^<script\b/i.test(line)) {
      inScript = true;
      continue;
    }
    if (inScript) {
      if (/<\/script>/i.test(line)) inScript = false;
      continue;
    }
    if (/^```/.test(line)) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    if (Object.prototype.hasOwnProperty.call(lineOverrides, line)) {
      lines[index] = lineOverrides[line];
      appliedLineOverrides.add(line);
      continue;
    }
    // A line that is only markup must stay byte-identical. Sending a protected tag
    // token to the translator produced prefixes such as "Saukewa: <div ...>" in one
    // locale, which turns a balanced HTML block into a parse error. Remove tags and
    // inline code first; a summary that contains a title still has text left and is
    // translated normally.
    const untagged = line.replace(/<[^>]*>/g, "").replace(/`[^`]*`/g, "");
    if (!/[A-Za-z]/.test(untagged)) continue;
    if (!/[A-Za-z]/.test(line)) continue;

    let prefix = "";
    let text = line;
    const heading = line.match(/^(#{1,6}\s+)(.*)$/);
    const bullet = line.match(/^(\s*(?:[-*+]|\d+\.)\s+)(.*)$/);
    const quote = line.match(/^(>\s?)(.*)$/);
    if (heading) {
      prefix = heading[1];
      text = heading[2];
    } else if (bullet) {
      prefix = bullet[1];
      text = bullet[2];
    } else if (quote) {
      prefix = quote[1];
      text = quote[2];
    }
    const emphasized = extractEmphasis(text);
    const linked = extractLinks(emphasized.text);
    allLinks.push(...linked.links);
    allEmphasis.push(...emphasized.emphasis);
    plan.push({
      index,
      prefix,
      links: linked.links,
      emphasis: emphasized.emphasis,
      ...protect(linked.text),
    });
  }

  for (const sourceLine of Object.keys(lineOverrides)) {
    if (!appliedLineOverrides.has(sourceLine)) {
      throw new Error(
        `${code}/${relative}: line override did not match a translatable English line: ${JSON.stringify(sourceLine)}`,
      );
    }
  }

  const translated = await translate(
    plan.map((entry) => entry.text),
    target,
  );
  const linkProtections = allLinks.map((link) => protect(link.label));
  const translatedLinkLabels =
    linkProtections.length > 0
      ? await translate(
          linkProtections.map((entry) => entry.text),
          target,
        )
      : [];
  allLinks.forEach((link, index) => {
    link.label = restore(translatedLinkLabels[index], linkProtections[index].tokens);
  });

  const emphasisProtections = allEmphasis.map((span) => protect(span.label));
  const translatedEmphasis =
    emphasisProtections.length > 0
      ? await translate(
          emphasisProtections.map((entry) => entry.text),
          target,
        )
      : [];
  allEmphasis.forEach((span, index) => {
    span.label = restore(translatedEmphasis[index], emphasisProtections[index].tokens);
  });

  for (let index = 0; index < plan.length; index += 1) {
    const entry = plan[index];
    let line = restore(translated[index], entry.tokens);
    for (const span of entry.emphasis) {
      let rendered = false;
      line = line.replace(span.token, () => {
        if (rendered) return "";
        rendered = true;
        return `**${span.label}**`;
      });
    }
    for (const link of entry.links) {
      let rendered = false;
      line = line.replace(link.token, () => {
        if (rendered) return "";
        rendered = true;
        return `[${link.label}](${link.url})`;
      });
    }
    let renderedLine = cleanRestored(line);
    const original = lines[entry.index];
    if (
      /^#{1,6}\s/.test(entry.prefix) &&
      original.includes("Deepsand") &&
      !renderedLine.includes("Deepsand")
    ) {
      renderedLine = `${renderedLine} Deepsand`;
    }
    lines[entry.index] = `${entry.prefix}${renderedLine}`;
  }

  const frontmatter = [
    "---",
    yamlDump(translatedFields, { lineWidth: 100, noRefs: true }).trimEnd(),
    "---",
    "",
  ].join("\n");
  return {
    source: `${frontmatter}${lines.join("\n")}`,
    title: typeof translatedFields.title === "string" ? translatedFields.title : "",
  };
}

function validate(page, code) {
  if (!page.startsWith("---\n")) throw new Error(`${code}: missing frontmatter`);
  if ((page.match(/^```/gm) ?? []).length % 2 !== 0) {
    throw new Error(`${code}: unbalanced code fences`);
  }
  const remaining = page.match(/@@[CTBLEU]\d+@@/gi) ?? [];
  const stripped = page.replace(/@@[CTBLEU]\d+@@/gi, "");
  const malformed = stripped.match(/@@?[CTBLEU]\d+(?:@@?)?/i);
  if (remaining.length > 0 || malformed) {
    console.error(`${code}: token fragment survived in ${remaining[0] ?? malformed[0]}`);
    throw new Error(`${code}: untranslated token remained`);
  }
}

/**
 * Every tag in the source has to appear, unchanged, in the translation.
 *
 * Tags are replaced by tokens before the translator sees the text, so a difference means
 * protection failed. This is how a paired component was found: `<AppScreenshot>` was kept and
 * `</AppScreenshot>` was sent off to be translated, and nine locales came back with
 * `</应用程序屏幕截图>` and friends -- pages that cannot compile. A page that cannot render is
 * worse than one that was never translated, so this stops the run.
 */
function assertMarkupSurvived(source, translated, code) {
  const tagsOf = (text) => text.match(/<\/?[A-Za-z][^>]*>/g) ?? [];
  const from = tagsOf(source);
  const to = tagsOf(translated);
  const at = from.findIndex((tag, index) => to[index] !== tag);
  if (at !== -1 || from.length !== to.length) {
    throw new Error(
      `${code}: markup changed during translation, so the page would not render. ` +
        `Expected ${JSON.stringify(from[at] ?? "(no tag)")} at tag ${at + 1} of ${from.length}, ` +
        `found ${JSON.stringify(to[at] ?? "(nothing)")} (${to.length} tags).`,
    );
  }
}

/**
 * The endpoint sometimes answers HTTP 200 with empty strings under rate limiting. An empty
 * translation removes a line's content without touching markup, so assertMarkupSurvived
 * cannot see it; a page that silently loses paragraphs is as broken as one that cannot render.
 */
function assertLinesSurvived(source, translated, code) {
  // Frontmatter is re-serialized and may wrap differently per language; compare only the body.
  const from = splitFrontmatter(source).body.split("\n");
  const to = splitFrontmatter(translated).body.split("\n");
  if (from.length !== to.length) {
    throw new Error(`${code}: translation changed the body line count (${from.length} -> ${to.length})`);
  }
  const emptyAt = from.findIndex((line, index) => line.trim() !== "" && to[index].trim() === "");
  if (emptyAt !== -1) {
    throw new Error(
      `${code}: body line ${emptyAt + 1} translated to nothing: ${JSON.stringify(from[emptyAt])}`,
    );
  }
}

function validateOverrides() {
  const knownLocales = new Set(languages.map((language) => language.code));
  for (const [code, spec] of Object.entries(OVERRIDES)) {
    if (code !== "en" && !knownLocales.has(code)) {
      throw new Error(`translation overrides name unknown locale "${code}"`);
    }
    const pageOverrides = Object.entries(spec.pages ?? {});
    if (code === "en" && pageOverrides.length > 0) {
      throw new Error('translation overrides for "en" pages are not generated; override labels instead');
    }
    for (const [relative, page] of pageOverrides) {
      if (!allPages.includes(relative)) {
        throw new Error(`translation overrides name unknown page "${code}/${relative}"`);
      }
      for (const [dotted, value] of Object.entries(page.frontmatter ?? {})) {
        if (typeof value !== "string") {
          throw new Error(
            `translation overrides for "${code}/${relative}" must be strings: "${dotted}"`,
          );
        }
      }
      for (const [line, value] of Object.entries(page.lines ?? {})) {
        if (typeof value !== "string") {
          throw new Error(
            `translation overrides for "${code}/${relative}" must be strings: ${JSON.stringify(line)}`,
          );
        }
      }
    }
    for (const [key, value] of Object.entries(spec.labels ?? {})) {
      if (typeof value !== "string") {
        throw new Error(`translation overrides for "${code}" must be strings: label "${key}"`);
      }
      if (!(key in labels)) {
        throw new Error(`translation overrides name unknown label "${code}.${key}"`);
      }
    }
  }
}

function validateOverridesAgainstSource() {
  for (const [code, spec] of Object.entries(OVERRIDES)) {
    for (const [relative, page] of Object.entries(spec.pages ?? {})) {
      const source = fs.readFileSync(path.join(siteRoot, relative), "utf8");
      const { fields, body } = splitFrontmatter(source);
      for (const dotted of Object.keys(page.frontmatter ?? {})) {
        assertFrontmatterPath(fields, dotted, `${code}/${relative}`);
      }
      const sourceLines = translatableLines(body);
      for (const line of Object.keys(page.lines ?? {})) {
        if (!sourceLines.has(line)) {
          throw new Error(
            `${code}/${relative}: line override does not match a translatable English line: ${JSON.stringify(line)}`,
          );
        }
      }
    }
  }
}

function verifyOverridesRoundTrip() {
  for (const [code, spec] of Object.entries(OVERRIDES)) {
    for (const [relative, page] of Object.entries(spec.pages ?? {})) {
      const source = fs.readFileSync(path.join(siteRoot, relative), "utf8");
      const { fields } = splitFrontmatter(source);
      for (const [dotted, value] of Object.entries(page.frontmatter ?? {})) {
        setFrontmatterPath(fields, dotted, value, `${code}/${relative}`);
        const reloaded = yamlLoad(yamlDump(fields, { lineWidth: 100, noRefs: true }));
        const actual = getFrontmatterPath(reloaded, dotted, `${code}/${relative}`);
        if (actual !== value) {
          throw new Error(
            `${code}/${relative}: override for "${dotted}" did not survive YAML serialization`,
          );
        }
      }
    }
  }
}

function applyLabelOverrides(code, target) {
  for (const [key, value] of Object.entries(OVERRIDES[code]?.labels ?? {})) {
    target[key] = value;
  }
}

validateOverrides();
validateOverridesAgainstSource();
verifyOverridesRoundTrip();
if (process.argv.includes("--verify")) {
  console.log("translation overrides are valid");
  process.exit(0);
}

const generatedPath = path.join(siteRoot, ".vitepress", "i18n.generated.json");
const existingGenerated =
  requestedLanguages.length > 0 && fs.existsSync(generatedPath)
    ? JSON.parse(fs.readFileSync(generatedPath, "utf8"))
    : {};
if (requestedLanguages.length > 0) {
  const incomplete = languages.filter((language) => {
    if (requestedLanguages.includes(language.code)) return false;
    const entry = existingGenerated[language.code];
    return !entry || Object.keys(labels).some((key) => !(key in entry));
  });
  if (incomplete.length > 0) {
    throw new Error(
      `i18n.generated.json is missing labels for ${incomplete.map((language) => language.code).join(", ")}; run without DOCS_TRANSLATE_LANGS to regenerate them`,
    );
  }
}
const generated = { en: { ...labels } };
applyLabelOverrides("en", generated.en);
const refreshed = {};

for (const language of selectedLanguages) {
  for (const relative of pages) {
    const source = fs.readFileSync(path.join(siteRoot, relative), "utf8");
    const translated = await translatePage(source, language, relative);
    assertMarkupSurvived(source, translated.source, `${language.code}/${relative}`);
    assertLinesSurvived(source, translated.source, `${language.code}/${relative}`);
    validate(translated.source, `${language.code}/${relative}`);
    const destination = path.join(siteRoot, language.code, relative);
    fs.mkdirSync(path.dirname(destination), { recursive: true });
    fs.writeFileSync(destination, `${translated.source.trimEnd()}\n`, "utf8");
  }

  const values = Object.values(labels);
  const protectedValues = values.map(protect);
  const translated = await translate(
    protectedValues.map((entry) => entry.text),
    language.target,
  );
  const labelsForLanguage = Object.fromEntries(
    Object.keys(labels).map((key, index) => [
      key,
      restore(translated[index], protectedValues[index].tokens),
    ]),
  );
  applyLabelOverrides(language.code, labelsForLanguage);
  refreshed[language.code] = labelsForLanguage;
  console.log(`${language.code}: ${pages.length} pages`);
}

// A filtered run must not drop the label maps it did not regenerate: VitePress
// reads `messages[code]` for every locale in locales.ts.
for (const language of languages) {
  if (refreshed[language.code]) {
    generated[language.code] = refreshed[language.code];
  } else if (existingGenerated[language.code]) {
    generated[language.code] = existingGenerated[language.code];
  } else {
    throw new Error(
      `i18n.generated.json has no entry for "${language.code}"; run without DOCS_TRANSLATE_LANGS to regenerate it`,
    );
  }
}

fs.writeFileSync(
  generatedPath,
  `${JSON.stringify(generated, null, 2)}\n`,
  "utf8",
);
