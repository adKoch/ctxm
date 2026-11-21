// The decisions that keep the browser check inside its boundary (the DevTools port is a listener). Each one takes
// what an adapter read and answers, or throws a Refusal; none reads a file, starts a process or looks at the clock,
// so scripts/browser/tests/guards.test.mjs sends each abuse case without a browser.

import { isAbsolute, relative, sep } from "node:path";

/** A check that said no. The caller starts nothing, or stops what it started, and reports the message. */
export class Refusal extends Error {}

// What the `browser` shell exports (flake.nix, `lib.getExe pkgs.chromium`): Chromium's own path in the store.
const FLAKE_CHROMIUM = /^\/nix\/store\/[0-9a-z]{32}-chromium-[0-9][^/]*\/bin\/chromium$/;
const DEVTOOLS_URL = /^ws:\/\/127\.0\.0\.1:([1-9][0-9]{0,4})\/devtools\/browser\/[0-9a-f-]+$/;
// The programs the browser runs as (`libexec/chromium/` of the store): a process of another program, say a shell whose
// command line only mentions this run's profile, is never a browser process.
const BROWSER_PROGRAMS = new Set(["chromium", "chrome_crashpad_handler"]);

/**
 * The browser is the flake's or none: a path of the form the `browser` shell exports, `/nix/store/<hash>-chromium-
 * <version>/bin/chromium`. Another program in the store, or a host browser that a store path names, is refused.
 * @param {string | undefined} path the value of CTXM_CHROMIUM
 */
export function refuseBrowserNotTheFlakes(path) {
  if (!FLAKE_CHROMIUM.test(path ?? "")) {
    throw new Refusal(
      "the browser is not the flake's Chromium (/nix/store/<hash>-chromium-<version>/bin/chromium); run scripts/browser-check.sh, which enters the flake's browser shell",
    );
  }
}

/**
 * The browser's profile is a throwaway inside the cache folder, never a folder of the host's.
 * @param {string} cacheFolder @param {string} profile both absolute, with links resolved by the caller
 */
export function refuseProfileOutsideCache(cacheFolder, profile) {
  const inside = relative(cacheFolder, profile);
  if (!isAbsolute(cacheFolder) || inside === "" || isAbsolute(inside) || inside.split(sep).includes("..")) {
    throw new Refusal("the browser's profile folder is not inside the cache folder; nothing was started");
  }
}

/**
 * The address the browser announced for DevTools is its own loopback one.
 * @param {string} url the `ws://…` address from the browser's stderr
 * @returns {number} the port it names
 */
export function loopbackDevToolsPort(url) {
  const port = Number(DEVTOOLS_URL.exec(url)?.[1]);
  if (!(port >= 1 && port <= 65535)) {
    throw new Refusal("the browser announced a DevTools address that is not ws://127.0.0.1:<port>; it was stopped");
  }
  return port;
}

/**
 * The DevTools port listens on loopback only: every listener on it is a loopback address, and there is one.
 * @param {string[]} addresses the local addresses listening on the port (listeners.mjs)
 */
export function refuseListenerBeyondLoopback(addresses) {
  if (addresses.length === 0 || !addresses.every(isLoopback)) {
    throw new Refusal(
      "a listener on the DevTools port's number is not on loopback (the browser's, or another process's on that number), or none is; the browser was stopped",
    );
  }
}

/** @param {string} address dotted IPv4, or IPv6 as eight groups of four hex digits */
export function isLoopback(address) {
  return /^127(\.\d{1,3}){3}$/.test(address) || address === "0000:0000:0000:0000:0000:0000:0000:0001";
}

/**
 * The processes a stop may signal: only those started for this run's browser. They run one of BROWSER_PROGRAMS (the
 * first word of their first argument). Its own processes carry its profile as a whole argument (the children show
 * their arguments as one text joined by spaces, so it is looked for between spaces); its crash handler carries a
 * database inside its home.
 * @param {{ pid: number, args: string[] }[]} processes
 * @param {{ profile: string, home: string }} folders the browser's throwaway folders
 * @returns {number[]} their PIDs
 */
export function processesOfBrowser(processes, { profile, home }) {
  const ownProfile = ` --user-data-dir=${profile} `;
  const ownDatabase = `--database=${home}/`;
  return processes
    .filter(({ args }) => BROWSER_PROGRAMS.has(programOf(args)))
    .filter(({ args }) => args.some((arg) => ` ${arg} `.includes(ownProfile) || arg.startsWith(ownDatabase)))
    .map(({ pid }) => pid);
}

/** @param {string[]} args @returns {string} the file name of the program, from the first word of the first argument */
function programOf(args) {
  return (args[0] ?? "").split(" ")[0].split("/").at(-1) ?? "";
}
