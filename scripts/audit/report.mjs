// Prints the findings of one audit tool's JSON report, one per line: `vulnerable <package> <version> <advisory>
// <title>`, then `warning <kind> <package> <version> <advisory> <title>` (scripts/audit.sh; scripts/audit/findings.mjs
// reads the report and escapes every field).
// Usage: node report.mjs crates|npm <report.json>
// Exit: 0 nothing known, 1 a vulnerable dependency, 2 the report gives no answer (one line on stderr). The audit
// compares this with the tool's own exit code, so the two must stay 0 and 1 for the same answers.

import { readFileSync } from "node:fs";
import { crateFindings, npmFindings, shown } from "./findings.mjs";

const READERS = new Map([
  ["crates", crateFindings],
  ["npm", npmFindings],
]);
const VULNERABLE = 1;
const NO_ANSWER = 2;

try {
  const [ecosystem, reportPath] = process.argv.slice(2);
  const findings = readerOf(ecosystem)(JSON.parse(readFileSync(reportPath ?? "", "utf8")));
  process.stdout.write([...findings.vulnerable, ...findings.warnings].map((line) => `${line}\n`).join(""));
  process.exitCode = findings.vulnerable.length > 0 ? VULNERABLE : 0;
} catch (error) {
  // A parse error quotes the report, which holds advisory text.
  process.stderr.write(`report.mjs: ${shown(String(error instanceof Error ? error.message : error))}\n`);
  process.exitCode = NO_ANSWER;
}

/** @param {string | undefined} ecosystem */
function readerOf(ecosystem) {
  const reader = READERS.get(ecosystem ?? "");
  if (!reader) {
    throw new Error("usage: node report.mjs crates|npm <report.json>");
  }
  return reader;
}
