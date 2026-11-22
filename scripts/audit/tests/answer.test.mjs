// The agreement rule: a lock has an answer only when its tool's exit code and the reading of its report agree.
import assert from "node:assert/strict";
import { test } from "node:test";
import { decideAnswer } from "../answer.mjs";
import { crateAdvisory, crateReport, npmPackage, npmReport } from "./reports.mjs";

const VULNERABLE_CRATES = JSON.stringify(crateReport({ vulnerable: [crateAdvisory()] }));
const CLEAN_CRATES = JSON.stringify(crateReport());
const NO_ANSWER = /the report gives no answer/;

test("a tool that says vulnerable and a report that names a finding answer vulnerable", () => {
  const lines = decideAnswer({ ecosystem: "crates", reportText: VULNERABLE_CRATES, toolStatus: "1" });
  assert.deepEqual(lines, ["vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 overflow", "answer vulnerable"]);
});

test("a tool that says nothing known and a report without findings answer none", () => {
  assert.deepEqual(decideAnswer({ ecosystem: "crates", reportText: CLEAN_CRATES, toolStatus: "0" }), ["answer none"]);
});

test("warnings alone answer none, after the warning lines", () => {
  const report = crateReport({ warnings: { unsound: [crateAdvisory("tokio", "1.53.2", "RUSTSEC-2026-0386", "u")] } });
  const lines = decideAnswer({ ecosystem: "crates", reportText: JSON.stringify(report), toolStatus: "0" });
  assert.deepEqual(lines, ["warning unsound tokio 1.53.2 RUSTSEC-2026-0386 u", "answer none"]);
});

test("the answer is always the last line", () => {
  const report = JSON.stringify(npmReport([npmPackage(), npmPackage("lodash", "4.17.20")]));
  const lines = decideAnswer({ ecosystem: "npm", reportText: report, toolStatus: "1" });
  assert.equal(lines.length, 3);
  assert.equal(lines.at(-1), "answer vulnerable");
});

test("a tool that says vulnerable while its report names nothing is no answer", () => {
  assert.throws(() => decideAnswer({ ecosystem: "crates", reportText: CLEAN_CRATES, toolStatus: "1" }), NO_ANSWER);
  const npmClean = JSON.stringify(npmReport());
  assert.throws(() => decideAnswer({ ecosystem: "npm", reportText: npmClean, toolStatus: "1" }), NO_ANSWER);
});

test("a tool that says nothing known while its report names a finding is no answer", () => {
  assert.throws(() => decideAnswer({ ecosystem: "crates", reportText: VULNERABLE_CRATES, toolStatus: "0" }), NO_ANSWER);
});

test("a tool that failed is no answer, whatever its report says", () => {
  for (const toolStatus of ["2", "101", "127", "141", "", "01", " 1", undefined]) {
    for (const reportText of [CLEAN_CRATES, VULNERABLE_CRATES]) {
      assert.throws(() => decideAnswer({ ecosystem: "crates", reportText, toolStatus }), NO_ANSWER);
    }
  }
});

test("a report that is not JSON is no answer", () => {
  for (const reportText of ["", "<html>error</html>", '{"settings":', "null"]) {
    assert.throws(() => decideAnswer({ ecosystem: "crates", reportText, toolStatus: "0" }));
  }
});

test("an ecosystem the audit does not know is refused", () => {
  for (const ecosystem of ["pip", "", undefined, "constructor"]) {
    assert.throws(() => decideAnswer({ ecosystem, reportText: CLEAN_CRATES, toolStatus: "0" }), /usage/);
  }
});
