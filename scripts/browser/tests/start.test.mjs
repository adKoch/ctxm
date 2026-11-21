// The start of a browser (lib/chromium.mjs's startBrowserOn) with doubles in place of the browser and the kernel's
// tables: each guard must be called there, before anything connects, and a refused start leaves nothing behind.
// The double is a Node process that announces a DevTools address and listens on nothing.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";
import { startBrowserOn } from "../lib/chromium.mjs";
import { Refusal } from "../lib/guards.mjs";

const FLAKE_CHROMIUM = `/nix/store/${"0".repeat(32)}-chromium-155.0.8059.39/bin/chromium`;
const LOOPBACK_URL = "ws://127.0.0.1:37313/devtools/browser/38d95ba9-270c-40ff-9249-8266ce5dc963";
let place;
/** The doubles started by the test that runs: a test that failed before its stop must not leave one running. */
let started;

beforeEach(() => {
  const cacheFolder = mkdtempSync(join(tmpdir(), "browser-start-test-"));
  place = { binary: FLAKE_CHROMIUM, cacheFolder, folder: join(cacheFolder, "driver") };
  mkdirSync(place.folder);
  started = [];
});

afterEach(() => {
  for (const child of started) child.kill("SIGKILL");
  rmSync(place.cacheFolder, { recursive: true, force: true });
});

/** A host whose browser announces `announced` and whose tables show `listening` on every port. */
function doubleHost(announced, listening) {
  const spawnBrowser = () => {
    const announce = `process.stderr.write(${JSON.stringify(`DevTools listening on ${announced}\n`)});setInterval(()=>{},1e3)`;
    const child = spawn(process.execPath, ["-e", announce], { stdio: ["ignore", "ignore", "pipe"] });
    started.push(child);
    return child;
  };
  return { spawnBrowser, listenersOn: () => listening };
}

async function expectNothingLeft() {
  for (const child of started) {
    if (child.exitCode === null && child.signalCode === null) await once(child, "exit");
  }
  assert.deepEqual(readdirSync(place.folder), [], "the profile and the home are removed");
}

// catches: the announced address is no longer checked at the start, so a browser on 0.0.0.0 is connected to.
test("a start whose browser announces a DevTools address beyond loopback is refused and stopped", async () => {
  const host = doubleHost("ws://0.0.0.0:37313/devtools/browser/38d95ba9", ["127.0.0.1"]);
  await assert.rejects(startBrowserOn(place, host), Refusal);
  assert.equal(started.length, 1);
  await expectNothingLeft();
});

// catches: the kernel's tables are no longer read at the start, so a port open to the network is used.
test("a start whose DevTools port also listens beyond loopback is refused and stopped", async () => {
  const host = doubleHost(LOOPBACK_URL, ["127.0.0.1", "0.0.0.0"]);
  await assert.rejects(startBrowserOn(place, host), Refusal);
  await expectNothingLeft();
});

// catches: a probe hands the start a host browser by name and it is started.
test("a start with a browser that is not the flake's starts nothing", async () => {
  const host = doubleHost(LOOPBACK_URL, ["127.0.0.1"]);
  await assert.rejects(startBrowserOn({ ...place, binary: "google-chrome" }, host), Refusal);
  assert.equal(started.length, 0);
  assert.equal(existsSync(join(place.folder, "profile")), false);
});

// catches: the start refuses the normal loopback-only browser, so every refusal above would pass for no reason.
test("a start on loopback only is accepted, and its stop leaves nothing", async () => {
  const host = doubleHost(LOOPBACK_URL, ["127.0.0.1"]);
  const browser = await startBrowserOn(place, host);
  assert.equal(browser.devToolsUrl, LOOPBACK_URL);
  browser.stop();
  await expectNothingLeft();
});
