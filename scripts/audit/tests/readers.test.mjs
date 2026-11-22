// The readers name each finding, and a report that does not answer is refused, never read as "nothing found".
import assert from "node:assert/strict";
import { test } from "node:test";
import { crateFindings, npmFindings } from "../findings.mjs";
import { crateAdvisory, crateReport, npmPackage, npmReport } from "./reports.mjs";

const NO_ANSWER = /the report gives no answer/;

test("a vulnerable crate is named with its version, advisory and title", () => {
  const findings = crateFindings(crateReport({ vulnerable: [crateAdvisory()] }));
  assert.deepEqual(findings.vulnerable, ["vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 overflow"]);
});

test("an advisory that names no vulnerability is a warning of its kind", () => {
  const warning = crateAdvisory("git2", "0.20.4", "RUSTSEC-2026-0183", "unsound");
  const findings = crateFindings(crateReport({ warnings: { unsound: [warning] } }));
  assert.deepEqual(findings, { vulnerable: [], warnings: ["warning unsound git2 0.20.4 RUSTSEC-2026-0183 unsound"] });
});

test("a crate report with an ignored advisory is refused", () => {
  const report = crateReport({ settings: { ignore: ["RUSTSEC-2026-0544"] } });
  assert.throws(() => crateFindings(report), /an advisory is ignored/);
});

test("a crate report with a severity threshold is refused", () => {
  const report = crateReport({ settings: { severity: "critical" } });
  assert.throws(() => crateFindings(report), /severity threshold/);
});

test("a crate report filtered by target architecture or system is refused", () => {
  assert.throws(() => crateFindings(crateReport({ settings: { target_arch: ["x86"] } })), /target architecture/);
  assert.throws(() => crateFindings(crateReport({ settings: { target_os: ["windows"] } })), /target system/);
});

test("a crate report whose settings are missing or of another shape is refused", () => {
  for (const settings of [undefined, null, [], { ignore: [] }]) {
    const report = { ...crateReport(), settings };
    assert.throws(() => crateFindings(report), NO_ANSWER);
  }
});

test("a crate report of a lock that lists no package is refused", () => {
  for (const packages of [0, -1, 1.5, "12", null]) {
    assert.throws(() => crateFindings(crateReport({ packages })), /lists no package/);
  }
  assert.throws(() => crateFindings({ ...crateReport(), lockfile: undefined }), /lists no package/);
});

test("a crate report without its vulnerability list or warnings is refused", () => {
  assert.throws(() => crateFindings({ ...crateReport(), vulnerabilities: {} }), NO_ANSWER);
  assert.throws(() => crateFindings({ ...crateReport(), warnings: [] }), NO_ANSWER);
  assert.throws(() => crateFindings(crateReport({ warnings: { unsound: {} } })), NO_ANSWER);
});

test("a crate finding without its package or advisory is refused", () => {
  assert.throws(() => crateFindings(crateReport({ vulnerable: [{}] })), NO_ANSWER);
  const withoutAdvisory = { package: { name: "a", version: "1" } };
  assert.throws(() => crateFindings(crateReport({ vulnerable: [withoutAdvisory] })), NO_ANSWER);
});

test("something other than a report is refused", () => {
  for (const report of [null, [], "report", 1, {}]) {
    assert.throws(() => crateFindings(report), NO_ANSWER);
    assert.throws(() => npmFindings(report), NO_ANSWER);
  }
});

test("a vulnerable npm package is named with its version, advisory and summary", () => {
  const findings = npmFindings(npmReport([npmPackage()]));
  assert.deepEqual(findings, {
    vulnerable: ['vulnerable happy-dom 21.0.1 GHSA-834v-8h66-3h79 "host code execution"'],
    warnings: [],
  });
});

test("an npm advisory without a summary is named with an empty title", () => {
  const findings = npmFindings(npmReport([npmPackage("lodash", "4.17.20", [{ id: "GHSA-35jh-r3h4-6jhm" }])]));
  assert.deepEqual(findings.vulnerable, ['vulnerable lodash 4.17.20 GHSA-35jh-r3h4-6jhm ""']);
});

test("an npm report without results, packages or advisories is refused", () => {
  assert.throws(() => npmFindings({ results: {} }), NO_ANSWER);
  assert.throws(() => npmFindings({ results: [{}] }), NO_ANSWER);
  assert.throws(() => npmFindings(npmReport([{ package: { name: "a", version: "1" } }])), NO_ANSWER);
});

test("an npm finding without its package or advisory id is refused", () => {
  assert.throws(() => npmFindings(npmReport([{ vulnerabilities: [{ id: "GHSA-x" }] }])), NO_ANSWER);
  assert.throws(() => npmFindings(npmReport([npmPackage("a", "1", [{ summary: "s" }])])), NO_ANSWER);
});
