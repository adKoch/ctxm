// The children's port (lib/children.mjs) and the server's start through it (lib/server.mjs), with a stand-in
// program and the shell's own setpriv (CTXM_SETPRIV): a child must end with the process that started it, start only
// as the port allows, and get no descriptor of a browser's debugging pipe.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, readdirSync, readFileSync, readlinkSync, rmSync } from "node:fs";
import { afterEach, beforeEach, test } from "node:test";
import { setTimeout as waitFor } from "node:timers/promises";
import { startEndingWithCheck } from "../lib/children.mjs";
import { startBrowserOn } from "../lib/chromium.mjs";
import { Refusal } from "../lib/guards.mjs";
import { startServer } from "../lib/server.mjs";
import { doubleHost, makeBrowserPlace, makeStandinServer, ownSocketOnly } from "./doubles.mjs";
import { refusedFor } from "./refusals.mjs";

const SERVER = new URL("../lib/server.mjs", import.meta.url).href;
// Stands for the check: starts the stand-in server as the check starts `ctxm serve`, says so, and stays.
const CHECK_WITH_A_SERVER = `import { startServer } from ${JSON.stringify(SERVER)};
const { STANDIN, CTXM_SETPRIV, PID_MARK } = process.env;
await startServer({ ctxm: STANDIN, setpriv: CTXM_SETPRIV }, { PID_MARK });
console.log("started");
setInterval(() => {}, 1000);`;
const ENDS_WITHIN_MS = 5_000;
/** The flake's setpriv: every shell of the flake sets CTXM_SETPRIV (children.mjs), so these tests always have it. */
const SETPRIV = /** @type {string} */ (process.env.CTXM_SETPRIV);
/** @type {ReturnType<typeof makeBrowserPlace>} */
let place;
/** @type {ReturnType<typeof makeStandinServer>} */
let standin;
/**
 * The processes started by the test that runs: a test that failed before its stop must not leave one running.
 * @type {import("node:child_process").ChildProcess[]}
 */
let started;

beforeEach(() => {
  place = makeBrowserPlace();
  standin = makeStandinServer(place.cacheFolder);
  started = [];
});

afterEach(() => {
  for (const child of started) child.kill("SIGKILL");
  killStandinLeft();
  rmSync(place.cacheFolder, { recursive: true, force: true });
});

/** Ends, by its PID, a stand-in server that outlived its test: only while the PID still runs the stand-in. */
function killStandinLeft() {
  if (!existsSync(standin.PID_MARK)) return;
  const pid = Number(readFileSync(standin.PID_MARK, "utf8"));
  const runs = existsSync(`/proc/${pid}`) && readFileSync(`/proc/${pid}/cmdline`, "utf8").includes(standin.STANDIN);
  if (runs) process.kill(pid, "SIGKILL");
}

/** Starts the check's stand-in and waits until it started its server. @returns the two processes' PIDs */
async function startCheckWithServer() {
  const check = spawn(process.execPath, ["--input-type=module", "-e", CHECK_WITH_A_SERVER], {
    env: { CTXM_SETPRIV: SETPRIV, ...standin },
    stdio: ["ignore", "pipe", "inherit"],
  });
  started.push(check);
  const ended = once(check, "exit").then(() => "ended");
  assert.notEqual(await Promise.race([once(check.stdout, "data"), ended]), "ended", "the check's stand-in started");
  return { check: /** @type {number} */ (check.pid), server: Number(readFileSync(standin.PID_MARK, "utf8")) };
}

/**
 * Whether the process named by the PID is gone before the time is up.
 * @param {number} pid
 * @param {number} milliseconds
 */
async function endsWithin(pid, milliseconds) {
  for (let waited = 0; existsSync(`/proc/${pid}`) && waited < milliseconds; waited += 20) await waitFor(20);
  return !existsSync(`/proc/${pid}`);
}

// catches: a child started without setpriv's --pdeathsig, so a KILL of the check leaves its `ctxm serve` listening.
test("a server the check started ends when the check's process is killed", { timeout: 30_000 }, async () => {
  const { check, server } = await startCheckWithServer();
  assert.equal(existsSync(`/proc/${server}`), true, "the server runs while the check does");
  process.kill(check, "SIGKILL");
  assert.equal(await endsWithin(server, ENDS_WITHIN_MS), true, `the server (PID ${server}) ended with the check`);
});

/**
 * A server that started where a refusal was due is stopped, so the failing test ends instead of waiting on it.
 * @param {Promise<{ stop: () => void }>} start
 */
function stopIfStarted(start) {
  start.then(
    (server) => server.stop(),
    () => {},
  );
}

// catches: the server's start hands any setpriv on, so one of the host's starts `ctxm serve`.
test("a server start with a setpriv that is not the flake's starts nothing", async () => {
  const start = startServer({ ctxm: standin.STANDIN, setpriv: "setpriv" }, standin);
  stopIfStarted(start);
  await assert.rejects(start, refusedFor("setpriv is not the flake's"));
  assert.equal(existsSync(standin.PID_MARK), false);
});

// catches: the port no longer checks the program's name, so setpriv looks `ctxm` up on PATH and starts the host's.
test("a server start whose program is named without its whole path starts nothing", async () => {
  const start = startServer({ ctxm: "ctxm-by-name-only", setpriv: SETPRIV }, standin);
  stopIfStarted(start);
  await assert.rejects(start, refusedFor("without its whole path"));
  assert.equal(existsSync(standin.PID_MARK), false);
});

// catches: a detached child leaves the budget's process group, so the budget's stop no longer reaches it.
test("a child asked to start detached is refused and starts nothing", () => {
  /** @type {import("node:child_process").SpawnOptions} */
  const options = { env: standin, stdio: "ignore", detached: true };
  const start = () => started.push(startEndingWithCheck(SETPRIV, [standin.STANDIN], options));
  assert.throws(start, Refusal);
  assert.equal(started.length, 0);
});

/**
 * @param {number} pid @returns {Set<string>} what each of the process's descriptors is, as /proc names it; one closed
 *   before it is read (the listing's own) is left out
 */
function descriptorLinksOf(pid) {
  const folder = `/proc/${pid}/fd`;
  const links = readdirSync(folder).flatMap((fd) => linkOrNone(`${folder}/${fd}`));
  return new Set(links);
}

/** @param {string} path */
function linkOrNone(path) {
  try {
    return [readlinkSync(path)];
  } catch (/** @type {any} */ error) {
    if (error.code === "ENOENT") return [];
    throw error;
  }
}

// catches: a descriptor of a browser's debugging pipe reaches another child (one left open across exec), which could
// then drive that browser.
test("a child started beside an open debugging pipe holds neither of its ends", async () => {
  const before = descriptorLinksOf(process.pid);
  const browser = await startBrowserOn(place, doubleHost(started, ownSocketOnly));
  try {
    const checkEnds = [...descriptorLinksOf(process.pid)].filter((link) => !before.has(link));
    const browserEnds = [3, 4].map((fd) => readlinkSync(`/proc/${started[0].pid}/fd/${fd}`));
    assert.ok(checkEnds.length >= 2, "the check holds its ends of the pipe");
    const server = await startServer({ ctxm: standin.STANDIN, setpriv: SETPRIV }, standin);
    const held = descriptorLinksOf(Number(readFileSync(standin.PID_MARK, "utf8")));
    server.stop();
    for (const end of [...checkEnds, ...browserEnds]) assert.equal(held.has(end), false, `the server holds ${end}`);
  } finally {
    browser.stop();
  }
});
