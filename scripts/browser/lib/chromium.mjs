// The port to the browser: starts the flake's Chromium headless for one driver and stops it. Everything the browser
// may write is a throwaway: its profile and its home inside the driver's folder under .cache/, its temporary folder
// in /tmp. It gets no variable of the host's environment, so no session, keyring or display of the host's.
// The decisions are in guards.mjs; this file only reads, starts and stops.

import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { stoppedAtExit } from "./at-exit.mjs";
import {
  loopbackDevToolsPort,
  processesOfBrowser,
  Refusal,
  refuseBrowserOutsideStore,
  refuseListenerBeyondLoopback,
  refuseProfileOutsideCache,
} from "./guards.mjs";
import { listenersOn } from "./listeners.mjs";

const START_TIMEOUT_MS = 20_000;
const STOP_WAIT_MS = 3_000;
const STOP_POLL_MS = 20;
// The whole line, so an address cut in two by the pipe is never taken.
const DEVTOOLS_LINE = /DevTools listening on (\S+)\n/;
// The browser makes a socket in its temporary folder, and a socket's path holds 108 bytes at most: under a long
// folder (a worktree's .cache/) it ends at once with "Socket path too long". So this one folder is not in .cache/.
const SHORT_TEMPORARY_PARENT = "/tmp";
// Port 0 lets the browser pick a free port, so two runs never ask for the same one; it binds 127.0.0.1 by itself.
// The resolver rule makes every name but loopback unknown: without it the browser calls its maker's servers at start.
// An address no bus listens on: left to itself the browser finds the host's system bus by its usual path and takes a
// shutdown inhibitor there ("Saving browser state") for as long as it runs.
const NO_BUS = "unix:path=/nonexistent/no-bus-for-the-browser-check";
const ARGUMENTS = [
  "--headless=new",
  "--remote-debugging-port=0",
  "--window-size=1400,1000",
  "--no-first-run",
  "--disable-background-networking",
  "--disable-component-update",
  "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
];

/**
 * The browser the `browser` shell provides, or a refusal: never one found by name on the host's PATH.
 * @param {NodeJS.ProcessEnv} environment @returns {string} its path
 */
export function flakeBrowser(environment) {
  refuseBrowserOutsideStore(environment.CTXM_CHROMIUM);
  return /** @type {string} */ (environment.CTXM_CHROMIUM);
}

/**
 * Starts the browser with a fresh profile inside `folder` and waits until DevTools listens on loopback.
 * @param {{ binary: string, cacheFolder: string, folder: string }} place `folder` exists, inside `cacheFolder`
 * @returns {Promise<{ devToolsUrl: string, stop: () => void }>} `stop` may be called twice
 */
export async function startBrowser({ binary, cacheFolder, folder }) {
  const folders = makeThrowawayFolders(cacheFolder, folder);
  const browser = spawnBrowser(binary, folders);
  const stop = stoppedAtExit(() => stopBrowser(browser, folders));
  try {
    const devToolsUrl = await announcedDevToolsUrl(browser);
    refuseListenerBeyondLoopback(listenersOn(loopbackDevToolsPort(devToolsUrl)));
    return { devToolsUrl, stop };
  } catch (error) {
    stop();
    throw error;
  }
}

function makeThrowawayFolders(cacheFolder, folder) {
  const profile = join(realpathSync(folder), "profile");
  refuseProfileOutsideCache(realpathSync(cacheFolder), profile);
  const home = join(realpathSync(folder), "browser-home");
  mkdirSync(profile);
  mkdirSync(home);
  return { profile, home, temporary: mkdtempSync(join(SHORT_TEMPORARY_PARENT, "ctxm-browser-")) };
}

function spawnBrowser(binary, { profile, home, temporary }) {
  return spawn(binary, [...ARGUMENTS, `--user-data-dir=${profile}`, "about:blank"], {
    env: { HOME: home, TMPDIR: temporary, DBUS_SESSION_BUS_ADDRESS: NO_BUS, DBUS_SYSTEM_BUS_ADDRESS: NO_BUS },
    stdio: ["ignore", "ignore", "pipe"],
  });
}

/** Resolves with the address on the browser's "DevTools listening on" line; rejects when it ends or stays silent. */
function announcedDevToolsUrl(browser) {
  let said = "";
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => refuse("the browser did not open DevTools in time"), START_TIMEOUT_MS);
    const refuse = (why) => {
      clearTimeout(timer);
      reject(new Refusal(`${why}; it said: ${lastLines(said)}`));
    };
    browser.once("error", (error) => refuse(`the browser could not be started (${error.code})`));
    browser.once("exit", () => refuse("the browser ended before it opened DevTools"));
    browser.stderr.on("data", (chunk) => {
      said += chunk;
      const announced = DEVTOOLS_LINE.exec(said);
      if (announced) {
        clearTimeout(timer);
        resolve(announced[1]);
      }
    });
  });
}

function lastLines(text) {
  return text.trim().split("\n").slice(-3).join(" | ") || "nothing";
}

/**
 * Stops by PID only: the process this file started, then what it left running. That is its children, and its crash
 * handler, which the browser starts in a session of its own and which no switch turns off (with
 * --disable-crashpad-for-testing no page loads).
 */
function stopBrowser(browser, { profile, home, temporary }) {
  browser.kill("SIGKILL");
  killUntilGone({ profile, home });
  for (const folder of [profile, home, temporary]) {
    rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
  }
}

/**
 * They end a moment after the browser; one still running would write into its folder after the removal.
 * Synchronous, as a stop runs at exit too.
 */
function killUntilGone(folders) {
  for (let waited = 0; waited < STOP_WAIT_MS; waited += STOP_POLL_MS) {
    const left = processesOfBrowser(runningProcesses(), folders);
    if (left.length === 0) return;
    left.forEach(killIfAlive);
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, STOP_POLL_MS);
  }
}

/** @returns {{ pid: number, args: string[] }[]} every process whose arguments this user may read */
function runningProcesses() {
  return readdirSync("/proc")
    .filter((entry) => /^\d+$/.test(entry))
    .map((entry) => ({ pid: Number(entry), args: argumentsOf(entry) }));
}

function argumentsOf(pid) {
  try {
    return readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0");
  } catch {
    return [];
  }
}

function killIfAlive(pid) {
  try {
    process.kill(pid, "SIGKILL");
  } catch {
    // it ended between the listing and the signal
  }
}
