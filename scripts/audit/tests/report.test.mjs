// report.mjs is the edge scripts/audit.sh runs: exit 0 only with an answer, and no raw outside text on stderr.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { RAW_CONTROL, crateAdvisory, crateReport } from "./reports.mjs";

const REPORT_SCRIPT = fileURLToPath(new URL("../report.mjs", import.meta.url));
const NO_ANSWER = 2;
const REPORTS_DIR = mkdtempSync(join(tmpdir(), "audit-report-test-"));
after(() => rmSync(REPORTS_DIR, { recursive: true, force: true }));

/**
 * Runs report.mjs on a report written to a file of its own, as audit.sh does.
 * @param {string} ecosystem @param {string} report @param {string[]} toolStatus none, or the tool's exit code
 */
function runReport(ecosystem, report, ...toolStatus) {
  const reportPath = mkdtempSync(join(REPORTS_DIR, "run-")) + "/report.json";
  writeFileSync(reportPath, report);
  return spawnSync(process.execPath, [REPORT_SCRIPT, ecosystem, reportPath, ...toolStatus], { encoding: "utf8" });
}

test("an answered report exits 0 with the answer as its last line", () => {
  const run = runReport("crates", JSON.stringify(crateReport({ vulnerable: [crateAdvisory()] })), "1");
  assert.equal(run.status, 0);
  assert.equal(run.stdout, "vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 overflow\nanswer vulnerable\n");
});

test("a disagreement exits with no answer and prints no finding", () => {
  const run = runReport("crates", JSON.stringify(crateReport({ vulnerable: [crateAdvisory()] })), "0");
  assert.equal(run.status, NO_ANSWER);
  assert.equal(run.stdout, "");
  assert.equal(
    run.stderr,
    'report.mjs: "the report gives no answer: the tool ended with 0, its report says vulnerable"\n',
  );
});

test("a report that cannot be read exits with no answer", () => {
  const run = spawnSync(process.execPath, [REPORT_SCRIPT, "crates", join(REPORTS_DIR, "missing.json"), "0"]);
  assert.equal(run.status, NO_ANSWER);
  assert.equal(run.stdout.length, 0);
});

test("a missing tool exit code exits with no answer", () => {
  const run = runReport("crates", JSON.stringify(crateReport()));
  assert.equal(run.status, NO_ANSWER);
  assert.equal(run.stdout, "");
});

test("a parse error that quotes hostile report text prints it escaped on one line", () => {
  const run = runReport("npm", '\u001b[2J\u0007\nerror: forged‮ "', "0");
  assert.equal(run.status, NO_ANSWER);
  assert.equal(run.stderr.split("\n").length, 2);
  assert.doesNotMatch(run.stderr.trimEnd(), RAW_CONTROL);
});
