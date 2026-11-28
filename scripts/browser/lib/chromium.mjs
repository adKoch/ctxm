// The port to the browser: starts the flake's Chromium headless for one driver, on a debugging pipe, reads its
// listeners at its start and again before its stop, and stops it. The browser opens no port: the check speaks DevTools
// over two descriptors only the browser gets (devtools.mjs). What it is given: browser-surroundings.mjs. The decisions
// are in guards.mjs; this file only reads, starts and stops.

import { once } from "node:events";
import { rmSync } from "node:fs";
import { setTimeout as waitFor } from "node:timers/promises";
import { stoppedAtExit } from "./at-exit.mjs";
import { browserCommand, browserSurroundings, debuggingPipeOf, makeThrowawayFolders } from "./browser-surroundings.mjs";
import { startEndingWithCheck } from "./children.mjs";
import { browserProduct, connectDevTools, PipeClosed } from "./devtools.mjs";
import {
  processesOfBrowser,
  Refusal,
  refuseBrowserNotTheFlakes,
  refuseListeningBrowser,
  refuseSetprivNotTheFlakes,
} from "./guards.mjs";
import { listenersHeldBy } from "./listeners.mjs";
import { hasEnded, killIfAlive, pause, runningProcesses } from "./processes.mjs";

/** @typedef {import("node:child_process").ChildProcess} ChildProcess */
/** @typedef {import("./browser-surroundings.mjs").ThrowawayFolders} ThrowawayFolders */
const START_TIMEOUT_MS = 20_000;
const STOP_WAIT_MS = 3_000;
const STOP_POLL_MS = 20;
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
 * @typedef {object} StartedBrowser
 * @property {import("./devtools.mjs").DevTools} devTools
 * @property {import("./devtools.mjs").Pipe} pipe the check's ends of its debugging pipe, which devTools speaks on
 * @property {string} product what the browser calls itself
 * @property {() => void} refuseLateListeners throws a Refusal when the browser holds a listener the start would have
 *   refused; call it before the stop, so one opened during the run is seen
 * @property {ThrowawayFolders} folders where it writes; removed by `stop`
 * @property {() => void} stop may be called twice
 */

/**
 * Starts the browser with a fresh profile inside `place.folder` and waits until it answers on its debugging pipe.
 * @param {BrowserPlace} place @returns {Promise<StartedBrowser>}
 */
export function startBrowser(place) {
  return startBrowserOn(place, THIS_HOST);
}

/**
 * startBrowser through the given ports. Every guard of the start is here, so a test with doubles sees each one; the
 * two programs are refused before a folder is made.
 * @param {BrowserPlace} place @param {typeof THIS_HOST} host @returns {Promise<StartedBrowser>}
 */
export async function startBrowserOn({ binary, setpriv, cacheFolder, folder }, host) {
  refuseBrowserNotTheFlakes(binary);
  refuseSetprivNotTheFlakes(setpriv);
  const folders = makeThrowawayFolders(cacheFolder, folder);
  const browser = host.startChild(setpriv, browserCommand(binary, folders), browserSurroundings(folders));
  const stop = stoppedAtExit("the browser", () => stopBrowser(browser, folders));
  try {
    const pipe = debuggingPipeOf(browser);
    const devTools = connectDevTools(pipe);
    const product = await answeredProduct(browser, devTools);
    refuseListeningBrowser(host.listenersHeldBy(processesOf(browser, folders)), folders.temporary);
    const refuseLate = () => refuseLateListeners(browser, folders, host);
    return { devTools, pipe, product, folders, refuseLateListeners: refuseLate, stop };
  } catch (error) {
    stop();
    throw error;
  }
}

/**
 * The PIDs of the process that was started and of the processes it started for itself.
 * @param {ChildProcess} browser @param {ThrowawayFolders} folders
 */
function processesOf(browser, folders) {
  return [/** @type {number} */ (browser.pid), ...processesOfBrowser(runningProcesses(), folders)];
}

/**
 * The start's guard, read again. A browser that has ended has no own socket to vouch for the reading, and nothing of
 * it may still listen once its stop has run, so it is not read.
 * @param {ChildProcess} browser @param {ThrowawayFolders} folders @param {typeof THIS_HOST} host
 */
function refuseLateListeners(browser, folders, host) {
  if (hasEnded(browser)) return;
  refuseListeningBrowser(host.listenersHeldBy(processesOf(browser, folders)), folders.temporary);
}

/**
 * Resolves with what the browser calls itself, its first answer on the pipe: it is up. Rejects with a Refusal, and
 * the browser's last words, when it ends, cannot start, stays silent or answers with an error. Afterwards its words
 * are only drained, so the browser never blocks on a full pipe.
 * @param {ChildProcess} browser @param {import("./devtools.mjs").DevTools} devTools
 */
async function answeredProduct(browser, devTools) {
  const heard = { text: "" };
  const keepWords = (/** @type {string | Buffer} */ chunk) => {
    heard.text += chunk;
  };
  const starting = new AbortController();
  const stderr = /** @type {import("node:stream").Readable} */ (browser.stderr);
  stderr.on("data", keepWords);
  const ended = endOfStart(browser, heard, starting.signal);
  try {
    return await Promise.race([browserProduct(devTools).catch((error) => unanswered(error, ended)), ended]);
  } finally {
    starting.abort();
    stderr.off("data", keepWords).resume();
  }
}

/**
 * A pipe that closed means the browser ended: the refusal with its last words says so, not the pipe's error.
 * @param {Error} error @param {Promise<never>} ended
 */
function unanswered(error, ended) {
  if (error instanceof PipeClosed) return ended;
  throw new Refusal(`the browser refused its first command on its debugging pipe (${error.message}); it was stopped`);
}

/**
 * @param {ChildProcess} browser @param {{ text: string }} heard @param {AbortSignal} signal
 * @returns {Promise<never>} rejected with why the start got no answer: the browser ended, failed or took too long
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

/** @param {string} text */
function lastLines(text) {
  return text.trim().split("\n").slice(-3).join(" | ") || "nothing";
}

/**
 * Stops by PID only: the process this file started, then what it left running. That is its children, and its crash
 * handler, which the browser starts in a session of its own and which no switch turns off (with
 * --disable-crashpad-for-testing no page loads). The folders go only once nothing of it runs.
 * @param {ChildProcess} browser @param {ThrowawayFolders} folders
 */
function stopBrowser(browser, folders) {
  browser.kill("SIGKILL");
  stopWhatIsLeft(folders);
}

/**
 * Stops by PID what is left of a browser whose own process has ended or was never this one's to stop (the kill
 * check's), then removes its folders; throws when its processes still run.
 * @param {ThrowawayFolders} folders
 */
export function stopWhatIsLeft(folders) {
  killUntilGone(folders);
  for (const folder of Object.values(folders)) {
    rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
  }
}

/**
 * They end a moment after the browser; one still running would write into its folder after the removal.
 * @param {ThrowawayFolders} folders
 */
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
