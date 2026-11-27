// Advisory and lock text is outside input: escapeField is the only way it reaches the terminal.
import assert from "node:assert/strict";
import { test } from "node:test";
import { crateFindings, escapeField, npmFindings } from "../findings.mjs";
import { crateAdvisory, crateReport, npmAdvisory, npmPackage, npmReport, RAW_CONTROL } from "./reports.mjs";

const FORGED_SUMMARY = "overflow\nCargo.lock: known vulnerabilities: 0";

test("a plain word is shown bare", () => {
  assert.equal(escapeField("RUSTSEC-2026-0544"), "RUSTSEC-2026-0544");
  assert.equal(escapeField("@scope/name_1.2+build~x"), "@scope/name_1.2+build~x");
});

test("text with a space is quoted", () => {
  assert.equal(escapeField("heap buffer overflow"), '"heap buffer overflow"');
});

test("terminal control sequences are escaped, never passed raw", () => {
  const shown = escapeField("\u001b[31mred\u001b[0m\u0007\r");
  assert.equal(shown, '"\\u{1b}[31mred\\u{1b}[0m\\u{7}\\r"');
  assert.doesNotMatch(shown, RAW_CONTROL);
});

test("a line break cannot forge a line of the audit's output", () => {
  const shown = escapeField(FORGED_SUMMARY);
  assert.equal(shown, '"overflow\\nCargo.lock: known vulnerabilities: 0"');
  assert.equal(shown.split("\n").length, 1);
});

test("line and paragraph separators are escaped", () => {
  assert.equal(escapeField("a\u2028b\u2029c"), '"a\\u{2028}b\\u{2029}c"');
});

test("a right-to-left override is escaped", () => {
  assert.equal(escapeField("abc\u202edef"), '"abc\\u{202e}def"');
});

test("a quote and a backslash cannot end the quoted field", () => {
  assert.equal(escapeField('say "hi" \\ bye'), '"say \\"hi\\" \\\\ bye"');
});

test("a long text is cut at 200 characters and marked as cut", () => {
  const shown = escapeField("a".repeat(400));
  assert.equal(shown, `"${"a".repeat(200)}"...`);
});

test("a long plain word is cut too", () => {
  assert.equal(escapeField("b".repeat(201)), `"${"b".repeat(200)}"...`);
});

test("a cut never splits an escape or a character outside the basic plane", () => {
  const shown = escapeField(`${"x".repeat(199)}\u{1f600}\u001b`);
  assert.equal(shown, `"${"x".repeat(199)}\u{1f600}"...`);
  assert.doesNotMatch(shown, RAW_CONTROL);
});

test("a field that is not text is no answer", () => {
  for (const field of [undefined, null, 7, ["a"], { a: 1 }]) {
    assert.throws(() => escapeField(field), /no answer: a field of a finding is not text/);
  }
});

test("every field of a crate finding and warning is escaped", () => {
  const hostile = crateAdvisory("bad\u001bname", "1.0\n2", "RUSTSEC-\u0007", FORGED_SUMMARY);
  const findings = crateFindings(crateReport({ vulnerable: [hostile], warnings: { "un\nsound": [hostile] } }));
  for (const line of [...findings.vulnerable, ...findings.warnings]) {
    assert.doesNotMatch(line, RAW_CONTROL);
  }
  assert.match(findings.warnings[0], /^warning "un\\nsound" /);
});

test("every field of an npm finding is escaped", () => {
  const hostile = npmPackage("\u202eevil", "4.17.20\r", [npmAdvisory("GHSA-\u001b[2J", FORGED_SUMMARY)]);
  const [line] = npmFindings(npmReport([hostile])).vulnerable;
  assert.doesNotMatch(line, RAW_CONTROL);
  assert.equal(line.split(" ")[0], "vulnerable");
});
