// scripts/audit.sh with an accepted-advisory list: an accepted finding passes and is still printed, with its reason;
// a list that is not whole stops the audit before it audits; an entry accepts nothing but its own finding.
import assert from "node:assert/strict";
import { rmSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runAudit } from "./audit-run.mjs";
import { RAW_CONTROL } from "./reports.mjs";

const CLEAN = { vulnerableCrates: false, vulnerableNpm: false };
const LIBZ = { lock: "Cargo.lock", package: "libz-sys", version: "1.1.29", advisory: "RUSTSEC-2026-0544" };
const HAPPY_DOM = {
  lock: "web/package-lock.json",
  package: "happy-dom",
  version: "21.0.1",
  advisory: "GHSA-834v-8h66-3h79",
};
const LIBZ_FINDING = /^Cargo\.lock: vulnerable libz-sys 1\.1\.29 RUSTSEC-2026-0544 /m;
const PASS = /^no known vulnerability in the locked dependencies/m;

/** The list's text for the entries, each given a reason unless it has one. @param {object[]} entries */
function listOf(...entries) {
  return entries.map((entry) => `${JSON.stringify({ reason: "not reachable from ctxm", ...entry })}\n`).join("");
}

/**
 * A list the audit refuses to use: exit 1, one `error:` line naming the list and the line, nothing audited.
 * @param {ReturnType<typeof import("./audit-run.mjs").runAudit>} run
 * @param {number} line
 * @param {string} problem
 */
function assertListRefused(run, line, problem) {
  assert.equal(run.status, 1, run.stdout);
  assert.equal(run.stderr.trim().split("\n").length, 1, run.stderr);
  assert.ok(run.stderr.startsWith(`error: scripts/audit/accepted-advisories.jsonl:${line}: ${problem}; `), run.stderr);
  assert.match(run.stderr, /; nothing was audited; correct the list in a reviewed change /);
  assert.doesNotMatch(run.stdout, /^control:|known vulnerabilities|^Cargo\.lock|no known vulnerability/m);
}

test("catches: an accepted advisory still fails the audit, or passes without being printed with its reason", () => {
  const run = runAudit({ accepted: `# reviewed with the owner\n${listOf(LIBZ, HAPPY_DOM)}` });
  assert.equal(run.status, 0, run.stderr);
  assert.match(
    run.stdout,
    /^Cargo\.lock: accepted libz-sys 1\.1\.29 RUSTSEC-2026-0544 "heap buffer overflow" reason "not reachable from ctxm"$/m,
  );
  assert.match(run.stdout, /^web\/package-lock\.json: accepted happy-dom 21\.0\.1 GHSA-834v-8h66-3h79 .* reason "not/m);
  assert.match(run.stdout, /^Cargo\.lock: known vulnerabilities: 0$/m);
  assert.match(
    run.stdout,
    /^no known vulnerability in the locked dependencies but the accepted ones \(2, listed above\)$/m,
  );
  assert.deepEqual(run.runFolders, []);
});

test("catches: one accepted advisory passes the findings beside it", () => {
  const run = runAudit({ accepted: listOf(HAPPY_DOM) });
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stdout, LIBZ_FINDING);
  assert.match(run.stderr, /^error: the locked dependencies have known vulnerabilities \(1, listed above\)/);
});

test("catches: an entry without a reason, with an undeclared field or malformed is used, or skipped unseen", () => {
  const { lock, ...withoutLock } = LIBZ;
  assertListRefused(runAudit({ accepted: listOf(HAPPY_DOM, { ...LIBZ, reason: "" }) }), 2, "the entry has no reason");
  assertListRefused(
    runAudit({ accepted: listOf({ ...LIBZ, expires: "never" }) }),
    1,
    "the entry has a field the list does not know, expires",
  );
  assertListRefused(
    runAudit({ accepted: `# header\n\n{"lock": "Cargo.lock"\n` }),
    3,
    "the line is not one JSON object",
  );
  assertListRefused(runAudit({ accepted: listOf(withoutLock) }), 1, "the entry has no lock");
  assertListRefused(runAudit({ accepted: listOf(LIBZ, LIBZ) }), 2, "the entry repeats the one of line 1");
});

test("catches: a list that cannot be read is taken for an empty one", () => {
  const run = runAudit({ ...CLEAN, plant: ({ root }) => rmList(root) });
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stderr, /^error: scripts\/audit\/accepted-advisories\.jsonl: cannot be read; nothing was audited; /);
  assert.doesNotMatch(run.stdout, PASS);
});

