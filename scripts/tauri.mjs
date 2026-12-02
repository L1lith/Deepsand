#!/usr/bin/env node
/**
 * `npm run tauri …`, with the safeguards that only the development path needs.
 *
 * `tauri dev` on its own has two failure modes that look like the app losing its data:
 *
 * 1. A vite left behind by an interrupted `app:dev` keeps port 1420. `vite.config.ts` sets
 *    `strictPort`, so the new `beforeDevCommand` cannot bind -- and because the old server
 *    is still answering, Tauri happily launches the window against it. At best the operator
 *    gets a frontend from another checkout; at worst the terminal is a stack trace they
 *    never see.
 * 2. A development build left behind by the same interruption holds the single-instance
 *    lock. A new launch is handed to that survivor and immediately exits, so the window that
 *    appears is the old one. When that old window was started against a throw-away
 *    `DEEPSAND_DATA_DIR` (the screenshot harness does that deliberately), the operator sees
 *    an empty project list and factory-default settings while their real `state.json` sits
 *    untouched beside it.
 *
 * This wrapper therefore does, for `dev` only, what `npm run app:dev` has always done:
 * free port 1420. It then stops any `deepsand-app` whose executable lives under *this
 * checkout's* `target/<profile>/` directory -- the profile this command is about to build --
 * so the launch that follows is the one that gets the window. An installed Deepsand is not
 * under `target/`, so it is never touched.
 *
 * It also refuses an inherited `DEEPSAND_DATA_DIR` unless the caller asks for it again with
 * `DEEPSAND_ALLOW_DATA_DIR=1`. That variable exists so a UI reproduction can run on throw-away
 * state, and it is useful exactly when it is typed on purpose. An exported one, inherited by
 * an ordinary `npm run tauri dev`, is indistinguishable from "all my projects disappeared":
 * the app looks factory-fresh and nothing says why. Refusing cannot mistake one for the other;
 * obeying would run a harness against the operator's projects, and ignoring would leave a
 * stale export hiding them. The refusal names both paths and the project count. A harness adds
 * the opt-in and keeps working.
 *
 *   npm run tauri dev
 *   npm run tauri build
 *   DEEPSAND_ALLOW_DATA_DIR=1 DEEPSAND_DATA_DIR=/tmp/ds-ui npm run app:dev
 */
import { execFileSync, spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(here, "..");
const args = process.argv.slice(2);
const isDev = args[0] === "dev";

/** Run a command, returning its stdout, or null if it could not run or exited non-zero. */
function run(command, commandArgs) {
  try {
    return execFileSync(command, commandArgs, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      windowsHide: true,
    });
  } catch {
    return null;
  }
}

/**
 * End whatever holds port 1420, before the dev server tries to bind it.
 *
 * `free-port.mjs` is the implementation and it fails closed: if it cannot free the port,
 * starting a strict-port server behind it is a known failure with a worse message.
 */
function freePort() {
  const script = path.join(here, "free-port.mjs");
  try {
    execFileSync(process.execPath, [script, "1420"], {
      stdio: "inherit",
      windowsHide: true,
    });
  } catch (error) {
    process.exit(typeof error.status === "number" ? error.status : 1);
  }
}

/**
 * Every `deepsand-app` process this checkout's dev build could have produced.
 *
 * The profile is the one this command will build: `tauri dev` is a debug `cargo run`, and
 * `tauri dev --release` is a release one. Matching only that directory means a locally built
 * release window is left alone by an ordinary debug launch; both are under `target/`, so the
 * installed app is never a candidate.
 */
function devAppProcesses(profile) {
  const targetRoot = path.join(repoRoot, "target", profile).toLowerCase() + path.sep;
  const ours = (exe) => {
    if (!exe) return false;
    const resolved = path.resolve(exe).toLowerCase();
    return (
      resolved.startsWith(targetRoot) &&
      path.basename(resolved).replace(/\.exe$/, "") === "deepsand-app"
    );
  };

  if (process.platform === "win32") {
    // PowerShell rather than `wmic`: wmic is deprecated and absent on newer Windows.
    const script =
      "Get-CimInstance Win32_Process -Filter \"name='deepsand-app.exe'\" | " +
      "Select-Object ProcessId,ExecutablePath | ConvertTo-Json -Compress";
    const output = run("powershell.exe", [
      "-NoProfile",
      "-NonInteractive",
      "-Command",
      script,
    ]);
    if (!output?.trim()) return [];
    try {
      // Windows PowerShell can prefix a pipe's text with a BOM; `JSON.parse` cannot.
      const parsed = JSON.parse(output.replace(/^\uFEFF/, ""));
      const rows = Array.isArray(parsed) ? parsed : [parsed];
      return rows
        .map((row) => ({
          pid: Number.parseInt(String(row?.ProcessId ?? ""), 10),
          exe: String(row?.ExecutablePath ?? ""),
        }))
        .filter((entry) => Number.isInteger(entry.pid) && ours(entry.exe));
    } catch {
      // A process list that cannot be read is not evidence of a stale app. Starting is
      // still better than refusing on a machine where PowerShell is unavailable.
      return [];
    }
  }

  const output = run("ps", ["-eo", "pid=,args="]);
  if (!output) return [];
  const found = [];
  for (const line of output.split(/\r?\n/)) {
    const match = line.trim().match(/^(\d+)\s+(.+)$/);
    if (!match) continue;
    const pid = Number.parseInt(match[1], 10);
    const [exe] = match[2].split(/\s+/);
    if (Number.isInteger(pid) && pid !== process.pid && ours(exe)) {
      found.push({ pid, exe });
    }
  }
  return found;
}

