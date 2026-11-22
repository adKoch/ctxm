// The starts of the check's children. The browser's (lib/chromium.mjs's startBrowserOn) with doubles in place of
// the browser and the kernel's tables: each guard must be called there, and a refused start leaves nothing behind.
// The server's (lib/server.mjs) with a stand-in program and the shell's own setpriv (CTXM_SETPRIV): the child must
// end with the process that started it. The doubles are Node processes; no browser starts.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";
import { setTimeout as waitFor } from "node:timers/promises";
import { startBrowserOn } from "../lib/chromium.mjs";
import { Refusal } from "../lib/guards.mjs";
import { startServer } from "../lib/server.mjs";

const FLAKE_CHROMIUM = `/nix/store/${"0".repeat(32)}-chromium-155.0.8059.39/bin/chromium`;
const FLAKE_SETPRIV = `/nix/store/${"0".repeat(32)}-util-linux-minimal-2.42.3-bin/bin/setpriv`;
const SERVER = new URL("../lib/server.mjs", import.meta.url).href;
// Answers every command on the debugging pipe (its descriptors 3 and 4) as a browser called Double/1.
const ANSWERING_BROWSER = `const net = require("node:net");
const answers = new net.Socket({ fd: 4 });
new net.Socket({ fd: 3 }).on("data", (commands) => {
  for (const command of String(commands).split("\\0").filter(Boolean)) {
    answers.write(JSON.stringify({ id: JSON.parse(command).id, result: { product: "Double/1" } }) + "\\0");
  }
});`;
// Prints an address as `ctxm serve` does, after leaving its PID in the file PID_MARK names; then it stays.
const STANDIN_SERVER = `#!${process.execPath}
require("node:fs").writeFileSync(process.env.PID_MARK, String(process.pid));
console.log("http://127.0.0.1:1/#token=none");
setInterval(() => {}, 1000);
`;
// Stands for the check: starts the stand-in server as the check starts `ctxm serve`, says so, and stays.
const CHECK_WITH_A_SERVER = `import { startServer } from ${JSON.stringify(SERVER)};
const { STANDIN, CTXM_SETPRIV, PID_MARK } = process.env;
await startServer({ ctxm: STANDIN, setpriv: CTXM_SETPRIV }, { PID_MARK });
console.log("started");
setInterval(() => {}, 1000);`;
const ENDS_WITHIN_MS = 5_000;
let place;
/** The doubles started by the test that runs: a test that failed before its stop must not leave one running. */
let started;

beforeEach(() => {
  const cacheFolder = mkdtempSync(join(tmpdir(), "browser-start-test-"));
  place = { binary: FLAKE_CHROMIUM, setpriv: FLAKE_SETPRIV, cacheFolder, folder: join(cacheFolder, "driver") };
  mkdirSync(place.folder);
  started = [];
});

afterEach(() => {
  for (const child of started) child.kill("SIGKILL");
  rmSync(place.cacheFolder, { recursive: true, force: true });
});

/**
 * A host that starts the answering double for any command, and whose tables show `listeners` for whatever processes
 * they are read for; `readFor` keeps those PIDs.
 */
function doubleHost(listeners) {
  const host = { startChild, listenersHeldBy, readFor: undefined };
  function startChild(_setpriv, _command, surroundings) {
    const child = spawn(process.execPath, ["-e", ANSWERING_BROWSER], surroundings);
    started.push(child);
    return child;
  }
  function listenersHeldBy(pids) {
    host.readFor = pids;
    return listeners;
  }
  return host;
}

async function expectNothingLeft() {
  for (const child of started) {
    if (child.exitCode === null && child.signalCode === null) await once(child, "exit");
  }
  assert.deepEqual(readdirSync(place.folder), [], "the profile and the home are removed");
}

// catches: the browser's listening sockets are no longer read at the start, so one with a debugging port is driven.
test("a start whose browser holds a listening TCP socket is refused and stopped", async () => {
  const host = doubleHost([{ kind: "tcp", where: "127.0.0.1:9222", inode: "71" }]);
  await assert.rejects(startBrowserOn(place, host), Refusal);
  assert.equal(started.length, 1);
  await expectNothingLeft();
});