test("catches: an entry for one package accepts the same advisory in another package", () => {
  const inTokio = {
    crate: "tokio",
    version: "1.53.2",
    id: "RUSTSEC-2026-0544",
    kind: "vulnerable",
    title: "shared",
    date: "2026-11-02",
  };
  const run = runAudit({ ...CLEAN, vulnerableCrates: true, moreCrateAdvisories: [inTokio], accepted: listOf(LIBZ) });
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stdout, /^Cargo\.lock: accepted libz-sys 1\.1\.29 RUSTSEC-2026-0544 /m);
  assert.match(run.stdout, /^Cargo\.lock: vulnerable tokio 1\.53\.2 RUSTSEC-2026-0544 shared$/m);
  assert.match(run.stdout, /^Cargo\.lock: known vulnerabilities: 1$/m);
});

test("catches: a case variant of an advisory's id, or an entry of the other lock, accepts the finding", () => {
  for (const entry of [
    { ...LIBZ, advisory: "rustsec-2026-0544" },
    { ...LIBZ, lock: "web/package-lock.json" },
  ]) {
    const run = runAudit({ ...CLEAN, vulnerableCrates: true, accepted: listOf(entry) });
    assert.equal(run.status, 1, run.stdout);
    assert.match(run.stdout, LIBZ_FINDING);
    assert.match(run.stdout, /: unmatched libz-sys 1\.1\.29 \S+ line 1$/m);
    assert.doesNotMatch(run.stdout, /: accepted /);
  }
});

test("catches: an entry no finding matches (the dependency was upgraded) stays in the list and the audit passes", () => {
  const run = runAudit({ ...CLEAN, accepted: `# header\n${listOf(LIBZ)}` });
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stdout, /^Cargo\.lock: unmatched libz-sys 1\.1\.29 RUSTSEC-2026-0544 line 2$/m);
  assert.match(
    run.stderr,
    /^error: scripts\/audit\/accepted-advisories\.jsonl accepts advisories the audit does not find \(1, listed above as unmatched\); take their entries out in a reviewed change\n$/,
  );
  assert.doesNotMatch(run.stdout, PASS);
  assert.deepEqual(run.runFolders, []);
});

test("catches: a warning is accepted, though it never failed the audit", () => {
  const unsound = { lock: "Cargo.lock", package: "tokio", version: "1.53.2", advisory: "RUSTSEC-2026-0386" };
  const run = runAudit({ ...CLEAN, accepted: listOf(unsound) });
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stdout, /^Cargo\.lock: warning unsound tokio 1\.53\.2 RUSTSEC-2026-0386 /m);
  assert.match(run.stdout, /^Cargo\.lock: unmatched tokio 1\.53\.2 RUSTSEC-2026-0386 line 1$/m);
});

test("catches: accepting a control's advisory lets data without it pass the control", () => {
  const control = { lock: "Cargo.lock", package: "time", version: "0.1.43", advisory: "RUSTSEC-2020-0071" };
  const withoutData = runAudit({ ...CLEAN, dataWithoutControl: "crates", accepted: listOf(control) });
  assert.equal(withoutData.status, 1, withoutData.stdout);
  assert.match(withoutData.stderr, /^error: the crates advisory data does not find time 0\.1\.43 RUSTSEC-2020-0071 /);
  const inItsLock = runAudit({
    ...CLEAN,
    accepted: listOf({ ...control, lock: "scripts/audit/controls/crates.lock" }),
  });
  assertListRefused(inItsLock, 1, "the entry names a lock the audit does not scan");
  const withData = runAudit({ ...CLEAN, accepted: listOf(control) });
  assert.equal(withData.status, 1, withData.stdout);
  assert.match(withData.stdout, /^control: the crates data finds time 0\.1\.43 RUSTSEC-2020-0071$/m);
  assert.match(withData.stdout, /^Cargo\.lock: unmatched time 0\.1\.43 RUSTSEC-2020-0071 line 1$/m);
});

test("catches: hostile text of a reason, or of a refused entry, reaches the terminal raw", () => {
  const reason = "fine\nno known vulnerability in the locked dependencies\u001b[2J\u202e";
  const accepted = runAudit({ accepted: listOf({ ...LIBZ, reason }, HAPPY_DOM) });
  assert.equal(accepted.status, 0, accepted.stderr);
  for (const line of accepted.stdout.split("\n")) assert.doesNotMatch(line, RAW_CONTROL);
  assert.match(
    accepted.stdout,
    / reason "fine\\nno known vulnerability in the locked dependencies\\u\{1b\}\[2J\\u\{202e\}"$/m,
  );
  assert.equal(accepted.stdout.match(/^no known vulnerability/gm)?.length, 1);
  const refused = runAudit({ accepted: listOf({ ...LIBZ, "a\u001b[2J\nb": "x" }) });
  assertListRefused(refused, 1, 'the entry has a field the list does not know, "a\\u{1b}[2J\\nb"');
});

/** @param {string} root */
function rmList(root) {
  rmSync(join(root, "scripts", "audit", "accepted-advisories.jsonl"));
}
