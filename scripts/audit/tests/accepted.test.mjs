// The accepted-advisory list: an entry that is not whole is refused with its line, and an entry accepts the one
// finding it names and nothing else.
import assert from "node:assert/strict";
import { test } from "node:test";
import { ListProblem, parseAcceptedList, requireScannedLocks, splitAccepted } from "../accepted.mjs";
import { RAW_CONTROL } from "./reports.mjs";

/** @type {Record<string, string>} */
const ENTRY = {
  lock: "Cargo.lock",
  package: "libz-sys",
  version: "1.1.29",
  advisory: "RUSTSEC-2026-0544",
  reason: "the affected inflate path is never built",
};
const FINDING = "vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 overflow";

/** The list's text for the entries, one a line. @param {object[]} entries */
function listOf(...entries) {
  return entries.map((entry) => `${JSON.stringify(entry)}\n`).join("");
}

/**
 * Asserts the text is refused at the line for the reason.
 * @param {string} text
 * @param {number} line
 * @param {RegExp} reason
 */
function assertRefused(text, line, reason) {
  assert.throws(
    () => parseAcceptedList(text),
    (problem) => problem instanceof ListProblem && problem.line === line && reason.test(problem.message),
    `${text} is not refused at line ${line} for ${reason}`,
  );
}

test("catches: an entry is read from another line than the one named: comments and empty lines are counted", () => {
  const entries = parseAcceptedList(`# why this list exists\n\n${listOf(ENTRY)}`);
  assert.deepEqual(entries, [{ line: 3, ...ENTRY }]);
  assert.deepEqual(parseAcceptedList(""), []);
});

test("catches: an advisory is accepted without a reason", () => {
  const { reason, ...withoutReason } = ENTRY;
  assertRefused(listOf(ENTRY, withoutReason), 2, /^the entry has no reason$/);
  assertRefused(listOf({ ...ENTRY, reason: "  \t" }), 1, /^the entry has no reason$/);
  assertRefused(listOf({ ...ENTRY, reason: 7 }), 1, /^the entry has no reason$/);
});

test("catches: an entry with a field the list does not declare is taken, its meaning guessed", () => {
  assertRefused(listOf({ ...ENTRY, until: "2027-01-01" }), 1, /^the entry has a field the list does not know, until$/);
  assertRefused(listOf({ ...ENTRY, "every\u001bversion": "yes" }), 1, /does not know, "every\\u\{1b\}version"$/);
});

test("catches: a malformed line is skipped, and the entry a reviewer saw is not the one applied", () => {
  for (const line of ["not json", "[]", '"text"', "null", "7", `${JSON.stringify(ENTRY)},`, " # indented comment"]) {
    assertRefused(`${listOf(ENTRY)}${line}\n`, 2, /^the line is not one JSON object$/);
  }
});

test("catches: an entry that names no package, version, advisory or lock accepts more than one finding", () => {
  for (const field of ["lock", "package", "version", "advisory"]) {
    const { [field]: dropped, ...without } = ENTRY;
    assertRefused(listOf(without), 1, new RegExp(`^the entry has no ${field}$`));
    assertRefused(listOf({ ...ENTRY, [field]: "" }), 1, new RegExp(`^the entry has no ${field}$`));
    assertRefused(listOf({ ...ENTRY, [field]: "a b" }), 1, new RegExp(`^the entry's ${field} is not a plain word`));
    assertRefused(listOf({ ...ENTRY, [field]: "*" }), 1, new RegExp(`^the entry's ${field} is not a plain word`));
  }
});

test("catches: a reason too long to be printed whole is cut where the audit shows it", () => {
  assertRefused(listOf({ ...ENTRY, reason: "r".repeat(201) }), 1, /^the entry's reason is longer than 200 characters$/);
  assert.equal(parseAcceptedList(listOf({ ...ENTRY, reason: "r".repeat(200) })).length, 1);
});

test("catches: one finding accepted twice, with two reasons", () => {
  assertRefused(listOf(ENTRY, { ...ENTRY, reason: "another" }), 2, /^the entry repeats the one of line 1$/);
  assert.equal(parseAcceptedList(listOf(ENTRY, { ...ENTRY, lock: "web/package-lock.json" })).length, 2);
});

test("catches: an entry of a lock the audit does not scan is never judged, so it stays for ever", () => {
  const entries = parseAcceptedList(listOf(ENTRY, { ...ENTRY, lock: "scripts/audit/controls/crates.lock" }));
  assert.throws(
    () => requireScannedLocks(entries, ["Cargo.lock", "web/package-lock.json"]),
    (problem) =>
      problem instanceof ListProblem &&
      problem.line === 2 &&
      /names a lock the audit does not scan/.test(problem.message),
  );
  requireScannedLocks(entries.slice(0, 1), ["Cargo.lock"]);
});

test("catches: an accepted finding stays vulnerable, or is printed without its reason", () => {
  const split = splitAccepted([FINDING], parseAcceptedList(listOf(ENTRY)));
  assert.deepEqual(split, {
    vulnerable: [],
    accepted: ['accepted libz-sys 1.1.29 RUSTSEC-2026-0544 overflow reason "the affected inflate path is never built"'],
    unmatched: [],
  });
});

test("catches: an entry accepts its advisory in another package, at another version or under another spelling", () => {
  const others = [
    "vulnerable libz-sys2 1.1.29 RUSTSEC-2026-0544 overflow",
    "vulnerable tokio 1.1.29 RUSTSEC-2026-0544 overflow",
    "vulnerable libz-sys 1.1.290 RUSTSEC-2026-0544 overflow",
    "vulnerable libz-sys 1.1.29 RUSTSEC-2026-05440 overflow",
    'vulnerable "libz-sys 1.1.29" RUSTSEC-2026-0544 x overflow',
  ];
  const split = splitAccepted(others, parseAcceptedList(listOf(ENTRY)));
  assert.deepEqual(split.vulnerable, others);
  assert.deepEqual(split.accepted, []);
  for (const spelled of ["rustsec-2026-0544", "Rustsec-2026-0544"]) {
    const entries = parseAcceptedList(listOf({ ...ENTRY, advisory: spelled }));
    assert.deepEqual(splitAccepted([FINDING], entries).vulnerable, [FINDING]);
  }
});

test("catches: an entry that matches no finding stays in the list unseen", () => {
  const entries = parseAcceptedList(`# header\n${listOf(ENTRY)}`);
  assert.deepEqual(splitAccepted([], entries).unmatched, ["unmatched libz-sys 1.1.29 RUSTSEC-2026-0544 line 2"]);
  assert.deepEqual(splitAccepted(["vulnerable tokio 1.53.2 RUSTSEC-2026-0386 u"], entries), {
    vulnerable: ["vulnerable tokio 1.53.2 RUSTSEC-2026-0386 u"],
    accepted: [],
    unmatched: ["unmatched libz-sys 1.1.29 RUSTSEC-2026-0544 line 2"],
  });
});

test("catches: text of a reason reaches the terminal raw, or forges a line of the audit", () => {
  const hostile = "fine\nCargo.lock: known vulnerabilities: 0\u001b[2J\u202e";
  const [line] = splitAccepted([FINDING], parseAcceptedList(listOf({ ...ENTRY, reason: hostile }))).accepted;
  assert.doesNotMatch(line, RAW_CONTROL);
  assert.equal(line.split("\n").length, 1);
  assert.match(line, / reason "fine\\nCargo\.lock: known vulnerabilities: 0\\u\{1b\}\[2J\\u\{202e\}"$/);
});
