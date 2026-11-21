// Prints the findings of one audit tool's JSON report, one per line: `vulnerable <package> <version> <advisory>
// <title>`, then `warning <kind> <package> <version> <advisory> <title>`, then the answer, `answer none` or `answer
// vulnerable` (scripts/audit.sh; scripts/audit/answer.mjs decides it, findings.mjs reads the report and escapes every
// field).
// Usage: node report.mjs crates|npm <report.json> <tool exit code>
// Exit: 0 answered, 2 no answer (one line on stderr). Any exit but 0, Node's own failures too, is no answer: the
// answer is only ever in the last line.

import { readFileSync } from "node:fs";
import { decideAnswer } from "./answer.mjs";
import { escapeField } from "./findings.mjs";

const NO_ANSWER = 2;

try {
  const [ecosystem, reportPath, toolStatus] = process.argv.slice(2);
  const lines = decideAnswer({ ecosystem, reportText: readFileSync(reportPath ?? "", "utf8"), toolStatus });
  process.stdout.write(lines.map((line) => `${line}\n`).join(""));
} catch (error) {
  // A parse error quotes the report, which holds advisory text.
  process.stderr.write(`report.mjs: ${escapeField(String(error instanceof Error ? error.message : error))}\n`);
  process.exitCode = NO_ANSWER;
}
