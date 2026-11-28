// Runs scripts/audit.sh in a scratch copy for its tests: the copy's scripts/, two small locks, advisory data
// (advisory-data.mjs), an accepted-advisory list and the stand-ins of standins/, so no real tool, data or network is
// needed. The audit starts its tools by the paths the shell's variables give: here the stand-ins' paths.
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { copyScripts, flakeHashOf } from "../../lib/tests/scratch.mjs";
import { CRATES_CONTROL, NPM_CONTROL, writeAdvisoryData } from "./advisory-data.mjs";
import { cargoLock, npmLock } from "./locks.mjs";
import { AUDIT_RUN_TOOLS, writeToolFolder } from "./refresh-tools.mjs";
import { listChanged, snapshotOutsideCache } from "./written-files.mjs";

const STANDINS = fileURLToPath(new URL("./standins/", import.meta.url));
/** @type {import("./advisory-data.mjs").CrateAdvisory[]} */
const CRATE_ADVISORIES = [
  CRATES_CONTROL,
  {
    crate: "libz-sys",
    version: "1.1.29",
    id: "RUSTSEC-2026-0544",
    kind: "vulnerable",
    title: "heap buffer overflow",
    date: "2026-11-02",
  },
  {
    crate: "tokio",
    version: "1.53.2",
    id: "RUSTSEC-2026-0386",
    kind: "unsound",
    title: "AsyncFd::new violates I/O safety",
    date: "2026-11-19",
  },
];
/** @type {import("./advisory-data.mjs").NpmAdvisory[]} */
const NPM_ADVISORIES = [
  NPM_CONTROL,
  {
    name: "happy-dom",
    version: "21.0.1",
    id: "GHSA-834v-8h66-3h79",
    summary: "host code execution",
    modified: "2026-11-20T08:15:00Z",
  },
];

/**
 * @typedef {object} AuditSetup
 * @property {boolean} [vulnerableCrates] Cargo.lock pins libz-sys 1.1.29 (RUSTSEC-2026-0544); otherwise 1.1.30
 * @property {boolean} [vulnerableNpm] web/package-lock.json pins happy-dom 21.0.1 (GHSA-834v-8h66-3h79)
 * @property {"crates" | "npm"} [dataWithoutControl] that data lacks its control's advisory
 * @property {import("./advisory-data.mjs").CrateAdvisory[]} [moreCrateAdvisories] more advisories of the RustSec data
 * @property {import("./advisory-data.mjs").NpmAdvisory[]} [moreNpmAdvisories] more records of the npm data
 * @property {string} [accepted] the text of the accepted-advisory list; otherwise a list without entries
 * @property {"same" | "other" | "other tools" | "unreadable"} [flake] what nix says the flake gives the audit
 *   shell, against the shell's values
 * @property {string} [reading] a bash `case` body run on report.mjs's output for a project lock (the stand-in node)
 * @property {(places: Places) => void} [plant] files planted, or changed, before the run and after the data is
 *   written (`rustsec` and `npm` beside the copy's root)
 * @property {Record<string, string>} [callerEnvironment] more variables of the caller
 * @property {string[]} [withoutTools] tools of AUDIT_RUN_TOOLS left out of the run's PATH, though the caller's PATH
 *   has them
 * @typedef {object} Places
 * @property {string} root the copy's root
 * @property {string} home the caller's home
 * @property {string} cargoHome the caller's CARGO_HOME
 * @property {string} firstOnPath the first folder of the caller's PATH
 */

/**
 * Runs the scratch copy's audit.sh from the copy's root and returns its status and output, the run folders left
 * and the paths outside the copy's .cache/ that the run changed.
 * @param {AuditSetup} setup
 */
export function runAudit(setup = {}) {
  const root = makeScratchCopy(setup);
  const scratch = join(root, "..");
  const places = {
    root,
    home: join(scratch, "home"),
    cargoHome: join(scratch, "cargo-home"),
    firstOnPath: join(scratch, "bin"),
  };
  for (const folder of [places.home, places.cargoHome, places.firstOnPath]) mkdirSync(folder);
  if (setup.reading) writeReadingStandIn(places.firstOnPath, setup.reading);
  const environment = auditEnvironment(places, setup);
  setup.plant?.(places);
  const before = snapshotOutsideCache(root);
  const run = spawnSync("bash", [join(root, "scripts", "audit.sh")], { cwd: root, encoding: "utf8", env: environment });
  const writtenOutsideCache = listChanged(before, snapshotOutsideCache(root));
  return {
    status: run.status,
    stdout: run.stdout,
    stderr: run.stderr,
    runFolders: listRunFolders(root),
    writtenOutsideCache,
  };
}

