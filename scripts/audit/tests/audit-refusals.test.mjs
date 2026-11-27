// scripts/audit.sh's refusals: no answer is never a pass. Each case is set up so that without its refusal the audit
// would pass (clean locks) or count fewer findings, so removing the refusal fails the test.
import assert from "node:assert/strict";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runAudit } from "./audit-run.mjs";

const CLEAN = { vulnerableCrates: false, vulnerableNpm: false };
const CRATES_ONLY = { vulnerableCrates: true, vulnerableNpm: false };

/** A refusal: exit 1, one `error:` line matching the reason, no pass printed and the run's folder kept for its log. */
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
