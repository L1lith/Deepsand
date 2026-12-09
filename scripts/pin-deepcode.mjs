#!/usr/bin/env node
/**
 * Pin the DeepCode CLI that this release installs.
 *
 * The contained CLI is not followed at run time any more. Its bundle is patched at image build
 * time, so a CLI that moved without those patches being checked is the incompatibility this file
 * exists to prevent: the release names one version, commits it, and every build uses it until
 * the next release names another.
 *
 *   npm run pin:deepcode            resolve npm's `latest` and write runtime/deepcode-version.txt
 *   npm run pin:deepcode -- --check fail if the committed pin is not npm's `latest`
 *   npm run pin:deepcode -- --version 0.7.1   write an explicit version without the network
 *   npm run pin:deepcode -- --self-test       exercise the parser and the atomic write
 *
 * The check is what the release workflow runs: a release whose pin is stale fails before any
 * artifact is built, because the notes and the image would otherwise disagree about the CLI.
 */

import { closeSync, fsyncSync, openSync, readFileSync, renameSync, unlinkSync, writeSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const RUNTIME_DIR = path.resolve(HERE, "..", "runtime");
const PIN_PATH = path.join(RUNTIME_DIR, "deepcode-version.txt");
const PACKAGE = "@vegamo/deepcode-cli";
const REGISTRY = `https://registry.npmjs.org/${PACKAGE.split("/")[0]}%2F${PACKAGE.split("/")[1]}`;
const FETCH_TIMEOUT_MS = 15_000;

/**
 * A version, or a thrown error naming what was wrong with it.
 *
 * npm accepts tags, ranges and git URLs here; the image accepts one concrete version. `latest`
 * is explicitly refused: it is the channel this pin replaced, and accepting it would make the
 * label a claim about whatever the registry happened to serve.
 */
export function validateVersion(raw) {
  const value = String(raw ?? "").trim().replace(/^v/, "");
  if (!value) throw new Error("empty version");
  if (value === "latest") throw new Error("`latest` is a channel, not a version");
  if (/\s/.test(value)) throw new Error(`a version has no whitespace: ${JSON.stringify(value)}`);
  if (!/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(value)) {
    throw new Error(`not a concrete semver: ${JSON.stringify(value)}`);
  }
  return value;
}

/** `dist-tags.latest` out of a packument, or `null` when it is absent or not a version. */
export function parseLatest(body) {
  let parsed;
  try {
    parsed = JSON.parse(body);
  } catch {
    return null;
  }
  const raw = parsed?.["dist-tags"]?.latest;
  try {
    return validateVersion(raw);
  } catch {
    return null;
  }
}

/** The committed pin, or `null` when the file is missing or does not name a version. */
export function readPin(file = PIN_PATH) {
  try {
    return validateVersion(readFileSync(file, "utf8"));
  } catch {
    return null;
  }
}

/**
 * Write the pin whole and then rename it over the real file.
 *
 * The same rule as the state file: a rename is atomic but not durable on its own, and a crash
 * between the two must not leave a half-written pin that the app would embed.
 */
export function writePin(version, file = PIN_PATH) {
  const value = validateVersion(version);
  const staged = `${file}.tmp`;
  const fd = openSync(staged, "w");
  try {
    writeSync(fd, `${value}\n`);
    fsyncSync(fd);
  } finally {
    closeSync(fd);
  }
  renameSync(staged, file);
  return value;
}

async function fetchLatest() {
  const response = await fetch(REGISTRY, {
    headers: { accept: "application/json" },
    signal: AbortSignal.timeout(FETCH_TIMEOUT_MS),
  });
  if (!response.ok) {
    throw new Error(`the registry answered ${response.status} ${response.statusText}`);
  }
  const version = parseLatest(await response.text());
  if (!version) {
    throw new Error(`${PACKAGE} did not advertise a concrete dist-tags.latest`);
  }
  return version;
}

function selfTest() {
  // Parsing: only the dist tag is the release. `versions` contains every prerelease ever.
  const body = JSON.stringify({
    "dist-tags": { latest: "1.4.2", next: "2.0.0-beta.3" },
    versions: { "1.4.2": {}, "2.0.0-beta.3": {} },
  });
  if (parseLatest(body) !== "1.4.2") throw new Error("dist-tags.latest was not read");
  if (parseLatest('{"dist-tags":{"next":"2.0.0-beta.3"}}') !== null) {
    throw new Error("a missing latest was not refused");
  }
  if (parseLatest("not json") !== null) throw new Error("invalid JSON was not refused");

  // Validation: a leading v is normalised; channels and ranges are refused.
  if (validateVersion("v1.9.0") !== "1.9.0") throw new Error("a leading v was not normalised");
  for (const bad of ["", "latest", "1.2", "1.2.3 4", "^1.2.3", "file:../x"]) {
    let refused = false;
    try {
      validateVersion(bad);
    } catch {
      refused = true;
    }
    if (!refused) throw new Error(`${JSON.stringify(bad)} was accepted`);
  }

  // The write is atomic and reads back as the same value. Uses the system temp directory, never
  // the real pin and never the runtime tree -- a stray file there would fail the manifest test.
  const scratch = path.join(os.tmpdir(), `deepsand-pin-self-test-${process.pid}.txt`);
  try {
    writePin("0.1.0", scratch);
    if (readPin(scratch) !== "0.1.0") throw new Error("the pin did not read back");
  } finally {
    for (const file of [scratch, `${scratch}.tmp`]) {
      try {
        unlinkSync(file);
      } catch {
        // Already gone is the success case.
      }
    }
  }

  console.log("pin-deepcode: self-test passed");
}

async function main() {
  const args = process.argv.slice(2);
  if (args.includes("--help") || args.includes("-h")) {
    console.log("usage: pin-deepcode.mjs [--write | --check | --self-test | --version <v>]");
    return 0;
  }
  if (args.includes("--self-test")) {
    selfTest();
    return 0;
  }

  const versionAt = args.indexOf("--version");
  if (versionAt !== -1) {
    const explicit = args[versionAt + 1];
    if (!explicit) throw new Error("--version needs a value");
    const written = writePin(explicit);
    console.log(`${PIN_PATH} pinned to ${written}`);
    return 0;
  }

  const latest = await fetchLatest();
  const current = readPin();

  if (args.includes("--check")) {
    if (current === latest) {
      console.log(`the pin is current: ${PACKAGE}@${latest}`);
      return 0;
    }
    const shown = current ?? "missing or invalid";
    console.error(
      `::error::runtime/deepcode-version.txt is ${shown}, but npm's latest is ${latest}. ` +
        "Run `npm run pin:deepcode`, review the CLI patch tests, and commit the result before releasing.",
    );
    return 1;
  }

  if (current === latest) {
    console.log(`${PIN_PATH} is already ${latest}`);
    return 0;
  }
  const written = writePin(latest);
  console.log(`${PIN_PATH} pinned to ${written} (was ${current ?? "missing or invalid"})`);
  console.log("Review the CLI patch tests and commit the change before releasing.");
  return 0;
}

const invokedDirectly =
  process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (invokedDirectly) {
  main().then(
    (code) => process.exit(code),
    (error) => {
      console.error(`pin-deepcode: ${error.message}`);
      process.exit(2);
    },
  );
}
