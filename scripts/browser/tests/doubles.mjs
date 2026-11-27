// The doubles of the browser check's children, for the tests beside this file: a browser that answers on its
// debugging pipe, a host whose kernel tables are given, and a `ctxm serve` that leaves its PID. They are Node
// processes; no browser starts.

import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const FLAKE_CHROMIUM = `/nix/store/${"0".repeat(32)}-chromium-155.0.8059.39/bin/chromium`;
const FLAKE_SETPRIV = `/nix/store/${"0".repeat(32)}-util-linux-minimal-2.42.3-bin/bin/setpriv`;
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

/**
 * A fresh cache folder with a driver's folder in it, and the two programs of the flake's form (never started: the
 * double host starts its double instead).
 * @returns {import("../lib/chromium.mjs").BrowserPlace}
 */
export function makeBrowserPlace() {
  const cacheFolder = mkdtempSync(join(tmpdir(), "browser-start-test-"));
  const place = { binary: FLAKE_CHROMIUM, setpriv: FLAKE_SETPRIV, cacheFolder, folder: join(cacheFolder, "driver") };
  mkdirSync(place.folder);
  return place;
}

/**
 * A host that starts the answering double for any command, and whose tables show `listenersIn(temporary)` for
 * whatever processes they are read for, `temporary` being the TMPDIR the double was given; `readFor` keeps those PIDs.
 * @param {import("node:child_process").ChildProcess[]} started where each double goes, so a test can stop it
 * @param {(temporary: string) => import("../lib/listeners.mjs").Listener[]} listenersIn
 */
export function doubleHost(started, listenersIn) {
  const host = {
    startChild,
    listenersHeldBy,
    readFor: undefined,
    temporary: /** @type {string | undefined} */ (undefined),
  };
  function startChild(_setpriv, _command, surroundings) {
    host.temporary = surroundings.env.TMPDIR;
    const child = spawn(process.execPath, ["-e", ANSWERING_BROWSER], surroundings);
    started.push(child);
    return child;
  }
  function listenersHeldBy(pids) {
    host.readFor = pids;
    return listenersIn(/** @type {string} */ (host.temporary));
  }
  return host;
}

/**
 * The socket a real browser keeps in its temporary folder.
 * @param {string} temporary @returns {import("../lib/listeners.mjs").Listener}
 */
export function ownSocket(temporary) {
  return { kind: "unix", where: `${temporary}/org.chromium.Chromium.x1/SingletonSocket`, inode: "70" };
}

/** @param {string} temporary */
export function ownSocketOnly(temporary) {
  return [ownSocket(temporary)];
}

/**
 * The stand-in server as a program in the folder, and the file it leaves its PID in.
 * @param {string} folder @returns {{ STANDIN: string, PID_MARK: string }}
 */
export function makeStandinServer(folder) {
  const standin = join(folder, "ctxm");
  writeFileSync(standin, STANDIN_SERVER, { mode: 0o755 });
  return { STANDIN: standin, PID_MARK: join(folder, "server.pid") };
}