/** @param {AuditSetup} setup */
function makeScratchCopy(setup) {
  const root = copyScripts("audit");
  writeFileSync(join(root, "Cargo.lock"), cargoLock(setup.vulnerableCrates ?? true));
  mkdirSync(join(root, "web"));
  writeFileSync(join(root, "web", "package-lock.json"), npmLock(setup.vulnerableNpm ?? true));
  writeFileSync(join(root, "scripts", "audit", "accepted-advisories.jsonl"), setup.accepted ?? "");
  return root;
}

/**
 * The caller's variables: the audit shell's four, naming the stand-in tools and the data written here, and where
 * the stand-in nix finds what the flake gives them.
 * @param {Places} places @param {AuditSetup} setup
 */
function auditEnvironment({ root, home, cargoHome, firstOnPath }, setup) {
  const scratch = join(root, "..");
  const data = writeAdvisoryData(scratch, {
    crates: [
      ...(setup.dataWithoutControl === "crates" ? CRATE_ADVISORIES.slice(1) : CRATE_ADVISORIES),
      ...(setup.moreCrateAdvisories ?? []),
    ],
    npm: [
      ...(setup.dataWithoutControl === "npm" ? NPM_ADVISORIES.slice(1) : NPM_ADVISORIES),
      ...(setup.moreNpmAdvisories ?? []),
    ],
  });
  const held = {
    CTXM_RUSTSEC_ADVISORIES: data.rustsec,
    CTXM_NPM_ADVISORIES: data.npm,
    CTXM_CARGO_AUDIT: join(STANDINS, "cargo-audit"),
    CTXM_OSV_SCANNER: join(STANDINS, "osv-scanner"),
  };
  const { CTXM_ENTERED_SHELL, ...caller } = process.env;
  return {
    ...caller,
    ...held,
    ...setup.callerEnvironment,
    PATH: [firstOnPath, STANDINS, dirname(process.execPath), writeToolFolder(scratch, toolsOf(setup))].join(":"),
    HOME: home,
    CARGO_HOME: cargoHome,
    CTXM_SHELL: "audit",
    CTXM_FLAKE_HASH: flakeHashOf(root),
    CTXM_WITHIN_BUDGET: "1",
    CTXM_TEST_FLAKE_VALUES: writeFlakeValues(scratch, held, setup.flake ?? "same"),
  };
}

/** @param {AuditSetup} setup */
function toolsOf(setup) {
  return AUDIT_RUN_TOOLS.filter((tool) => !setup.withoutTools?.includes(tool));
}

/**
 * Writes what the stand-in nix prints as the flake's values, and returns the file; none is written for a flake that
 * cannot be read.
 * @param {string} scratch @param {Record<string, string>} held the shell's values
 * @param {NonNullable<AuditSetup["flake"]>} flake
 */
function writeFlakeValues(scratch, held, flake) {
  const pinned = { ...held };
  if (flake === "other") pinned.CTXM_NPM_ADVISORIES = join(scratch, "npm-after-a-refresh");
  if (flake === "other tools") pinned.CTXM_OSV_SCANNER = join(scratch, "osv-scanner-of-another-nixpkgs");
  const flakeValues = join(scratch, "flake-values");
  if (flake !== "unreadable") writeFileSync(flakeValues, `${Object.values(pinned).join("\n")}\n`);
  return flakeValues;
}

/**
 * Writes a stand-in `node` that changes what report.mjs gives for the project's locks.
 * @param {string} bin @param {string} reading
 */
function writeReadingStandIn(bin, reading) {
  const script = [
    "#!/usr/bin/env bash",
    `real=${JSON.stringify(process.execPath)}`,
    'if [[ "$1" == */report.mjs && "$3" != */control-* ]]; then',
    '  output="$("$real" "$@")"; status=$?',
    reading,
    "fi",
    'exec "$real" "$@"',
    "",
  ].join("\n");
  writeFileSync(join(bin, "node"), script);
  chmodSync(join(bin, "node"), 0o755);
}

/** @param {string} root */
function listRunFolders(root) {
  const audits = join(root, ".cache", "audit");
  try {
    return readdirSync(audits).filter((name) => name.startsWith("run."));
  } catch {
    return [];
  }
}
