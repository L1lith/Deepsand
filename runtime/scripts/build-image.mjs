#!/usr/bin/env node
/**
 * Builds the Deepsand runtime image.
 *
 * Equivalent to the Activity tab's "Build image" button, for people who would
 * rather stay in a terminal. Reads the image tag out of Deepsand's own state so
 * the two never disagree.
 *
 * Usage:
 *   node runtime/scripts/build-image.mjs [tag]
 *
 * Environment:
 *   DEEPSAND_DATA_DIR   override where Deepsand keeps its state
 *   DEEPSAND_BUILD_ARGS extra `docker build` arguments, space separated
 *                       (e.g. --build-arg INSTALL_BUILD_TOOLS=1)
 */

import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const RUNTIME_DIR = path.resolve(HERE, "..");
const DEFAULT_TAG = "deepsand/runtime:0.1.0";

/**
 * The DeepCode CLI this tree was released against.
 *
 * The Dockerfile refuses an empty value, so failing here says which file is wrong instead of
 * leaving `docker build` to report a build argument that was never passed.
 */
function pinnedCliVersion() {
  const pinPath = path.join(RUNTIME_DIR, "deepcode-version.txt");
  if (!existsSync(pinPath)) {
    console.error(`error: no DeepCode pin at ${pinPath}`);
    process.exit(1);
  }
  const version = readFileSync(pinPath, "utf8").trim();
  if (!version || version === "latest" || /\s/.test(version)) {
    console.error(`error: ${pinPath} does not name a version (got ${JSON.stringify(version)})`);
    console.error("Run `npm run pin:deepcode` and commit the result.");
    process.exit(1);
  }
  return version;
}

function dataDir() {
  if (process.env.DEEPSAND_DATA_DIR) return process.env.DEEPSAND_DATA_DIR;
  const home = os.homedir();
  if (process.platform === "win32") {
    const local = process.env.LOCALAPPDATA ?? path.join(home, "AppData", "Local");
    return path.join(local, "Deepsand");
  }
  if (process.platform === "darwin") {
    return path.join(home, "Library", "Application Support", "Deepsand");
  }
  return path.join(home, ".local", "share", "Deepsand");
}

/** Prefer the tag the app is actually configured to use. */
function configuredTag() {
  const statePath = path.join(dataDir(), "state.json");
  if (!existsSync(statePath)) return null;
  try {
    const parsed = JSON.parse(readFileSync(statePath, "utf8"));
    const image = parsed?.settings?.image;
    return typeof image === "string" && image.trim() ? image.trim() : null;
  } catch {
    return null;
  }
}

const tag = process.argv[2] ?? configuredTag() ?? DEFAULT_TAG;
const extraArgs = (process.env.DEEPSAND_BUILD_ARGS ?? "").split(/\s+/).filter(Boolean);

/**
 * The tools layer in the Dockerfile binds a named build context, `toolcache`, so anything that
 * builds this image has to supply one.
 *
 * The app passes the keyed cache it keeps in its data directory -- minutes of compiling that a
 * build from a terminal has no way to compute the key for -- so this passes an **empty** directory
 * instead. The layer reads the `filled-at` marker, finds none, and installs the tools, which is
 * what "build the image" from a terminal means.
 *
 * Passing nothing at all is what this used to do, and BuildKit then resolved `from=toolcache` as an
 * image reference, `docker.io/library/toolcache:latest`, which does not exist. The build failed
 * with "pull access denied ... insufficient_scope: authorization failed": a message about registry
 * authorization, for a problem that had nothing to do with the registry, on the one command this
 * file exists to provide.
 */
const toolCache = mkdtempSync(path.join(os.tmpdir(), "deepsand-toolcache-"));
const cliVersion = pinnedCliVersion();

if (!existsSync(path.join(RUNTIME_DIR, "Dockerfile"))) {
  console.error(`error: no Dockerfile at ${path.join(RUNTIME_DIR, "Dockerfile")}`);
  process.exit(1);
}

console.log(`building ${tag}`);
console.log(`  context : ${RUNTIME_DIR}`);
console.log(`  tools   : empty cache (${toolCache})`);
console.log(`  cli     : ${cliVersion} (pinned)`);
if (extraArgs.length) console.log(`  extra   : ${extraArgs.join(" ")}`);
console.log("");

const child = spawn(
  "docker",
  [
    "build",
    "--tag",
    tag,
    "--file",
    path.join(RUNTIME_DIR, "Dockerfile"),
    "--build-context",
    `toolcache=${toolCache}`,
    "--build-arg",
    `DEEPCODE_CLI_VERSION=${cliVersion}`,
    "--build-arg",
    "DEEPCODE_REFRESH=pinned",
    ...extraArgs,
    RUNTIME_DIR,
  ],
  { stdio: "inherit" },
);

child.on("error", (error) => {
  rmSync(toolCache, { recursive: true, force: true });
  console.error(`error: could not run docker: ${error.message}`);
  console.error("Is Docker Desktop installed and running?");
  process.exit(1);
});

child.on("close", (code) => {
  // Empty either way, and only read while the build ran.
  rmSync(toolCache, { recursive: true, force: true });
  if (code === 0) {
    console.log("");
    console.log(`done. ${tag} is ready.`);
    console.log("Start a project from Deepsand, or: deepsandctl run <project>");
  } else {
    console.error("");
    console.error(`docker build failed with exit code ${code}`);
  }
  process.exit(code ?? 1);
});
