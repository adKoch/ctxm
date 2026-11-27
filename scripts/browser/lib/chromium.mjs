// The port to the browser: starts the flake's Chromium headless for one driver, on a debugging pipe, and stops it.
// The browser opens no port: the check speaks DevTools over two descriptors only the browser gets (devtools.mjs).
// Everything the browser may write is a throwaway: its profile and its home inside the driver's folder under
// .cache/, its temporary folder in /tmp. It gets no variable of the host's environment, so no session, keyring or
// display of the host's. The decisions are in guards.mjs; this file only reads, starts and stops.

import { once } from "node:events";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as waitFor } from "node:timers/promises";
import { stoppedAtExit } from "./at-exit.mjs";
import { startEndingWithCheck } from "./children.mjs";
import { browserProduct, connectDevTools } from "./devtools.mjs";
import {
  processesOfBrowser,
  Refusal,
  refuseBrowserNotTheFlakes,
  refuseListeningBrowser,
  refuseProfileOutsideCache,
  refuseSetprivNotTheFlakes,
} from "./guards.mjs";
import { listenersHeldBy } from "./listeners.mjs";
import { killIfAlive, pause, runningProcesses } from "./processes.mjs";

const START_TIMEOUT_MS = 20_000;
const STOP_WAIT_MS = 3_000;
const STOP_POLL_MS = 20;
// The browser makes a socket in its temporary folder, and a socket's path holds 108 bytes at most: under a long
// folder (a worktree's .cache/) it ends at once with "Socket path too long". So this one folder is not in .cache/.
const SHORT_TEMPORARY_PARENT = "/tmp";
// The pipe switch names no address: the browser takes descriptors 3 and 4 and listens on no port.
// The resolver rule makes every name but loopback unknown: without it the browser calls its maker's servers at start.
// An address no bus listens on: left to itself the browser finds the host's system bus by its usual path and takes a
// shutdown inhibitor there ("Saving browser state") for as long as it runs.
const NO_BUS = "unix:path=/nonexistent/no-bus-for-the-browser-check";
const ARGUMENTS = [
  "--headless=new",
  "--remote-debugging-pipe",
  "--window-size=1400,1000",
  "--no-first-run",
  "--disable-background-networking",
  "--disable-component-update",
  "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
];
// No input, no output, its words on a pipe, then the debugging pipe: the browser reads commands on its descriptor 3
// and writes its answers on 4. Node makes each end here close-on-exec, so no other child of the check inherits one.
/** @type {import("node:child_process").StdioOptions} */
const DESCRIPTORS = ["ignore", "ignore", "pipe", "pipe", "pipe"];
const COMMANDS_DESCRIPTOR = 3;
const ANSWERS_DESCRIPTOR = 4;
/** What the start reaches outside through: the real ones here, doubles in tests/doubles.mjs. */
const THIS_HOST = { startChild: startEndingWithCheck, listenersHeldBy };

/**
 * The browser the `browser` shell provides, or a refusal: never one found by name on the host's PATH.
 * @param {NodeJS.ProcessEnv} environment @returns {string} its path
 */
export function flakeBrowser(environment) {
  refuseBrowserNotTheFlakes(environment.CTXM_CHROMIUM);
  return /** @type {string} */ (environment.CTXM_CHROMIUM);
}

/**
 * @typedef {object} BrowserPlace
 * @property {string} binary the flake's browser (flakeBrowser)
 * @property {string} setpriv the flake's setpriv (children.mjs's flakeSetpriv)
 * @property {string} cacheFolder
 * @property {string} folder the driver's own, inside `cacheFolder`; it exists
 */

/**
 * Starts the browser with a fresh profile inside `place.folder` and waits until it answers on its debugging pipe.
 * @param {BrowserPlace} place
 * @returns {Promise<{ devTools: import("./devtools.mjs").DevTools, product: string, stop: () => void }>} `product`
 *   is what the browser calls itself; `stop` may be called twice
 */
