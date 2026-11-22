// The port to the browser: starts the flake's Chromium headless for one driver and stops it. Everything the browser
// may write is a throwaway: its profile and its home inside the driver's folder under .cache/, its temporary folder
// in /tmp. It gets no variable of the host's environment, so no session, keyring or display of the host's.
// The decisions are in guards.mjs; this file only reads, starts and stops.

import { spawn } from "node:child_process";
import { on, once } from "node:events";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";
import { stoppedAtExit } from "./at-exit.mjs";
import {
  loopbackDevToolsPort,
  processesOfBrowser,
  Refusal,
  refuseBrowserNotTheFlakes,
  refuseListenerBeyondLoopback,
  refuseProfileOutsideCache,
} from "./guards.mjs";
import { listenersOn } from "./listeners.mjs";
import { killIfAlive, pause, runningProcesses } from "./processes.mjs";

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
/** What the start reaches outside through: the real ones here, doubles in tests/start.test.mjs. */
const THIS_HOST = { spawnBrowser, listenersOn };

/**
 * The browser the `browser` shell provides, or a refusal: never one found by name on the host's PATH.
 * @param {NodeJS.ProcessEnv} environment @returns {string} its path
 */
export function flakeBrowser(environment) {
  refuseBrowserNotTheFlakes(environment.CTXM_CHROMIUM);
  return /** @type {string} */ (environment.CTXM_CHROMIUM);
}

/**
 * Starts the browser with a fresh profile inside `folder` and waits until DevTools listens on loopback.
 * @param {{ binary: string, cacheFolder: string, folder: string }} place `binary` the flake's (flakeBrowser);
 *   `folder` exists, inside `cacheFolder`
 * @returns {Promise<{ devToolsUrl: string, stop: () => void }>} `stop` may be called twice
 */
export function startBrowser(place) {
  return startBrowserOn(place, THIS_HOST);
}

/**
 * startBrowser through the given ports. Every guard of the start is here, so a test with doubles sees each one.
 * @param {{ binary: string, cacheFolder: string, folder: string }} place
 * @param {typeof THIS_HOST} host
 */
export async function startBrowserOn({ binary, cacheFolder, folder }, host) {
  refuseBrowserNotTheFlakes(binary);
  const folders = makeThrowawayFolders(cacheFolder, folder);
  const browser = host.spawnBrowser(binary, folders);
  const stop = stoppedAtExit("the browser", () => stopBrowser(browser, folders));
  try {
    const devToolsUrl = await announcedDevToolsUrl(browser);
    refuseListenerBeyondLoopback(host.listenersOn(loopbackDevToolsPort(devToolsUrl)));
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

/**
 * Resolves with the address on the browser's "DevTools listening on" line; rejects with a Refusal when the browser
 * ends, cannot start or stays silent. Then it stops listening and only drains stderr, so the browser never blocks on
 * a full pipe.
 */
async function announcedDevToolsUrl(browser) {
  const heard = { text: "" };
  const listening = new AbortController();
  try {
    return await Promise.race([
      announcement(browser.stderr, heard, listening.signal),
      endOfStart(browser, heard, listening.signal),
    ]);
  } finally {
    listening.abort();
    browser.stderr.resume();
  }
}

/** The announced address, as soon as a whole line of it is in what the browser wrote (kept in `heard`). */
async function announcement(stderr, heard, signal) {
  for await (const [chunk] of on(stderr, "data", { signal })) {
    heard.text += chunk;
    const announced = DEVTOOLS_LINE.exec(heard.text);
    if (announced) return announced[1];
  }
}

/** Rejects with why the start ended without an address: the browser ended, could not start, or took too long. */
async function endOfStart(browser, heard, signal) {
  const why = await Promise.race([
    once(browser, "exit", { signal }).then(
      () => "the browser ended before it opened DevTools",
      (error) => `the browser could not be started (${error.code})`,
    ),
    waitFor(START_TIMEOUT_MS, "the browser did not open DevTools in time", { signal }),
  ]);
  throw new Refusal(`${why}; it said: ${lastLines(heard.text)}`);
}

function lastLines(text) {
  return text.trim().split("\n").slice(-3).join(" | ") || "nothing";
}

/**
 * Stops by PID only: the process this file started, then what it left running. That is its children, and its crash
 * handler, which the browser starts in a session of its own and which no switch turns off (with
 * --disable-crashpad-for-testing no page loads). The folders go only once nothing of it runs.
 */
function stopBrowser(browser, folders) {
  browser.kill("SIGKILL");
  killUntilGone(folders);
  for (const folder of Object.values(folders)) {
    rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
  }
}

/** They end a moment after the browser; one still running would write into its folder after the removal. */
function killUntilGone(folders) {
  let left = processesOfBrowser(runningProcesses(), folders);
  for (let waited = 0; left.length > 0 && waited < STOP_WAIT_MS; waited += STOP_POLL_MS) {
    for (const pid of left) killIfAlive(pid, "SIGKILL");
    pause(STOP_POLL_MS);
    left = processesOfBrowser(runningProcesses(), folders);
  }
  if (left.length > 0) {
    throw new Error(
      `its processes still run after ${STOP_WAIT_MS / 1000} s (PIDs ${left.join(", ")}); stop them by PID, then remove ${Object.values(folders).join(", ")}`,
    );
  }
}
