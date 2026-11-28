// The two guards the run reaches only through a caller, tested at that call: the second reading of the browser's
// listeners, called by driver-run.mjs when a driver ends, and the check of the temporary folder the kill check's holder
// names, called before the kill check removes it. Each is tested with doubles in place of the browser and the holder.
// The guards themselves: start.test.mjs and guards.test.mjs.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";
import { runDriver } from "../lib/driver-run.mjs";
import { Refusal } from "../lib/guards.mjs";
import { checkBrowserEndsWithKill } from "../lib/kill-check.mjs";
import { refusedFor } from "./refusals.mjs";

const LATE_LISTENER =
  "the browser holds a listening socket outside its temporary folder (tcp 127.0.0.1:9222); it was stopped";
const NO_DRIVING = { name: "double", fixtures: [], inDefaultRun: false, drive: async () => {} };
/** @type {string} */
let scratch;
/**
 * The holders of the test that runs: one that outlives a failed test is killed.
 * @type {import("node:child_process").ChildProcess[]}
 */
let holders;

beforeEach(() => {
  scratch = mkdtempSync(join(tmpdir(), "browser-call-sites-"));
  holders = [];
});

afterEach(() => {
  for (const holder of holders) holder.kill("SIGKILL");
  rmSync(scratch, { recursive: true, force: true });
});

/**
 * The run as check.mjs makes it, with programs that are never started: the tests start doubles.
 * @param {string} folder
 */
function runIn(folder) {
  return { binary: "chromium", setpriv: "setpriv", ctxm: "ctxm", cacheFolder: scratch, folder };
}

/**
 * A browser double for runDriver: it holds `late` for the second reading and counts its stops. It stands for the
 * server and browser of browseServedRoot, whose type it does not have: the driver here drives nothing.
 * @param {boolean} late
 */
function doubleBrowsing(late) {
  const browsing = {
    stops: 0,
    product: "Double/1",
    address: "http://127.0.0.1:1/#token=none",
    page: { saveScreenshot: async () => {} },
    refuseLateListeners: () => {
      if (late) throw new Refusal(LATE_LISTENER);
    },
    close: () => {
      browsing.stops += 1;
    },
  };
  return browsing;
}

// catches: the second reading of the browser's listeners is no longer called when a driver ends (start.test.mjs calls
// the function itself), so a listener opened during a run passes, or the browser is left running after its refusal.
test("a driver whose browser listened late ends the run with a refusal naming it, after the browser's stop", async () => {
  const browsing = doubleBrowsing(true);
  const run = runIn(mkdtempSync(join(scratch, "run-")));
  await assert.rejects(
    runDriver(NO_DRIVING, run, async () => /** @type {any} */ (browsing)),
    refusedFor("the driver double: the browser holds a listening socket outside its temporary folder"),
  );
  assert.equal(browsing.stops, 1, "the browser was stopped once");
});

// catches: the call refuses a browser that did not listen late, so every run would end refused.
test("a driver whose browser did not listen late ends with its result and one stop", async () => {
  const browsing = doubleBrowsing(false);
  const run = runIn(mkdtempSync(join(scratch, "run-")));
  const result = await runDriver(NO_DRIVING, run, async () => /** @type {any} */ (browsing));
  assert.equal(result.failures, 0);
  assert.equal(browsing.stops, 1);
});

/**
 * A holder that says it holds a browser with this temporary folder, and then waits to be KILLed. It hands over no
 * end of a pipe, so a kill check that took the name throws before its removal: for names that must never reach one
 * (an empty or a relative name would be read against the test's own folder).
 * @param {string} temporary
 */
function holderNaming(temporary) {
  return holderSaying(temporary, { send: "process.send(said)", stdin: "ignore" });
}

/**
 * Like holderNaming, but it hands over its end of a pipe as the real holder does, so the check reaches its removal.
 * @param {string} temporary
 */
function holderHandingPipeNaming(temporary) {
  return holderSaying(temporary, { send: "process.send(said, process.stdin, { keepOpen: true })", stdin: "pipe" });
}

/** @param {string} temporary @param {{ send: string, stdin: "ignore" | "pipe" }} program */
function holderSaying(temporary, { send, stdin }) {
  const said = JSON.stringify({ product: "Double/1", folders: { temporary } });
  const program = `const said = ${said}; ${send}; setInterval(() => {}, 1000);`;
  return () => {
    const holder = spawn(process.execPath, ["-e", program], { stdio: [stdin, "ignore", "pipe", "ipc"] });
    holders.push(holder);
    return holder;
  };
}

// catches: the kill check removes whatever folder its holder names (here the folder of a file that must stay), as
// the check of the holder's folder was dropped from the call (guards.test.mjs tests the check itself). What was
// removed is read before the refusal, so a check that removes the folder fails on that, refused or not.
test("a holder naming a folder that is not the browser's temporary one is refused, and nothing is removed", async () => {
  const precious = join(scratch, "precious");
  mkdirSync(precious);
  writeFileSync(join(precious, "keep.txt"), "kept\n");
  const named = [precious, `${precious}/`].map((name) => ({ name, start: holderHandingPipeNaming(name) }));
  named.push(...["relative", ""].map((name) => ({ name, start: holderNaming(name) })));
  for (const { name, start } of named) {
    const run = runIn(mkdtempSync(join(scratch, "run-")));
    const refusal = await checkBrowserEndsWithKill(run, start).then(
      () => undefined,
      (error) => error,
    );
    assert.ok(existsSync(join(precious, "keep.txt")), `a folder named ${JSON.stringify(name)} was removed`);
    const refused = refusedFor("is not of the browser's form")(refusal);
    assert.ok(refused, `a folder named ${JSON.stringify(name)} gave ${refusal}`);
  }
});
