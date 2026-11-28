// The browser's start (lib/chromium.mjs's startBrowserOn) with doubles in place of the browser and the kernel's
// tables (doubles.mjs): each guard must be called there, and a refused start leaves nothing behind. The server's
// start and the children's end: children.test.mjs.

import assert from "node:assert/strict";
import { once } from "node:events";
import { existsSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";
import { startBrowserOn } from "../lib/chromium.mjs";
import { Refusal } from "../lib/guards.mjs";
import { ANSWERS, doubleHost, makeBrowserPlace, ownSocket, ownSocketOnly } from "./doubles.mjs";
import { refusedFor } from "./refusals.mjs";

/** Well under the 20 s the start waits for a browser that does not answer. */
const AT_ONCE_MS = 5_000;
/** @type {ReturnType<typeof makeBrowserPlace>} */
let place;
/**
 * The doubles started by the test that runs: a test that failed before its stop must not leave one running.
 * @type {import("node:child_process").ChildProcess[]}
 */
let started;

beforeEach(() => {
  place = makeBrowserPlace();
  started = [];
});

afterEach(() => {
  for (const child of started) child.kill("SIGKILL");
  rmSync(place.cacheFolder, { recursive: true, force: true });
});

/** @param {ReturnType<typeof import("./doubles.mjs").doubleHost>} host */
async function expectNothingLeft(host) {
  for (const child of started) {
    if (child.exitCode === null && child.signalCode === null) await once(child, "exit");
  }
  assert.deepEqual(readdirSync(place.folder), [], "the profile and the home are removed");
  assert.equal(existsSync(/** @type {string} */ (host.temporary)), false, "the temporary folder is removed");
}

// catches: the browser's listening sockets are no longer read at the start, so one with a debugging port is driven.
test("a start whose browser holds a listening TCP socket is refused and stopped", async () => {
  /** @type {import("../lib/listeners.mjs").Listener} */
  const tcp = { kind: "tcp", where: "127.0.0.1:9222", inode: "71" };
  const host = doubleHost(started, (temporary) => [ownSocket(temporary), tcp]);
  await assert.rejects(startBrowserOn(place, host), refusedFor("outside its temporary folder"));
  assert.equal(started.length, 1);
  await expectNothingLeft(host);
});

// catches: the check goes on when it could not see the browser's sockets (a reader that finds nothing, a PID gone).
test("a start whose browser's sockets could not be seen is refused and stopped", async () => {
  const host = doubleHost(started, () => []);
  await assert.rejects(startBrowserOn(place, host), refusedFor("could not be seen"));
  await expectNothingLeft(host);
});

// catches: the start compares the browser's unix sockets with another folder than the temporary one it gave it.
test("a start whose browser listens on a unix socket beside its temporary folder is refused", async () => {
  /** @type {(temporary: string) => import("../lib/listeners.mjs").Listener} */
  const beside = (temporary) => ({ kind: "unix", where: `${temporary}-other/socket`, inode: "72" });
  const host = doubleHost(started, (temporary) => [ownSocket(temporary), beside(temporary)]);
  await assert.rejects(startBrowserOn(place, host), refusedFor("outside its temporary folder"));
  await expectNothingLeft(host);
});

// catches: a probe hands the start a host browser by name and it is started.
test("a start with a browser that is not the flake's starts nothing", async () => {
  const host = doubleHost(started, ownSocketOnly);
  await assert.rejects(startBrowserOn({ ...place, binary: "google-chrome" }, host), Refusal);
  assert.equal(started.length, 0);
  assert.equal(existsSync(join(place.folder, "profile")), false);
});

// catches: a probe hands the start a host setpriv by name and the browser is started through it.
test("a start with a setpriv that is not the flake's starts nothing", async () => {
  const host = doubleHost(started, ownSocketOnly);
  await assert.rejects(startBrowserOn({ ...place, setpriv: "setpriv" }, host), Refusal);
  assert.equal(started.length, 0);
  assert.equal(existsSync(join(place.folder, "profile")), false);
});

// catches: the start refuses the normal browser, which answers on its pipe and holds only its own socket, so every
// refusal above would pass for no reason; or it reads the listeners of no process, so none is ever found.
test("a start whose browser answers on its pipe is accepted, and its stop leaves nothing", async () => {
  const host = doubleHost(started, ownSocketOnly);
  const browser = await startBrowserOn(place, host);
  assert.deepEqual(host.readFor, [started[0].pid]);
  assert.equal(browser.product, "Double/1");
  assert.deepEqual(await browser.devTools.send("Target.createTarget"), { product: "Double/1" });
  browser.stop();
  await expectNothingLeft(host);
});

// catches: an error answer to the start's first command is taken for no answer, so the start waits 20 s for nothing.
test("a start whose browser answers its first command with an error is refused at once and stopped", async () => {
  const host = doubleHost(started, ownSocketOnly, ANSWERS.error);
  const startedAt = Date.now();
  await assert.rejects(startBrowserOn(place, host), refusedFor("refused its first command"));
  assert.ok(Date.now() - startedAt < AT_ONCE_MS, `refused after ${Date.now() - startedAt} ms`);
  await expectNothingLeft(host);
});

// catches: the listeners are read only at the start, so one the browser opens during a run is never seen; or the
// second reading refuses the browser's own socket, so every run ends refused.
test("a listener opened after the start is refused at the second reading, and the stop leaves nothing", async () => {
  /** @type {import("../lib/listeners.mjs").Listener[]} */
  const openedLate = [];
  const host = doubleHost(started, (temporary) => [ownSocket(temporary), ...openedLate]);
  const browser = await startBrowserOn(place, host);
  browser.refuseLateListeners();
  openedLate.push({ kind: "tcp", where: "127.0.0.1:9222", inode: "73" });
  assert.throws(() => browser.refuseLateListeners(), refusedFor("outside its temporary folder"));
  assert.deepEqual(host.readFor, [started[0].pid]);
  browser.stop();
  await expectNothingLeft(host);
});