function stopProcess({ pid, exe }) {
  console.log(
    `tauri dev: stopping the development build already running (pid ${pid}, ${exe}), ` +
      `so this launch gets its own window`,
  );
  if (process.platform === "win32") {
    run("taskkill", ["/PID", String(pid), "/T", "/F"]);
    return;
  }
  try {
    process.kill(pid, "SIGTERM");
  } catch {
    return;
  }
  // SIGTERM is a request; a wedged event loop can ignore it. A dev build has nothing to
  // save that the next save cannot write, so the second request is unconditional.
  const deadline = Date.now() + 2000;
  while (Date.now() < deadline) {
    try {
      process.kill(pid, 0);
    } catch {
      return;
    }
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100);
  }
  try {
    process.kill(pid, "SIGKILL");
  } catch {
    // Already gone.
  }
}

function stopStaleDevApps(profile) {
  for (const process of devAppProcesses(profile)) stopProcess(process);
}

/**
 * Where the app will keep its state, mirroring `Store::default_data_dir`.
 *
 * The trailing `data` segment is on every platform, unlike `default_data_dir_for`: the
 * Windows installer puts the program in `%LOCALAPPDATA%\Deepsand`, so state lives one level
 * down to keep the uninstaller out of it.
 */
function defaultDataDir() {
  const base =
    process.platform === "win32"
      ? process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local")
      : process.platform === "darwin"
        ? path.join(os.homedir(), "Library", "Application Support")
        : process.env.XDG_DATA_HOME || path.join(os.homedir(), ".local", "share");
  return path.join(base, "Deepsand", "data");
}

/** How many projects a state directory holds, or null when it has no readable state. */
function projectCount(dir) {
  try {
    const parsed = JSON.parse(readFileSync(path.join(dir, "state.json"), "utf8"));
    return Array.isArray(parsed.projects) ? parsed.projects.length : 0;
  } catch {
    return null;
  }
}

/**
 * Keep an accidentally inherited data-directory override from hiding the real projects.
 *
 * This fails closed rather than choosing for the caller. Silently using the override is the
 * bug being fixed -- it presents a throw-away store as the operator's state. Silently ignoring
 * it would be worse in the other direction: a screenshot harness that meant to run on
 * throw-away state would suddenly write to the operator's real projects. So an override is
 * only obeyed when the caller asks for it a second time, and otherwise the launch stops with
 * the path, the project count and the one-word way forward.
 *
 * This is a deliberate second opt-in rather than a rename: a harness can keep the variable it
 * already knows, and an ordinary launch cannot be pointed at a throw-away store by an export
 * somebody forgot.
 */
function resolveStateDirectory() {
  const override = (process.env.DEEPSAND_DATA_DIR ?? "").trim();
  if (!override) return defaultDataDir();

  if (process.env.DEEPSAND_ALLOW_DATA_DIR === "1") {
    console.log(`tauri dev: using the DEEPSAND_DATA_DIR override ${override}`);
    return override;
  }

  const normal = defaultDataDir();
  const count = projectCount(normal);
  const summary =
    count === null
      ? "it has no saved state yet"
      : `it has ${count} project${count === 1 ? "" : "s"}`;
  console.error(
    `tauri dev: DEEPSAND_DATA_DIR is set to ${override}.\n` +
      `That is a separate store, so the window would show its state instead of your own.\n` +
      `Unset DEEPSAND_DATA_DIR to launch with ${normal} (${summary}), or set\n` +
      `DEEPSAND_ALLOW_DATA_DIR=1 if you deliberately want the override.`,
  );
  process.exit(1);
}

/** Say which store the window will open, so "factory defaults" has a visible cause. */
function reportStateDirectory(dir) {
  const count = projectCount(dir);
  const summary =
    count === null
      ? "no saved state yet"
      : `${count} project${count === 1 ? "" : "s"}`;
  console.log(`tauri dev: state directory ${dir} (${summary})`);
}

if (isDev) {
  // First, because an override that is going to be refused must not kill a running dev server
  // on its way to doing so.
  const stateDir = resolveStateDirectory();
  freePort();
  // The profile `tauri dev` is about to build: `--release` changes it, nothing else does.
  stopStaleDevApps(args.includes("--release") ? "release" : "debug");
  reportStateDirectory(stateDir);
}

// The CLI's own JavaScript entry rather than the `.bin` shim: spawning a `.cmd` on Windows
// needs a shell, and a shell would re-parse the arguments this wrapper exists to pass
// through untouched.
const cli = path.join(repoRoot, "node_modules", "@tauri-apps", "cli", "tauri.js");
if (!existsSync(cli)) {
  console.error(
    `tauri: ${cli} is missing. Run \`npm install\` before using the Tauri CLI.`,
  );
  process.exit(1);
}

const child = spawn(process.execPath, [cli, ...args], {
  cwd: repoRoot,
  env: process.env,
  stdio: "inherit",
  windowsHide: false,
});

child.on("error", (error) => {
  console.error(`tauri: could not start the Tauri CLI: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code) => {
  process.exit(code ?? 1);
});
