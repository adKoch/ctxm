// scripts/audit.sh's refusals: no answer is never a pass. Each case is set up so that without its refusal the audit
// would pass (clean locks) or count fewer findings, so removing the refusal fails the test.
import assert from "node:assert/strict";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runAudit } from "./audit-run.mjs";

const CLEAN = { vulnerableCrates: false, vulnerableNpm: false };
const CRATES_ONLY = { vulnerableCrates: true, vulnerableNpm: false };

/**
 * A refusal: exit 1, one `error:` line matching the reason, no pass printed and the run's folder kept for its log.
 * @param {ReturnType<typeof import("./audit-run.mjs").runAudit>} run
 * @param {RegExp} reason
 */
function assertRefused(run, reason) {
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stderr, reason);
  assert.equal(run.stderr.trim().split("\n").length, 1, run.stderr);
  assert.doesNotMatch(run.stdout, /no known vulnerability|known vulnerabilities: 0/);
  assert.equal(run.runFolders.length, 1);
}

test("crates data that does not find the control's advisory is refused", () => {
  const run = runAudit({ ...CLEAN, dataWithoutControl: "crates" });
  assertRefused(run, /^error: the crates advisory data does not find time 0\.1\.43 RUSTSEC-2020-0071 /);
});

test("npm data that does not find the control's advisory is refused", () => {
  const run = runAudit({ ...CLEAN, dataWithoutControl: "npm" });
  assertRefused(run, /^error: the npm advisory data does not find lodash 4\.17\.20 GHSA-35jh-r3h4-6jhm /);
});

test("a shell holding other advisory data than flake.lock pins is refused", () => {
  const run = runAudit({ ...CLEAN, flake: "other" });
  assertRefused(run, /^error: this shell holds other advisory data than flake\.lock pins; leave it/);
  assert.doesNotMatch(run.stdout, /^control:/m);
});

test("a flake that cannot be read offline is refused", () => {
  const run = runAudit({ ...CLEAN, flake: "unreadable" });
  assertRefused(run, /^error: the audit shell of this checkout cannot be read without the network/);
});

test("a tool that failed is no answer", () => {
  const run = runAudit({ ...CLEAN, plant: ({ root }) => rmSync(join(root, "Cargo.lock")) });
  assertRefused(run, /^error: no answer for Cargo\.lock: the tool ended with 2, the reading of its report with 2 /);
});

test("a reading that ends with an error is no answer, even with its output complete", () => {
  const run = runAudit({ ...CLEAN, reading: 'printf "%s\\n" "$output"; exit 1' });
  assertRefused(run, /^error: no answer for Cargo\.lock: the tool ended with 0, the reading of its report with 1 /);
});

test("findings missing from a reading that answers vulnerable are no answer", () => {
  const run = runAudit({ ...CRATES_ONLY, reading: 'printf "%s\\n" "$output" | grep -v "^vulnerable "; exit 0' });
  assertRefused(run, /^error: no answer for Cargo\.lock: the tool ended with 1 and 0 findings were counted/);
});

test("a reading that answers none while the tool said vulnerable is no answer", () => {
  const reading =
    'printf "%s\\n" "$output" | grep -v "^vulnerable " | sed "s/^answer vulnerable$/answer none/"; exit 0';
  const run = runAudit({ ...CRATES_ONLY, reading });
  assertRefused(run, /^error: no answer for Cargo\.lock: the tool ended with 1 and 0 findings were counted/);
});

// catches: only the data is compared, so a shell whose variables name other tools than the flake's audits with them.
test("a shell naming other tools than flake.lock pins is refused", () => {
  const run = runAudit({ ...CLEAN, flake: "other tools" });
  assertRefused(run, /^error: this shell holds other audit tools than flake\.lock pins; leave it and run /);
  assert.doesNotMatch(run.stdout, /^control:/m);
});

// catches: the stand-in nix answers a call that may fetch or write flake.lock, so the audit's `--offline` or
// `--no-write-lock-file` could go unseen.
test("the audit's question to the flake is refused by the stand-in nix without --offline or --no-write-lock-file", () => {
  for (const [file, option] of [
    ["scripts/audit.sh", "--offline "],
    ["scripts/lib/advisories.sh", "--no-write-lock-file "],
  ]) {
    /** @param {import("./audit-run.mjs").Places} places */
    const dropOption = ({ root }) => {
      const text = readFileSync(join(root, file), "utf8");
      assert.ok(text.includes(option), `${file} passes ${option}`);
      writeFileSync(join(root, file), text.replace(option, ""));
    };
    const run = runAudit({ ...CLEAN, plant: dropOption });
    assertRefused(run, /^error: the audit shell of this checkout cannot be read without the network/);
  }
});

// catches: data whose records cannot be read for their dates is audited and printed without a date.
test("advisory data that cannot be dated is refused", () => {
  const run = runAudit({
    ...CLEAN,
    plant: ({ root }) => rmSync(join(root, "..", "npm", "osv-scanner"), { recursive: true }),
  });
  assertRefused(run, /^error: the npm advisory data cannot be dated \(\.cache\/audit\/run\.[^/]+\/dates\.log\): /);
  assert.doesNotMatch(run.stdout, /^control:|^advisory data:/m);
});

const CHECK_FAILED =
  /^error: scripts\/audit\/accepted-advisories\.jsonl could not be checked: scripts\/audit\/check-accepted\.mjs ended with \d+ \(\.cache\/audit\/run\.[^/]+\/accepted\.log\); nothing was audited; report the log\n$/;

// catches: an error of the list's check itself (a bug in accepted.mjs) is reported as a list that cannot be read,
// with the advice to correct the list.
test("a failure of the accepted list's check that is not the list's is not blamed on the list", () => {
  const broken = [
    "export class ListProblem extends Error {}",
    "export function parseAcceptedList() { return null.entries; }",
    "export function requireScannedLocks() {}",
    "export function splitAccepted() {}",
    "",
  ].join("\n");
  let audits = "";
  /** @param {import("./audit-run.mjs").Places} places */
  const plant = ({ root }) => {
    writeFileSync(join(root, "scripts", "audit", "accepted.mjs"), broken);
    audits = join(root, ".cache", "audit");
  };
  const run = runAudit({ ...CLEAN, plant });
  assertRefused(run, CHECK_FAILED);
  assert.match(run.stderr, / ended with 1 /);
  const log = readFileSync(join(audits, run.runFolders[0], "accepted.log"), "utf8");
  assert.match(log, /^check-accepted\.mjs: "Cannot read properties of null/);
  assert.doesNotMatch(run.stdout, /^control:|^advisory data:/m);
});

// catches: a check that ended without a word (Node failing before it spoke) gives an `error: ;` line that blames
// the list.
test("a check of the accepted list that ends without a word is refused with its exit code", () => {
  for (const status of [2, 1]) {
    const silent = [
      "#!/usr/bin/env bash",
      `if [[ "$1" == */check-accepted.mjs ]]; then exit ${status}; fi`,
      `exec ${JSON.stringify(process.execPath)} "$@"`,
      "",
    ].join("\n");
    /** @param {import("./audit-run.mjs").Places} places */
    const plant = ({ firstOnPath }) => writeFileSync(join(firstOnPath, "node"), silent, { mode: 0o755 });
    const run = runAudit({ ...CLEAN, plant });
    assertRefused(run, CHECK_FAILED);
    assert.match(run.stderr, new RegExp(` ended with ${status} `));
  }
});
