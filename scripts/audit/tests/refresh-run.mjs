// Runs scripts/update-advisories.sh in a scratch copy for its tests: the copy's scripts/, a flake.lock pinning the two
// advisory inputs, advisory data (advisory-data.mjs) and the stand-ins of standins/, so no real nix, git, tool, data
// or network is needed. The run gets only the variables a refresh needs, the test's own and the ones a case plants,
// and a PATH of the stand-ins, the host tools the refresh starts (refresh-tools.mjs) and node.
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { copyScripts } from "../../lib/tests/scratch.mjs";
import { CRATES_CONTROL, NPM_CONTROL, writeAdvisoryData } from "./advisory-data.mjs";
import { listToolsRun, writeShellTools, writeToolFolder } from "./refresh-tools.mjs";
import { listChanged, MARKS, snapshotOutsideCache } from "./written-files.mjs";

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
 * @typedef {"pinned" | "new"} Shell the audit shell of flake.lock's data, or the one built from the new lock
 * @typedef {object} RefreshSetup
 * @property {Commits | "unreachable" | "uncertified"} upstream what the upstreams answer for HEAD; no answer (no
 *   network); or a certificate git's own store does not vouch for
 * @property {"redirect" | "credentials" | ""} [upstreamAsks] the upstreams answer only after a redirect is followed, or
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
 * before and after, the run folders left, the paths outside the copy's .cache/ that the run changed and the audit
 * tools it started (`new cargo-audit`: the shell built from the new lock's; `pinned …`: the one of flake.lock's).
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
  const ended = { status, signal, stdout, stderr, lockAtStart, lock, writtenOutsideCache };
  return { ...ended, runFolders: listRunFolders(root), toolsRun: listToolsRun(join(scratch, MARKS)) };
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
 * variables that lead them there. The data pinned now is whole; the case's setup changes only the new data.
 * @param {string} scratch @param {RefreshSetup} setup
 */
function prepareStandIns(scratch, setup) {
  /** @type {Record<string, string>} */
  const environment = {
    PATH: [writeStandInFolder(scratch, setup), writeToolFolder(scratch), dirname(process.execPath)].join(":"),
    CTXM_DEVSHELL: "1",
    CTXM_WITHIN_BUDGET: "1",
    CTXM_TEST_FLAKE_VALUES: writeFlakeValues(scratch, "pinned", undefined),
    CTXM_TEST_NEW_FLAKE_VALUES: writeFlakeValues(scratch, "new", setup.dataWithoutControl),
  };
  if (setup.resolved) {
    environment.CTXM_TEST_NEW_LOCK = join(scratch, "resolved.lock");
    writeFileSync(environment.CTXM_TEST_NEW_LOCK, lockPinning(setup.resolved));
  }
  return environment;
}

/**
 * A folder holding the run's `git`, which starts standins/git with the upstreams' heads (the refresh gives git no
 * variable, so the answers cannot come through one), and its `nix`. The refresh runs in the default shell, where
 * neither audit tool is on PATH, so neither this folder nor the rest of the run's PATH (writeToolFolder, node's
 * folder) holds one: a tool started by name is not found.
 * @param {string} scratch @param {RefreshSetup} setup
 */
function writeStandInFolder(scratch, { upstream, upstreamAsks = "" }) {
  const bin = join(scratch, "bin");
  const headsFile = join(scratch, MARKS, "upstream-heads");
  mkdirSync(bin);
  mkdirSync(join(scratch, MARKS));
  if (upstream === "uncertified") writeFileSync(headsFile, "certificate unknown\n");
  else if (upstream !== "unreachable") writeFileSync(headsFile, heads(upstream, upstreamAsks));
  writeStarter(join(bin, "git"), [join(STANDINS, "git"), headsFile]);
  writeStarter(join(bin, "nix"), [join(STANDINS, "nix")]);
  return bin;
}

/**
 * Writes an executable that starts the command with its own arguments after it.
 * @param {string[]} command
 * @param {string} file
 */
function writeStarter(file, command) {
  const words = command.map((word) => JSON.stringify(word)).join(" ");
  writeFileSync(file, `#!/usr/bin/env bash\nexec ${words} "$@"\n`);
  chmodSync(file, 0o755);
}

/** One `<url> <commit> [<what the upstream asks first>]` a line. @param {Commits} commits @param {string} asks */
function heads(commits, asks) {
  /** @param {string} repository @param {string} commit */
  const line = (repository, commit) => `https://github.com/${repository} ${commit} ${asks}`.trimEnd();
  return `${line(UPSTREAMS.rustsec, commits.rustsec)}\n${line(UPSTREAMS.github, commits.github)}\n`;
}

/**
 * Writes the shell's advisory data into its folder (a RustSec tree of two advisories, the newest of 2026-11-21, and
 * an npm database of three records, the newest of 2026-11-22) and the file of the flake's values for it: the data,
 * then the shell's own tools. Returns that file.
 * @param {string} scratch @param {Shell} shell @param {"crates" | "npm" | undefined} withoutControl
 */
function writeFlakeValues(scratch, shell, withoutControl) {
  const folder = join(scratch, shell);
  const data = writeAdvisoryData(folder, {
    crates: [
      withoutControl === "crates" ? { ...NEWEST_CRATE_ADVISORY, crate: "tokio" } : CRATES_CONTROL,
      NEWEST_CRATE_ADVISORY,
    ],
    npm: [withoutControl === "npm" ? { ...NPM_CONTROL, name: "esbuild" } : NPM_CONTROL, ...LATER_NPM_ADVISORIES],
  });
  const tools = writeShellTools(folder, { shell, marks: join(scratch, MARKS) });
  writeFileSync(join(folder, "flake-values"), `${[data.rustsec, data.npm, ...tools].join("\n")}\n`);
  return join(folder, "flake-values");
}

/**
 * A flake.lock of the two advisory inputs, in nix's form, pinning the commits.
 * @param {Commits} commits @param {(lock: any) => void} [change]
 */
function lockPinning(commits, change) {
  /** @param {string} repository @param {string} rev */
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
