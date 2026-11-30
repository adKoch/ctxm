// The decisions that keep the browser check inside its boundary: which programs it starts, where the browser
// writes, that the browser listens nowhere, which processes a stop may signal, which folder a stop may remove, which
// file a fixture may delete. Each one takes what an adapter read and answers, or throws a Refusal; none reads a file,
// starts a process or looks at the clock. Where their abuse cases are sent, all in scripts/browser/tests/:
// guards.test.mjs to each guard itself but the fixture's deletion; fixtures.test.mjs to that one, itself and through
// fixtures/library-file.mjs; start.test.mjs through the browser's start and its second reading of the listeners, with
// doubles (chromium.mjs); children.test.mjs through the children's port and the server's start; call-sites.test.mjs
// through the callers of the second reading and of the holder's folder check; listeners.test.mjs to the kernel's
// tables. The kill check (kill-check.mjs) sends the KILL to the real browser in every run of scripts/browser-check.sh.

import { isAbsolute, relative, sep } from "node:path";

/** A check that said no. The caller starts nothing, or stops what it started, and reports the message. */
export class Refusal extends Error {}

// The browser's temporary folder (browser-surroundings.mjs makes it): in /tmp, because a socket's path holds 108
// bytes at most, then mkdtemp's six characters.
export const BROWSER_TEMPORARY_PREFIX = "/tmp/ctxm-browser-";
const BROWSER_TEMPORARY = new RegExp(`^${BROWSER_TEMPORARY_PREFIX}[0-9A-Za-z]{6}$`);

// What the `browser` shell exports (nix/named-shells.nix, `lib.getExe pkgs.chromium`): Chromium's own path in the
// store.
const FLAKE_CHROMIUM = /^\/nix\/store\/[0-9a-z]{32}-chromium-[0-9][^/]*\/bin\/chromium$/;
// What every shell exports as CTXM_SETPRIV (nix/default-shell.nix, `util-linuxMinimal`'s `bin` output).
const FLAKE_SETPRIV = /^\/nix\/store\/[0-9a-z]{32}-util-linux-minimal-[0-9][^/]*-bin\/bin\/setpriv$/;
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
 * The program that starts every child is the flake's setpriv or none: a path of the form the shells export,
 * `/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/setpriv`. A setpriv of the host's is refused.
 * @param {string | undefined} path the value of CTXM_SETPRIV
 */
export function refuseSetprivNotTheFlakes(path) {
  if (!FLAKE_SETPRIV.test(path ?? "")) {
    throw new Refusal(
      "setpriv is not the flake's (/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/setpriv); run scripts/browser-check.sh, which enters the flake's browser shell",
    );
  }
}

/**
 * A child's program is named by its whole path: setpriv looks a bare name up on PATH, where a host program may be.
 * @param {string | undefined} program the first word of a child's command
 */
export function refuseProgramByName(program) {
  if (!isAbsolute(program ?? "")) {
    throw new Refusal(
      "a child of the check is named without its whole path, so PATH would choose it; nothing was started",
    );
  }
}

/**
 * A child stays in the check's process group, so the budget's stop reaches it: a detached one is refused.
 * @param {{ detached?: boolean } | undefined} options the child's spawn options
 */
export function refuseDetachedChild(options) {
  if (options?.detached) {
    throw new Refusal("a child of the check would leave its process group (detached); nothing was started");
  }
}

/**
 * The browser's profile is a throwaway inside the cache folder, never a folder of the host's.
 * @param {string} cacheFolder @param {string} profile both absolute, with links resolved by the caller
 */
export function refuseProfileOutsideCache(cacheFolder, profile) {
  if (!isInside(cacheFolder, profile)) {
    throw new Refusal("the browser's profile folder is not inside the cache folder; nothing was started");
  }
}

/**
 * A fixture deletes only a file strictly under its root's library: not the library itself, not a folder inside or
 * outside it, not a path outside it.
 * @param {{ folder: string, file: string, isFile: boolean }} named the library folder and the path, both absolute with
 *   links resolved by the caller, and whether the path is a file
 */
export function refuseDeletionUnlessLibraryFile({ folder, file, isFile }) {
  if (!isInside(folder, file) || !isFile) {
    throw new Refusal("fixture: git named a path that is no file under the root's library; nothing was deleted");
  }
}

/**
 * A temporary folder the check removes on another process's word (the kill check's holder) has the form of the
 * browser's, `/tmp/ctxm-browser-` and six letters or digits, or is not removed.
 * @param {string | undefined} path
 */
export function refuseTemporaryNotTheBrowsers(path) {
  if (!BROWSER_TEMPORARY.test(path ?? "")) {
    throw new Refusal(
      `a temporary folder to remove is not of the browser's form (${BROWSER_TEMPORARY_PREFIX}XXXXXX); nothing was removed`,
    );
  }
}

/**
 * The browser listens nowhere another user or another host could reach: no TCP socket at all (the DevTools
 * connection is a pipe), and of sockets in the file system only those in its own temporary folder, which only this
 * user can enter (the browser's own "is one already running" socket). A socket with no path, or with a name
 * outside the file system (`@…`), is refused: any process of the host could connect to it. A reading without that
 * own socket did not see the browser (a process that ended, a table read wrong): it cannot vouch, so it is refused.
 * @param {{ kind: string, where: string }[]} listeners the listening sockets its processes hold (listeners.mjs)
 * @param {string} temporary the browser's throwaway temporary folder, absolute
 */
export function refuseListeningBrowser(listeners, temporary) {
  const own = listeners.filter(({ kind, where }) => kind === "unix" && isInside(temporary, where));
  if (own.length === 0) {
    throw new Refusal(
      "the browser's listening sockets could not be seen, not even its own socket in its temporary folder; it was stopped",
    );
  }
  const reachable = listeners.filter((listener) => !own.includes(listener));
  if (reachable.length > 0) {
    const shown = reachable.map(({ kind, where }) => `${kind} ${where}`).join(", ");
    throw new Refusal(`the browser holds a listening socket outside its temporary folder (${shown}); it was stopped`);
  }
}

/**
 * @param {string} folder @param {string} path
 * @returns {boolean} whether the path is below the absolute folder; relative() answers a path on another drive with
 *   an absolute path, which is not below it
 */
function isInside(folder, path) {
  const inside = relative(folder, path);
  const below = inside !== "" && !isAbsolute(inside) && !inside.split(sep).includes("..");
  return isAbsolute(folder) && isAbsolute(path) && below;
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
