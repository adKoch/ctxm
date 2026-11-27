// Runs scripts/update-advisories.sh in a scratch copy for its tests: the copy's scripts/, a flake.lock pinning the two
// advisory inputs, advisory data (advisory-data.mjs) and the stand-ins of standins/, so no real nix, git, tool, data
// or network is needed. The run gets only the variables a refresh needs, the test's own and the ones a case plants.
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readFileSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { copyScripts } from "../../lib/tests/scratch.mjs";
import { CRATES_CONTROL, NPM_CONTROL, writeAdvisoryData } from "./advisory-data.mjs";
import { MARKS, listChanged, snapshotOutsideCache } from "./written-files.mjs";

const STANDINS = fileURLToPath(new URL("./standins/", import.meta.url));
const UPSTREAMS = { rustsec: "rustsec/advisory-db", github: "github/advisory-database" };
/** @type {import("./advisory-data.mjs").CrateAdvisory} */
const NEWEST_CRATE_ADVISORY = { ...CRATES_CONTROL, crate: "libz-sys", id: "RUSTSEC-2026-0544", date: "2026-11-21" };
/** @type {import("./advisory-data.mjs").NpmAdvisory[]} */
const LATER_NPM_ADVISORIES = [
  { ...NPM_CONTROL, name: "happy-dom", id: "GHSA-834v-8h66-3h79", modified: "2026-11-22T09:30:00Z" },
  { ...NPM_CONTROL, name: "svelte", id: "GHSA-crpf-4hrx-3jrp", modified: "2026-10-01T00:00:00Z" },
];

/** The commits flake.lock pins at the start of every run. */
export const PINNED = { rustsec: "a".repeat(40), github: "b".repeat(40) };

/**
 * @typedef {{ rustsec: string, github: string }} Commits the commit of each advisory input
 * @typedef {object} RefreshSetup
 * @property {Commits | "unreachable" | "uncertified"} upstream what the upstreams answer for HEAD; no answer (no
 *   network); or a certificate git's own store does not vouch for
 * @property {"redirect" | "credentials"} [upstreamAsks] the upstreams answer only after a redirect is followed, or
 *   after credentials are given
 * @property {Commits} [resolved] the commits of the lock nix writes, from the network or its cache; none: it writes
 *   nothing (already the newest)
 * @property {"crates" | "npm"} [dataWithoutControl] that data lacks its control's advisory
 * @property {(lock: any) => void} [changeLock] changes the flake.lock of the start, read as JSON
 * @property {string} [checkoutName] the name of the copy's root folder; otherwise `repo`
 * @property {string} [wrapper] bash lines that start the refresh, which they get as `$1`; otherwise the script is
 *   started itself
 * @property {(places: { root: string, home: string, scratch: string }) => void} [plant] files planted, or changed,
 *   before the run and after the stand-ins got what they answer from
 * @property {Record<string, string>} [callerEnvironment] more variables of the caller
 */

/**
 * Runs the scratch copy's update-advisories.sh from the copy's root and returns its status, its output, flake.lock
 * before and after, the run folders left and the paths outside the copy's .cache/ that the run changed.
 * @param {RefreshSetup} setup
 */
export function runRefresh(setup) {
  const { root, scratch } = makeScratchCopy(setup.checkoutName);
  const home = join(scratch, "home");
  mkdirSync(home);
  const lockAtStart = lockPinning(PINNED, setup.changeLock);
  writeFileSync(join(root, "flake.lock"), lockAtStart);
  const env = { ...prepareStandIns(scratch, setup), ...setup.callerEnvironment, HOME: home };
  setup.plant?.({ root, home, scratch });
  const script = join(root, "scripts", "update-advisories.sh");
  const before = snapshotOutsideCache(root);
  const started = setup.wrapper ? [writeWrapper(scratch, setup.wrapper), script] : [script];
  const { status, signal, stdout, stderr } = spawnSync("bash", started, { cwd: root, encoding: "utf8", env });
  const writtenOutsideCache = listChanged(before, snapshotOutsideCache(root));
  const lock = readFileSync(join(root, "flake.lock"), "utf8");
  return { status, signal, stdout, stderr, lockAtStart, lock, runFolders: listRunFolders(root), writtenOutsideCache };
}

/**
 * Writes the wrapper to a file of the stand-ins and returns it. It is started as a file, never with `bash -c`: bash
 * started with a command and a socket as its input, as Node gives it, reads the host's bashrc first, which resets
 * PATH and puts the host's nix and git before the stand-ins.
 * @param {string} scratch @param {string} wrapper
 */
function writeWrapper(scratch, wrapper) {
  const file = join(scratch, MARKS, "start-refresh");
  writeFileSync(file, `#!/usr/bin/env bash\n${wrapper}\n`);
  return file;
}

