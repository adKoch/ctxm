// Runs scripts/update-advisories.sh in a scratch copy for its tests: the copy's scripts/, a flake.lock pinning the two
// advisory inputs, advisory data in the stand-ins' form, and the stand-ins of standins/ first on PATH, so no real
// nix, git, data or network is needed.
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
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
 */

/**
 * Runs the scratch copy's update-advisories.sh from the copy's root and returns its status, output and flake.lock.
 * @param {RefreshSetup} setup
 */
export function runRefresh(setup) {
  const scratch = makeScratchDir("refresh");
  const root = join(scratch, "repo");
  cpSync(join(REPO_ROOT, "scripts"), join(root, "scripts"), { recursive: true });
  writeFileSync(join(root, "flake.lock"), lockPinning(PINNED));
  const run = spawnSync("bash", [join(root, "scripts", "update-advisories.sh")], {
    cwd: root,
    encoding: "utf8",
    env: refreshEnvironment(scratch, setup),
  });
  const lock = readFileSync(join(root, "flake.lock"), "utf8");
  return { status: run.status, stdout: run.stdout, stderr: run.stderr, lock, runFolders: listRunFolders(root) };
}

/** @param {string} scratch @param {RefreshSetup} setup */
function refreshEnvironment(scratch, setup) {
  const { CTXM_ENTERED_SHELL, ...caller } = process.env;
  const environment = {
    ...caller,
    PATH: [STANDINS, dirname(process.execPath), caller.PATH].join(":"),
    CTXM_DEVSHELL: "1",
    CTXM_WITHIN_BUDGET: "1",
    CTXM_TEST_FLAKE_VALUES: writeData(scratch),
    CTXM_TEST_UPSTREAM_HEADS: join(scratch, "upstream-heads"),
  };
  if (setup.upstream !== "unreachable") writeFileSync(environment.CTXM_TEST_UPSTREAM_HEADS, heads(setup.upstream));
  if (setup.resolved) {
    environment.CTXM_TEST_NEW_LOCK = join(scratch, "resolved.lock");
    writeFileSync(environment.CTXM_TEST_NEW_LOCK, lockPinning(setup.resolved));
  }
  return environment;
}

/** @param {Commits} commits */
function heads(commits) {
  return `${UPSTREAMS.rustsec} ${commits.rustsec}\n${UPSTREAMS.github} ${commits.github}\n`;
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
