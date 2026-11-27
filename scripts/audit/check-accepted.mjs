// Checks the accepted-advisory list before the audit uses it (scripts/audit.sh; scripts/audit/accepted.mjs reads it).
// Usage: node check-accepted.mjs <list> <lock the audit scans> ...
// Exit: 0 when every entry is whole and names a scanned lock; otherwise 1, with one line on stderr: `<list>:<line>:
// <what is wrong>`, or `<list>: cannot be read`. The list's path is printed as it was given; text of the list is
// printed escaped.

import { readFileSync } from "node:fs";
import { ListProblem, parseAcceptedList, requireScannedLocks } from "./accepted.mjs";

const [listPath = "", ...scannedLocks] = process.argv.slice(2);

try {
  requireScannedLocks(parseAcceptedList(readFileSync(listPath, "utf8")), scannedLocks);
} catch (error) {
  const problem = error instanceof ListProblem ? `${error.line}: ${error.message}` : " cannot be read";
  process.stderr.write(`${listPath}:${problem}\n`);
  process.exitCode = 1;
}
