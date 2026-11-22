// Decides the answer for one scanned lock from its audit tool's exit code and report (scripts/audit.sh). Pure: no
// file and no output; scripts/audit/report.mjs is the edge around it.
// The tool and the reading of its report must agree, on "nothing known" (exit 0) or on "vulnerable" (exit 1); a tool
// that failed, a report that cannot be read and a disagreement are no answer, never a pass.

import { crateFindings, npmFindings, requireAnswer } from "./findings.mjs";

const READERS = new Map([
  ["crates", crateFindings],
  ["npm", npmFindings],
]);
const ANSWER_OF_TOOL_STATUS = new Map([
  ["0", "none"],
  ["1", "vulnerable"],
]);

/**
 * @typedef {object} Scan
 * @property {string | undefined} ecosystem `crates` or `npm`: which reader reads the report
 * @property {string} reportText the tool's JSON report
 * @property {string | undefined} toolStatus the tool's exit code, as the shell gives it
 */

/**
 * The lines report.mjs prints: the findings, then the answer as the last line, `answer none` or `answer vulnerable`.
 * Throws when there is no answer.
 * @param {Scan} scan
 * @returns {string[]}
 */
export function decideAnswer({ ecosystem, reportText, toolStatus }) {
  const findings = selectReader(ecosystem)(JSON.parse(reportText));
  const answer = findings.vulnerable.length > 0 ? "vulnerable" : "none";
  requireAnswer(
    ANSWER_OF_TOOL_STATUS.get(toolStatus ?? "") === answer,
    `the tool ended with ${toolStatus}, its report says ${answer}`,
  );
  return [...findings.vulnerable, ...findings.warnings, `answer ${answer}`];
}

/** @param {string | undefined} ecosystem */
function selectReader(ecosystem) {
  const reader = READERS.get(ecosystem ?? "");
  if (!reader) {
    throw new Error("usage: node report.mjs crates|npm <report.json> <tool exit code>");
  }
  return reader;
}
