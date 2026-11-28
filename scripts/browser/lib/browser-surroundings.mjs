// What the browser is given when chromium.mjs starts it: its switches, its throwaway folders, its environment and its
// descriptors. Everything it may write is a throwaway: its profile and its home inside the driver's folder under
// .cache/, its temporary folder in /tmp (under a long folder, such as a worktree's .cache/, the browser's socket
// there would end it at once with "Socket path too long"). It gets no variable of the host's environment, so no
// session, keyring or display of the host's.

import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { BROWSER_TEMPORARY_PREFIX, refuseProfileOutsideCache } from "./guards.mjs";

// The pipe switch names no address: the browser takes descriptors 3 and 4 and listens on no port.
// The resolver rule makes every name but loopback unknown: without it the browser calls its maker's servers at start.
const ARGUMENTS = [
  "--headless=new",
  "--remote-debugging-pipe",
  "--window-size=1400,1000",
  "--no-first-run",
  "--disable-background-networking",
  "--disable-component-update",
  "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
];
// An address no bus listens on: left to itself the browser finds the host's system bus by its usual path and takes a
// shutdown inhibitor there ("Saving browser state") for as long as it runs.
const NO_BUS = "unix:path=/nonexistent/no-bus-for-the-browser-check";
// No input, no output, its words on a pipe, then the debugging pipe: the browser reads commands on its descriptor 3
// and writes its answers on 4. Node makes each end here close-on-exec, so no other child of the check inherits one.
/** @type {import("node:child_process").StdioOptions} */
const DESCRIPTORS = ["ignore", "ignore", "pipe", "pipe", "pipe"];
const COMMANDS_DESCRIPTOR = 3;
const ANSWERS_DESCRIPTOR = 4;

/**
 * @typedef {object} ThrowawayFolders
 * @property {string} profile inside the driver's folder
 * @property {string} home inside the driver's folder
 * @property {string} temporary in /tmp, its links resolved: the browser's socket there is compared with it by path
 */

/**
 * Makes the browser's folders; a profile outside the cache folder is refused before any is made.
 * @param {string} cacheFolder @param {string} folder the driver's own, inside it @returns {ThrowawayFolders}
 */
export function makeThrowawayFolders(cacheFolder, folder) {
  const { profile, home } = throwawayFoldersIn(folder);
  refuseProfileOutsideCache(realpathSync(cacheFolder), profile);
  mkdirSync(profile);
  mkdirSync(home);
  return { profile, home, temporary: realpathSync(mkdtempSync(BROWSER_TEMPORARY_PREFIX)) };
}

/**
 * @param {string} folder the driver's own, which exists
 * @returns {{ profile: string, home: string }} where the browser's profile and home are, or will be, in it
 */
export function throwawayFoldersIn(folder) {
  return { profile: join(realpathSync(folder), "profile"), home: join(realpathSync(folder), "browser-home") };
}

/** @param {string} binary @param {ThrowawayFolders} folders @returns {string[]} the browser's whole command */
export function browserCommand(binary, { profile }) {
  return [binary, ...ARGUMENTS, `--user-data-dir=${profile}`, "about:blank"];
}

/**
 * @param {ThrowawayFolders} folders
 * @returns {import("node:child_process").SpawnOptions} the browser's environment and descriptors
 */
export function browserSurroundings({ home, temporary }) {
  return {
    env: { HOME: home, TMPDIR: temporary, DBUS_SESSION_BUS_ADDRESS: NO_BUS, DBUS_SYSTEM_BUS_ADDRESS: NO_BUS },
    stdio: DESCRIPTORS,
  };
}

/**
 * @param {import("node:child_process").ChildProcess} browser started with browserSurroundings
 * @returns {import("./devtools.mjs").Pipe} the check's ends of the browser's descriptors 3 and 4
 */
export function debuggingPipeOf(browser) {
  return {
    toBrowser: /** @type {import("node:stream").Writable} */ (browser.stdio[COMMANDS_DESCRIPTOR]),
    fromBrowser: /** @type {import("node:stream").Readable} */ (browser.stdio[ANSWERS_DESCRIPTOR]),
  };
}
