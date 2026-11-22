// Runs scripts/audit.sh in a scratch copy for its tests: the copy's scripts/, two small locks, advisory data in the
// stand-ins' form, and the stand-ins of standins/ first on PATH, so no real tool, data or network is needed.
import { spawnSync } from "node:child_process";
import { chmodSync, cpSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { REPO_ROOT, makeScratchDir } from "./scratch.mjs";

const STANDINS = fileURLToPath(new URL("./standins/", import.meta.url));
const CRATE_ADVISORIES = [
  "time 0.1.43 RUSTSEC-2020-0071 vulnerable Potential segfault in the time crate",
  "libz-sys 1.1.29 RUSTSEC-2026-0544 vulnerable heap buffer overflow",
  "tokio 1.53.2 RUSTSEC-2026-0386 unsound AsyncFd::new violates I/O safety",
];
const NPM_ADVISORIES = [
  "lodash 4.17.20 GHSA-35jh-r3h4-6jhm Command Injection in lodash",
  "happy-dom 21.0.1 GHSA-834v-8h66-3h79 host code execution",
];

/**
 * @typedef {object} AuditSetup
 * @property {boolean} [vulnerableCrates] Cargo.lock pins libz-sys 1.1.29 (RUSTSEC-2026-0544); otherwise 1.1.30
 * @property {boolean} [vulnerableNpm] web/package-lock.json pins happy-dom 21.0.1 (GHSA-834v-8h66-3h79)
 * @property {"crates" | "npm"} [dataWithoutControl] that data lacks its control's advisory
 * @property {"same" | "other" | "unreadable"} [flake] what nix says the flake pins, against the shell's values
 * @property {string} [reading] a bash `case` body run on report.mjs's output for a project lock (the stand-in node)
 * @property {(places: { root: string, home: string, cargoHome: string }) => void} [plant] files planted before the run
 * @property {Record<string, string>} [callerEnvironment] more variables of the caller
 */

/**
 * Runs the scratch copy's audit.sh from the copy's root and returns its status and output.
 * @param {AuditSetup} setup
 */
export function runAudit(setup = {}) {
  const root = makeScratchCopy(setup);
  const home = join(root, "..", "home");
  const cargoHome = join(root, "..", "cargo-home");
  mkdirSync(home, { recursive: true });
  mkdirSync(cargoHome, { recursive: true });
  setup.plant?.({ root, home, cargoHome });
  const run = spawnSync("bash", [join(root, "scripts", "audit.sh")], {
    cwd: root,
    encoding: "utf8",
    env: auditEnvironment(root, { home, cargoHome }, setup),
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr, runFolders: listRunFolders(root) };
}

/** @param {AuditSetup} setup */
function makeScratchCopy(setup) {
  const root = join(makeScratchDir("audit"), "repo");
  cpSync(join(REPO_ROOT, "scripts"), join(root, "scripts"), { recursive: true });
  writeFileSync(join(root, "Cargo.lock"), cargoLock(setup.vulnerableCrates ?? true));
  mkdirSync(join(root, "web"));
  writeFileSync(join(root, "web", "package-lock.json"), npmLock(setup.vulnerableNpm ?? true));
  writeData(root, setup.dataWithoutControl);
  return root;
}

/** @param {string} root @param {"crates" | "npm" | undefined} withoutControl */
function writeData(root, withoutControl) {
  mkdirSync(join(root, "..", "rustsec"));
  mkdirSync(join(root, "..", "npm"));
  const crates = withoutControl === "crates" ? CRATE_ADVISORIES.slice(1) : CRATE_ADVISORIES;
  const npm = withoutControl === "npm" ? NPM_ADVISORIES.slice(1) : NPM_ADVISORIES;
  writeFileSync(join(root, "..", "rustsec", "advisories.txt"), `${crates.join("\n")}\n`);
  writeFileSync(join(root, "..", "npm", "npm.txt"), `${npm.join("\n")}\n`);
}

/** @param {string} root @param {{ home: string, cargoHome: string }} homes @param {AuditSetup} setup */
function auditEnvironment(root, { home, cargoHome }, setup) {
  const data = {
    CTXM_RUSTSEC_ADVISORIES: join(root, "..", "rustsec"),
    CTXM_RUSTSEC_ADVISORIES_DAY: "2026-11-19",
    CTXM_NPM_ADVISORIES: join(root, "..", "npm"),
    CTXM_NPM_ADVISORIES_DAY: "2026-11-20",
  };
  const flakeValues = join(root, "..", "flake-values");
  const pinned = setup.flake === "other" ? { ...data, CTXM_NPM_ADVISORIES_DAY: "2026-11-21" } : data;
  if (setup.flake !== "unreadable") writeFileSync(flakeValues, `${Object.values(pinned).join("\n")}\n`);
  const { CTXM_ENTERED_SHELL, ...caller } = process.env;
  return {
    ...caller,
    ...data,
    ...setup.callerEnvironment,
    PATH: [readingStandIn(root, setup.reading), STANDINS, dirname(process.execPath), caller.PATH].join(":"),
    HOME: home,
    CARGO_HOME: cargoHome,
    CTXM_SHELL: "audit",
    CTXM_WITHIN_BUDGET: "1",
    CTXM_TEST_FLAKE_VALUES: flakeValues,
  };
}

/**
 * A folder holding a stand-in `node` that changes what report.mjs gives for the project's locks, or none.
 * @param {string} root @param {string | undefined} reading
 */
function readingStandIn(root, reading) {
  const bin = join(root, "..", "reading");
  mkdirSync(bin);
  if (reading) {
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
  return bin;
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

/** @param {boolean} vulnerable */
function cargoLock(vulnerable) {
  const packages = [
    ["ctxm", "0.8.0"],
    ["libz-sys", vulnerable ? "1.1.29" : "1.1.30"],
    ["tokio", "1.53.2"],
  ];
  const blocks = packages.map(([name, version]) => `\n[[package]]\nname = "${name}"\nversion = "${version}"\n`);
  return `version = 4\n${blocks.join("")}`;
}

/** @param {boolean} vulnerable */
function npmLock(vulnerable) {
  const packages = {
    "": { name: "web", version: "0.8.0" },
    "node_modules/happy-dom": { version: vulnerable ? "21.0.1" : "21.0.2", dev: true },
    "node_modules/svelte": { version: "5.0.0" },
  };
  return JSON.stringify({ name: "web", version: "0.8.0", lockfileVersion: 3, packages }, null, 2);
}
