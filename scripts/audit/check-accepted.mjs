// Checks the accepted-advisory list before the audit uses it (scripts/audit.sh; scripts/audit/accepted.mjs reads it).
// Usage: node check-accepted.mjs <list> <lock the audit scans> ...
// Exit: 0 when every entry is whole and names a scanned lock. 2 when the list cannot be used, with one line on stderr:
// `<list>:<line>: <what is wrong>`, or `<list>: cannot be read`. Any other exit (1 with `check-accepted.mjs: <error>`,
// or Node's own failures) is a failure of the check, never the list's. The list's path is printed as it was given;
// text of the list and of an error is printed escaped.

import { readFileSync } from "node:fs";
import { ListProblem, parseAcceptedList, requireScannedLocks } from "./accepted.mjs";
import { escapeField } from "./findings.mjs";

// Node itself ends with 1 on an error nothing caught, so the list's refusal has a code of its own.
const LIST_UNUSABLE = 2;
const OWN_FAILURE = 1;

class UnreadableList extends Error {}

const [listPath = "", ...scannedLocks] = process.argv.slice(2);

try {
  requireScannedLocks(parseAcceptedList(readList()), scannedLocks);
} catch (error) {
  reportFailure(error);
}

function readList() {
  try {
    return readFileSync(listPath, "utf8");
  } catch {
    throw new UnreadableList();
  }
}

/** @param {unknown} error */
function reportFailure(error) {
  if (error instanceof ListProblem) refuseList(`${error.line}: ${error.message}`);
  else if (error instanceof UnreadableList) refuseList(" cannot be read");
  else reportOwnFailure(error);
}

/** @param {string} problem */
function refuseList(problem) {
  process.stderr.write(`${listPath}:${problem}\n`);
  process.exitCode = LIST_UNUSABLE;
}

/** @param {unknown} error */
function reportOwnFailure(error) {
  process.stderr.write(`check-accepted.mjs: ${escapeField(String(error instanceof Error ? error.message : error))}\n`);
  process.exitCode = OWN_FAILURE;
}