/** A copy whose root is `repo`, unless the case names it. @param {string} [name] */
function makeScratchCopy(name) {
  const copied = copyScripts("refresh");
  const scratch = join(copied, "..");
  const root = name === undefined ? copied : join(scratch, name);
  if (root !== copied) renameSync(copied, root);
  return { root, scratch };
}

/**
 * Writes what the stand-ins answer from (the data, the upstreams' heads, the lock nix writes) and returns the
 * variables that lead them there.
 * @param {string} scratch @param {RefreshSetup} setup
 */
function prepareStandIns(scratch, setup) {
  const environment = {
    PATH: [writeGitStandIn(scratch, setup), STANDINS, dirname(process.execPath), process.env.PATH].join(":"),
    CTXM_DEVSHELL: "1",
    CTXM_WITHIN_BUDGET: "1",
    CTXM_TEST_FLAKE_VALUES: writeFlakeValues(scratch, setup.dataWithoutControl),
  };
  if (setup.resolved) {
    environment.CTXM_TEST_NEW_LOCK = join(scratch, "resolved.lock");
    writeFileSync(environment.CTXM_TEST_NEW_LOCK, lockPinning(setup.resolved));
  }
  return environment;
}

/**
 * A folder holding the run's `git`, which starts standins/git with the upstreams' heads: the refresh gives git no
 * variable, so the answers cannot come through one.
 * @param {string} scratch @param {RefreshSetup} setup
 */
function writeGitStandIn(scratch, { upstream, upstreamAsks = "" }) {
  const bin = join(scratch, "bin");
  const headsFile = join(scratch, MARKS, "upstream-heads");
  mkdirSync(bin);
  mkdirSync(join(scratch, MARKS));
  if (upstream === "uncertified") writeFileSync(headsFile, "certificate unknown\n");
  else if (upstream !== "unreachable") writeFileSync(headsFile, heads(upstream, upstreamAsks));
  const script = `#!/usr/bin/env bash\nexec ${JSON.stringify(join(STANDINS, "git"))} ${JSON.stringify(headsFile)} "$@"\n`;
  writeFileSync(join(bin, "git"), script);
  chmodSync(join(bin, "git"), 0o755);
  return bin;
}

/** One `<url> <commit> [<what the upstream asks first>]` a line. @param {Commits} commits @param {string} asks */
function heads(commits, asks) {
  const line = (repository, commit) => `https://github.com/${repository} ${commit} ${asks}`.trimEnd();
  return `${line(UPSTREAMS.rustsec, commits.rustsec)}\n${line(UPSTREAMS.github, commits.github)}\n`;
}

/**
 * Writes the data the flake gives the audit shell (a RustSec tree of two advisories, the newest of 2026-11-21, and
 * an npm database of three records, the newest of 2026-11-22) and the file of the flake's values: the data, then
 * the stand-in tools.
 * @param {string} scratch @param {"crates" | "npm" | undefined} withoutControl
 */
function writeFlakeValues(scratch, withoutControl) {
  const data = writeAdvisoryData(scratch, {
    crates: [
      withoutControl === "crates" ? { ...NEWEST_CRATE_ADVISORY, crate: "tokio" } : CRATES_CONTROL,
      NEWEST_CRATE_ADVISORY,
    ],
    npm: [withoutControl === "npm" ? { ...NPM_CONTROL, name: "esbuild" } : NPM_CONTROL, ...LATER_NPM_ADVISORIES],
  });
  const values = [data.rustsec, data.npm, join(STANDINS, "cargo-audit"), join(STANDINS, "osv-scanner")];
  writeFileSync(join(scratch, "flake-values"), `${values.join("\n")}\n`);
  return join(scratch, "flake-values");
}

/**
 * A flake.lock of the two advisory inputs, in nix's form, pinning the commits.
 * @param {Commits} commits @param {(lock: any) => void} [change]
 */
function lockPinning(commits, change) {
  const node = (repository, rev) => {
    const [owner, repo] = repository.split("/");
    return { flake: false, locked: { owner, repo, rev, type: "github" }, original: { owner, repo, type: "github" } };
  };
  const nodes = {
    "advisories-github": node(UPSTREAMS.github, commits.github),
    "advisories-rustsec": node(UPSTREAMS.rustsec, commits.rustsec),
    root: { inputs: { "advisories-github": "advisories-github", "advisories-rustsec": "advisories-rustsec" } },
  };
  const lock = { nodes, root: "root", version: 7 };
  change?.(lock);
  return `${JSON.stringify(lock, null, 2)}\n`;
}

/** @param {string} root */
function listRunFolders(root) {
  try {
    return readdirSync(join(root, ".cache", "update-advisories")).filter((name) => name.startsWith("run."));
  } catch {
    return [];
  }
}