// catches: a probe hands the start a host browser by name and it is started.
test("a start with a browser that is not the flake's starts nothing", async () => {
  const host = doubleHost([]);
  await assert.rejects(startBrowserOn({ ...place, binary: "google-chrome" }, host), Refusal);
  assert.equal(started.length, 0);
  assert.equal(existsSync(join(place.folder, "profile")), false);
});

// catches: a probe hands the start a host setpriv by name and the browser is started through it.
test("a start with a setpriv that is not the flake's starts nothing", async () => {
  const host = doubleHost([]);
  await assert.rejects(startBrowserOn({ ...place, setpriv: "setpriv" }, host), Refusal);
  assert.equal(started.length, 0);
  assert.equal(existsSync(join(place.folder, "profile")), false);
});

// catches: the start refuses the normal browser, which answers on its pipe and holds no listener the guard minds,
// so every refusal above would pass for no reason; or it reads the listeners of no process, so none is ever found.
test("a start whose browser answers on its pipe is accepted, and its stop leaves nothing", async () => {
  const host = doubleHost([]);
  const browser = await startBrowserOn(place, host);
  assert.deepEqual(host.readFor, [started[0].pid]);
  assert.equal(browser.product, "Double/1");
  assert.deepEqual(await browser.devTools.send("Target.createTarget"), { product: "Double/1" });
  browser.stop();
  await expectNothingLeft();
});

/** The stand-in server as a program in the test's folder, and the file it leaves its PID in. */
function makeStandinServer() {
  const standin = join(place.cacheFolder, "ctxm");
  writeFileSync(standin, STANDIN_SERVER, { mode: 0o755 });
  return { STANDIN: standin, PID_MARK: join(place.cacheFolder, "server.pid") };
}

/** Starts the check's stand-in and waits until it started its server. @returns the two processes' PIDs */
async function startCheckWithServer(standin) {
  const check = spawn(process.execPath, ["--input-type=module", "-e", CHECK_WITH_A_SERVER], {
    env: { CTXM_SETPRIV: process.env.CTXM_SETPRIV, ...standin },
    stdio: ["ignore", "pipe", "inherit"],
  });
  started.push(check);
  const ended = once(check, "exit").then(() => "ended");
  assert.notEqual(await Promise.race([once(check.stdout, "data"), ended]), "ended", "the check's stand-in started");
  return { check: check.pid, server: Number(readFileSync(standin.PID_MARK, "utf8")) };
}

/** Whether the process named by the PID is gone before the time is up. */
async function endsWithin(pid, milliseconds) {
  for (let waited = 0; existsSync(`/proc/${pid}`) && waited < milliseconds; waited += 20) await waitFor(20);
  return !existsSync(`/proc/${pid}`);
}

/** Ends, by its PID, a stand-in server that outlived its test: only while the PID still runs the stand-in. */
function killStandinLeft(pid, standin) {
  const runs = existsSync(`/proc/${pid}`) && readFileSync(`/proc/${pid}/cmdline`, "utf8").includes(standin.STANDIN);
  if (runs) process.kill(pid, "SIGKILL");
}

// catches: a child started without setpriv's --pdeathsig, so a KILL of the check leaves its `ctxm serve` listening.
test("a server the check started ends when the check's process is killed", { timeout: 30_000 }, async () => {
  const standin = makeStandinServer();
  const { check, server } = await startCheckWithServer(standin);
  try {
    assert.equal(existsSync(`/proc/${server}`), true, "the server runs while the check does");
    process.kill(check, "SIGKILL");
    assert.equal(await endsWithin(server, ENDS_WITHIN_MS), true, `the server (PID ${server}) ended with the check`);
  } finally {
    killStandinLeft(server, standin);
  }
});

/** A server that started where a refusal was due is stopped, so the failing test ends instead of waiting on it. */
function stopIfStarted(start) {
  start.then(
    (server) => server.stop(),
    () => {},
  );
}

// catches: the server's start hands any setpriv on, so one of the host's starts `ctxm serve`.
test("a server start with a setpriv that is not the flake's starts nothing", async () => {
  const standin = makeStandinServer();
  const start = startServer({ ctxm: standin.STANDIN, setpriv: "setpriv" }, standin);
  stopIfStarted(start);
  await assert.rejects(start, Refusal);
  assert.equal(existsSync(standin.PID_MARK), false);
});
