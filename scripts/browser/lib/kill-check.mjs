// The kill check: the real browser, started as every driver's is (chromium.mjs through startEndingWithCheck), ends
// when the process that started it is KILLed, where no stop of at-exit.mjs runs. A holder process
// (../kill-check-holder.mjs) starts one, hands this process its end of the browser's debugging pipe, and is KILLed by
// its PID; the browser's processes are then read from /proc until none is left. Holding that end keeps the pipe
// open, so the browser cannot end on its own when its pipe closes: only the KILL the kernel sends it for setpriv can
// end it. The tests' doubles cannot show this; only the real browser and setpriv can
// (wiki/pages/web-ui/checks/browser-drivers/pipe-and-children.md). It runs before the drivers, alone.

import { once } from "node:events";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { stoppedAtExit } from "./at-exit.mjs";
import { throwawayFoldersIn } from "./browser-surroundings.mjs";
import { startEndingWithCheck } from "./children.mjs";
import { stopWhatIsLeft } from "./chromium.mjs";
import { processesOfBrowser, Refusal, refuseTemporaryNotTheBrowsers } from "./guards.mjs";
import { hasEnded, runningProcesses, waitSynchronouslyFor } from "./processes.mjs";
import { Report } from "./report.mjs";

const NAME = "kill-check";
const HOLDER = fileURLToPath(new URL("../kill-check-holder.mjs", import.meta.url));
const HOLDER_START_MS = 30_000;
/** Measured 38 to 152 ms; pipe-and-children.md promises "within a second". */
const ENDS_WITHIN_MS = 1_000;

/**
 * @param {{ binary: string, setpriv: string, cacheFolder: string, folder: string }} run as check.mjs makes it
 * @param {typeof startHolder} [start] starts the holder; the tests give a holder of doubles
 * @returns {Promise<{ name: string, failures: number, seconds: number, log: string, product: string | undefined }>}
 *   a line of the summary, like a driver's (driver-run.mjs)
 */
export async function checkBrowserEndsWithKill(run, start = startHolder) {
  const started = Date.now();
  const log = join(run.folder, `${NAME}.log`);
  const report = new Report(log);
  const product = await killReporting(run, report, start);
  return { name: NAME, failures: report.failures, seconds: Math.round((Date.now() - started) / 1000), log, product };
}

/**
 * An error fails the check and a refusal ends the run, as a driver's do. What is left is stopped by PID.
 * @param {Parameters<typeof checkBrowserEndsWithKill>[0]} run
 * @param {import("./report.mjs").Report} report
 * @param {typeof startHolder} start
 */
async function killReporting(run, report, start) {
  const folder = join(run.folder, NAME);
  mkdirSync(folder);
  const holder = start(run, folder);
  const stopHolder = stoppedAtExit("the kill check's holder", () => killHolder(holder));
  let held;
  try {
    held = await heldBrowser(holder, folder);
    expectEndsWithKill({ holder, held, report });
    return held.product;
  } catch (error) {
    if (error instanceof Refusal) throw error;
    report.fail(error);
  } finally {
    stopHolder();
    if (held) stopHeldBrowser(held);
  }
}

/**
 * The holder: a process of its own that starts the real browser and hands over its end of the pipe.
 * @param {Parameters<typeof checkBrowserEndsWithKill>[0]} run
 * @param {string} folder
 */
function startHolder(run, folder) {
  return startEndingWithCheck(run.setpriv, [process.execPath, HOLDER, run.cacheFolder, folder], {
    env: { CTXM_CHROMIUM: run.binary, CTXM_SETPRIV: run.setpriv },
    stdio: ["ignore", "ignore", "pipe", "ipc"],
  });
}

/**
 * Lets go of the pipe and stops what is left of the browser by PID: nothing, when the check passed.
 * @param {Awaited<ReturnType<typeof heldBrowser>>} held
 */
function stopHeldBrowser({ pipeEnd, folders }) {
  pipeEnd.destroy();
  stoppedAtExit("the kill check's browser", () => stopWhatIsLeft(folders))();
}

/**
 * Waits for the holder's message. Of its folders only the temporary one is taken, in the browser's form; the others
 * are the holder's folder's own. A folder refused leaves no handle open: the pipe end is destroyed first.
 * @param {import("node:child_process").ChildProcess} holder
 * @param {string} folder
 * @returns {Promise<{ product: string, folders: import("./browser-surroundings.mjs").ThrowawayFolders,
 *   pipeEnd: import("node:net").Socket }>}
 */
async function heldBrowser(holder, folder) {
  const [message, pipeEnd] = await holderMessage(holder);
  const temporary = message?.folders?.temporary;
  refuseKeepingNoHandle(temporary, pipeEnd);
  return { product: String(message.product), folders: { ...throwawayFoldersIn(folder), temporary }, pipeEnd };
}

/**
 * @param {string | undefined} temporary the holder's word for the folder to remove
 * @param {import("node:net").Socket | undefined} pipeEnd closed when the folder is refused; a holder may send none
 */
function refuseKeepingNoHandle(temporary, pipeEnd) {
  try {
    refuseTemporaryNotTheBrowsers(temporary);
  } catch (refusal) {
    pipeEnd?.destroy();
    throw refusal;
  }
}

/**
 * @param {import("node:child_process").ChildProcess} holder
 * @returns {Promise<any[]>} the message and its handle; rejects with the holder's words when it ends first
 */
async function holderMessage(holder) {
  const words = { said: "" };
  /** @type {import("node:stream").Readable} */ (holder.stderr).on("data", (chunk) => {
    words.said += chunk;
  });
  const signal = AbortSignal.timeout(HOLDER_START_MS);
  const ended = once(holder, "exit", { signal }).then(() => {
    throw new Error(
      `the kill check's holder ended before it held a browser: ${words.said.trim() || "it said nothing"}`,
    );
  });
  try {
    return await Promise.race([once(holder, "message", { signal }), ended]);
  } catch (error) {
    throw signal.aborted ? new Error("the kill check's holder held no browser in time") : error;
  }
}

/**
 * The control first: the browser runs while its holder does, or its end would prove nothing.
 * @param {{ holder: import("node:child_process").ChildProcess, held: Awaited<ReturnType<typeof heldBrowser>>,
 *   report: import("./report.mjs").Report }} parts
 */
function expectEndsWithKill({ holder, held, report }) {
  const browserProcesses = () => processesOfBrowser(runningProcesses(), held.folders);
  report.expect(browserProcesses().length > 0, "the held browser runs while its holder does");
  holder.kill("SIGKILL");
  const ended = waitSynchronouslyFor(() => browserProcesses().length === 0, ENDS_WITHIN_MS);
  report.expect(ended, `no process of the browser is left ${ENDS_WITHIN_MS} ms after a KILL of its holder`);
}

/**
 * Its browser ends with it; a holder still up after its KILL would still hold one.
 * @param {import("node:child_process").ChildProcess} holder
 */
function killHolder(holder) {
  holder.kill("SIGKILL");
  if (!waitSynchronouslyFor(() => hasEnded(holder), ENDS_WITHIN_MS)) {
    throw new Error(`it still runs after KILL (PID ${holder.pid}); stop it by its PID`);
  }
}
