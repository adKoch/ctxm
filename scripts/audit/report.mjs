// Prints the findings of one audit tool's JSON report, one per line: `vulnerable <package> <version> <advisory>
// <title>`, then `accepted <package> <version> <advisory> <title> reason <reason>`, `unmatched <package> <version>
// <advisory> line <line of the list>` and `warning <kind> <package> <version> <advisory> <title>`, then the answer,
// `answer none` or `answer vulnerable` (scripts/audit.sh; scripts/audit/answer.mjs decides it, findings.mjs reads the
// report and escapes every field, accepted.mjs reads the accepted-advisory list).
// Usage: node report.mjs crates|npm <report.json> <tool exit code> [<lock> <accepted list>]
// With a lock, as the audit prints it, and the list, the list's entries of that lock are applied; a control is read
// without them.
// Exit: 0 answered, 2 no answer (one line on stderr). Any exit but 0, Node's own failures too, is no answer: the
// answer is only ever in the last line.

import { readFileSync } from "node:fs";
import { parseAcceptedList } from "./accepted.mjs";
import { decideAnswer } from "./answer.mjs";
import { escapeField } from "./findings.mjs";

const NO_ANSWER = 2;

try {
  const [ecosystem, reportPath, toolStatus, lock, listPath] = process.argv.slice(2);
  const acceptances = listPath === undefined ? [] : readAcceptances(listPath, lock);
  const reportText = readFileSync(reportPath ?? "", "utf8");
  const lines = decideAnswer({ ecosystem, reportText, toolStatus, acceptances });
  process.stdout.write(lines.map((line) => `${line}\n`).join(""));
} catch (error) {
  // A parse error quotes the report, which holds advisory text.
  process.stderr.write(`report.mjs: ${escapeField(String(error instanceof Error ? error.message : error))}\n`);
  process.exitCode = NO_ANSWER;
}

/** @param {string} listPath @param {string | undefined} lock */
function readAcceptances(listPath, lock) {
  return parseAcceptedList(readFileSync(listPath, "utf8")).filter((entry) => entry.lock === lock);
}