export function startBrowser(place) {
  return startBrowserOn(place, THIS_HOST);
}

/**
 * startBrowser through the given ports. Every guard of the start is here, so a test with doubles sees each one; the
 * two programs are refused before a folder is made.
 * @param {BrowserPlace} place
 * @param {typeof THIS_HOST} host
 */
export async function startBrowserOn({ binary, setpriv, cacheFolder, folder }, host) {
  refuseBrowserNotTheFlakes(binary);
  refuseSetprivNotTheFlakes(setpriv);
  const folders = makeThrowawayFolders(cacheFolder, folder);
  const browser = host.startChild(setpriv, browserCommand(binary, folders), browserSurroundings(folders));
  const stop = stoppedAtExit("the browser", () => stopBrowser(browser, folders));
  try {
    const devTools = connectDevTools(debuggingPipeOf(browser));
    const product = await answeredProduct(browser, devTools);
    refuseListeningBrowser(host.listenersHeldBy(processesOf(browser, folders)), folders.temporary);
    return { devTools, product, stop };
  } catch (error) {
    stop();
    throw error;
  }
}

/** The temporary folder with its links resolved: the browser's socket there is compared with it by path. */
function makeThrowawayFolders(cacheFolder, folder) {
  const profile = join(realpathSync(folder), "profile");
  refuseProfileOutsideCache(realpathSync(cacheFolder), profile);
  const home = join(realpathSync(folder), "browser-home");
  mkdirSync(profile);
  mkdirSync(home);
  return { profile, home, temporary: realpathSync(mkdtempSync(join(SHORT_TEMPORARY_PARENT, "ctxm-browser-"))) };
}

function browserCommand(binary, { profile }) {
  return [binary, ...ARGUMENTS, `--user-data-dir=${profile}`, "about:blank"];
}

function browserSurroundings({ home, temporary }) {
  return {
    env: { HOME: home, TMPDIR: temporary, DBUS_SESSION_BUS_ADDRESS: NO_BUS, DBUS_SYSTEM_BUS_ADDRESS: NO_BUS },
    stdio: DESCRIPTORS,
  };
}

/** @returns {import("./devtools.mjs").Pipe} the check's ends of the browser's descriptors 3 and 4 */
function debuggingPipeOf(browser) {
  return { toBrowser: browser.stdio[COMMANDS_DESCRIPTOR], fromBrowser: browser.stdio[ANSWERS_DESCRIPTOR] };
}

/** The PIDs of the process that was started and of the processes it started for itself. */
function processesOf(browser, folders) {
  return [browser.pid, ...processesOfBrowser(runningProcesses(), folders)];
}

/**
 * Resolves with what the browser calls itself, its first answer on the pipe: it is up. Rejects with a Refusal, and
 * the browser's last words, when it ends, cannot start or stays silent. Afterwards its words are only drained, so
 * the browser never blocks on a full pipe.
 */
async function answeredProduct(browser, devTools) {
  const heard = { text: "" };
  const keepWords = (chunk) => {
    heard.text += chunk;
  };
  const starting = new AbortController();
  browser.stderr.on("data", keepWords);
  const ended = endOfStart(browser, heard, starting.signal);
  try {
    // A pipe that closes means the browser ended: the refusal with its last words says so, not the pipe's error.
    return await Promise.race([browserProduct(devTools).catch(() => ended), ended]);
  } finally {
    starting.abort();
    browser.stderr.off("data", keepWords).resume();
  }
}

/**
 * Rejects with why the start ended without an answer: the browser ended, could not start, or took too long.
 * @returns {Promise<never>}
 */
async function endOfStart(browser, heard, signal) {
  const why = await Promise.race([
    once(browser, "exit", { signal }).then(
      () => "the browser ended before it answered on its debugging pipe",
      (error) => `the browser could not be started (${error.code})`,
    ),
    waitFor(START_TIMEOUT_MS, "the browser did not answer on its debugging pipe in time", { signal }),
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
