// Decides the answer for one scanned lock from its audit tool's exit code and report (scripts/audit.sh). Pure: no
// file and no output; scripts/audit/report.mjs is the edge around it.
// The tool and the reading of its report must agree, on "nothing known" (exit 0) or on "vulnerable" (exit 1); a tool
// that failed, a report that cannot be read and a disagreement are no answer, never a pass.
// The answer is the tool's: a finding the accepted-advisory list accepts (scripts/audit/accepted.mjs) is named as
// accepted, after the agreement and without changing the answer.

import { splitAccepted } from "./accepted.mjs";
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
 * @property {import("./accepted.mjs").Acceptance[]} [acceptances] the accepted-advisory list's entries of this lock;
 *   none for a control, which the list never reaches
 */

/**
 * The lines report.mjs prints: the findings left vulnerable, the accepted ones, the list's entries no finding
 * matched and the warnings, then the answer as the last line, `answer none` or `answer vulnerable`. Throws when
 * there is no answer.
 * @param {Scan} scan
 * @returns {string[]}
 */
export function decideAnswer({ ecosystem, reportText, toolStatus, acceptances = [] }) {
  const findings = selectReader(ecosystem)(JSON.parse(reportText));
  const answer = findings.vulnerable.length > 0 ? "vulnerable" : "none";
  requireAnswer(
    ANSWER_OF_TOOL_STATUS.get(toolStatus ?? "") === answer,
    `the tool ended with ${toolStatus}, its report says ${answer}`,
  );
  const { vulnerable, accepted, unmatched } = splitAccepted(findings.vulnerable, acceptances);
  return [...vulnerable, ...accepted, ...unmatched, ...findings.warnings, `answer ${answer}`];
}

/** @param {string | undefined} ecosystem */
function selectReader(ecosystem) {
  const reader = READERS.get(ecosystem ?? "");
  if (!reader) {
    throw new Error("usage: node report.mjs crates|npm <report.json> <tool exit code> [<lock> <accepted list>]");
  }
  return reader;
}
