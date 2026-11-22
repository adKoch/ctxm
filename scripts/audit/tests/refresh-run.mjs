// Runs scripts/update-advisories.sh in a scratch copy for its tests: the copy's scripts/, a flake.lock pinning the two
// advisory inputs, advisory data in the stand-ins' form, and the stand-ins of standins/ first on PATH, so no real
// nix, git, data or network is needed. The run gets only the variables a refresh needs, the test's own and the ones
// a case plants.
import { spawnSync } from "node:child_process";
import { chmodSync, cpSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { REPO_ROOT, makeScratchDir } from "./scratch.mjs";

const STANDINS = fileURLToPath(new URL("./standins/", import.meta.url));
const UPSTREAMS = { rustsec: "rustsec/advisory-db", github: "github/advisory-database" };

/** The commits flake.lock pins at the start of every run. */
export const PINNED = { rustsec: "a".repeat(40), github: "b".repeat(40) };

/**
 * @typedef {{ rustsec: string, github: string }} Commits the commit of each advisory input
 * @typedef {object} RefreshSetup
 * @property {Commits | "unreachable"} upstream what the upstreams answer for HEAD, or no answer (no network)
 * @property {Commits} [resolved] the commits of the lock nix writes, from the network or its cache; none: it writes
 *   nothing (already the newest)
 * @property {(places: { root: string, home: string }) => void} [plant] files planted before the run
 * @property {Record<string, string>} [callerEnvironment] more variables of the caller
 */

/**
 * Runs the scratch copy's update-advisories.sh from the copy's root and returns its status, its output, flake.lock
 * before and after, and the run folders left.
 * @param {RefreshSetup} setup
 */
export function runRefresh(setup) {
  const scratch = makeScratchDir("refresh");
  const root = join(scratch, "repo");
  const home = join(scratch, "home");
  cpSync(join(REPO_ROOT, "scripts"), join(root, "scripts"), { recursive: true });
  mkdirSync(home);
  const lockAtStart = lockPinning(PINNED);
  writeFileSync(join(root, "flake.lock"), lockAtStart);
  setup.plant?.({ root, home });
  const run = spawnSync("bash", [join(root, "scripts", "update-advisories.sh")], {
    cwd: root,
    encoding: "utf8",
    env: { ...prepareStandIns(scratch, setup), ...setup.callerEnvironment, HOME: home },
  });
  const lock = readFileSync(join(root, "flake.lock"), "utf8");
  const { status, stdout, stderr } = run;
  return { status, stdout, stderr, lockAtStart, lock, runFolders: listRunFolders(root) };
}

/**
 * Writes what the stand-ins answer from (the data, the upstreams' heads, the lock nix writes) and returns the
 * variables that lead them there.
 * @param {string} scratch @param {RefreshSetup} setup
 */
function prepareStandIns(scratch, setup) {
  const environment = {
    PATH: [writeGitStandIn(scratch, setup.upstream), STANDINS, dirname(process.execPath), process.env.PATH].join(":"),
    CTXM_DEVSHELL: "1",
    CTXM_WITHIN_BUDGET: "1",
    CTXM_TEST_FLAKE_VALUES: writeData(scratch),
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
 * @param {string} scratch @param {Commits | "unreachable"} upstream
 */
function writeGitStandIn(scratch, upstream) {
  const bin = join(scratch, "bin");
  const headsFile = join(scratch, "upstream-heads");
  mkdirSync(bin);
  if (upstream !== "unreachable") writeFileSync(headsFile, heads(upstream));
  const script = `#!/usr/bin/env bash\nexec ${JSON.stringify(join(STANDINS, "git"))} ${JSON.stringify(headsFile)} "$@"\n`;
  writeFileSync(join(bin, "git"), script);
  chmodSync(join(bin, "git"), 0o755);
  return bin;
}

/** @param {Commits} commits */
function heads(commits) {
  const url = (repository) => `https://github.com/${repository}`;
  return `${url(UPSTREAMS.rustsec)} ${commits.rustsec}\n${url(UPSTREAMS.github)} ${commits.github}\n`;
}

/**
 * Writes a RustSec tree of two advisories and an npm archive of three records, and the flake's values naming them.
 * @param {string} scratch
 */
function writeData(scratch) {
  const rustsec = join(scratch, "rustsec");
  const npm = join(scratch, "npm", "osv-scanner", "npm");
  for (const tree of ["crates", "rust"]) {
    mkdirSync(join(rustsec, tree), { recursive: true });
    writeFileSync(join(rustsec, tree, "RUSTSEC-2020-0071.md"), "advisory\n");
  }
  mkdirSync(npm, { recursive: true });
  writeFileSync(join(npm, "all.zip"), endRecord(3));
  const values = join(scratch, "flake-values");
  writeFileSync(values, `${rustsec}\n2026-11-21\n${join(scratch, "npm")}\n2026-11-22\n`);
  return values;
}

/** A zip archive's plain end record giving `files` (zip-count.mjs reads only it). @param {number} files */
function endRecord(files) {
  const record = Buffer.alloc(22);
  record.writeUInt32LE(0x06054b50, 0);
  record.writeUInt16LE(files, 8);
  record.writeUInt16LE(files, 10);
  return record;
}

/** A flake.lock of the two advisory inputs, in nix's form, pinning the commits. @param {Commits} commits */
function lockPinning(commits) {
  const node = (repository, rev) => {
    const [owner, repo] = repository.split("/");
    return { flake: false, locked: { owner, repo, rev, type: "github" }, original: { owner, repo, type: "github" } };
  };
  const nodes = {
    "advisories-github": node(UPSTREAMS.github, commits.github),
    "advisories-rustsec": node(UPSTREAMS.rustsec, commits.rustsec),
    root: { inputs: { "advisories-github": "advisories-github", "advisories-rustsec": "advisories-rustsec" } },
  };
  return `${JSON.stringify({ nodes, root: "root", version: 7 }, null, 2)}\n`;
}

/** @param {string} root */
function listRunFolders(root) {
  try {
    return readdirSync(join(root, ".cache", "update-advisories")).filter((name) => name.startsWith("run."));
  } catch {
    return [];
  }
}
