// No configuration or variable of the repository, the home or the caller reaches the audit's tools (run_tool,
// scan_npm's --config, prepare_work_dir): each would hide a finding or fetch.
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runAudit } from "./audit-run.mjs";

const CRATE_FINDING = /^Cargo\.lock: vulnerable libz-sys 1\.1\.29 RUSTSEC-2026-0544 /m;
const NPM_FINDING = /^web\/package-lock\.json: vulnerable happy-dom 21\.0\.1 GHSA-834v-8h66-3h79 /m;
const CRATE_IGNORE = '[advisories]\nignore = ["RUSTSEC-2026-0544"]\n[yanked]\nenabled = false\n';
const NPM_IGNORE = '[[IgnoredVulns]]\nid = "GHSA-834v-8h66-3h79"\nreason = "planted"\n';

/** @param {string} folder @param {string} name @param {string} text */
function plantFile(folder, name, text) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, name), text);
}

test("an osv-scanner.toml beside the npm lock or at the root does not hide a finding", () => {
  const run = runAudit({
    plant: ({ root }) => {
      plantFile(join(root, "web"), "osv-scanner.toml", NPM_IGNORE);
      plantFile(root, "osv-scanner.toml", NPM_IGNORE);
    },
  });
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, NPM_FINDING);
});

test("a .cargo/audit.toml where the audit is started does not hide a finding", () => {
  const run = runAudit({ plant: ({ root }) => plantFile(join(root, ".cargo"), "audit.toml", CRATE_IGNORE) });
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, CRATE_FINDING);
});

test("an audit.toml in the caller's home or CARGO_HOME does not hide a finding", () => {
  const run = runAudit({
    plant: ({ home, cargoHome }) => {
      plantFile(join(home, ".cargo"), "audit.toml", CRATE_IGNORE);
      plantFile(cargoHome, "audit.toml", CRATE_IGNORE);
    },
  });
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, CRATE_FINDING);
});

test("an audit.toml above the run's folder in .cache/ does not hide a finding", () => {
  const run = runAudit({
    plant: ({ root }) => {
      plantFile(join(root, ".cache", ".cargo"), "audit.toml", CRATE_IGNORE);
      plantFile(join(root, ".cache", "audit", ".cargo"), "audit.toml", CRATE_IGNORE);
    },
  });
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, CRATE_FINDING);
});

test("the caller's proxy and token variables do not reach the tools", () => {
  const callerEnvironment = { HTTPS_PROXY: "http://127.0.0.1:9", GITHUB_TOKEN: "planted", OSV_SCANNER_CONFIG: "x" };
  const run = runAudit({ callerEnvironment });
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, CRATE_FINDING);
  assert.match(run.stdout, NPM_FINDING);
});

// catches: the audit starts its tools by name, so whatever is first on PATH scans the locks and answers "nothing
// known".
test("a cargo-audit or osv-scanner earlier on PATH than the shell's is never run", () => {
  /** @param {import("./audit-run.mjs").Places} places */
  const plantTools = ({ firstOnPath }) => {
    for (const tool of ["cargo-audit", "osv-scanner"]) {
      const marking = `#!/usr/bin/env bash\n: >"$(dirname "$0")/../ran-${tool}"\nprintf '{}'\n`;
      writeFileSync(join(firstOnPath, tool), marking, { mode: 0o755 });
    }
  };
  const run = runAudit({ plant: plantTools });
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, CRATE_FINDING);
  assert.match(run.stdout, NPM_FINDING);
  assert.deepEqual(run.writtenOutsideCache, []);
});

// catches: the caller's PATH reaches the audit's run, so a host tool found by name there stands in for the shell's.
test("a tool of the caller's PATH that the audit shell lacks is not found by the run", () => {
  const run = runAudit({ withoutTools: ["sed"] });
  assert.notEqual(run.status, 0);
  assert.match(run.stderr, /sed: command not found/);
  assert.deepEqual(run.writtenOutsideCache, []);
});
