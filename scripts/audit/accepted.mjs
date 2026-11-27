// The accepted-advisory list (scripts/audit/accepted-advisories.jsonl): reads it, and sets the findings it accepts
// apart from the vulnerable ones. Pure: no file and no output; check-accepted.mjs and report.mjs are the edges.
// An entry accepts exactly one finding the audit prints: one advisory, of one package at one version, in one lock.
// Nothing else is accepted by it: not the advisory in another package, version or lock, and not another spelling of
// its id. An entry that accepts no finding is named as unmatched, which fails the audit, so the list never holds
// more than the audit finds.

import { escapeField, isPlainField, LONGEST_FIELD } from "./findings.mjs";

const NAMING_FIELDS = ["lock", "package", "version", "advisory"];
const FIELDS = [...NAMING_FIELDS, "reason"];

/**
 * @typedef {object} Acceptance one entry of the list
 * @property {number} line where the list holds it, counted from 1
 * @property {string} lock the lock the finding is in, as the audit prints it (`Cargo.lock`)
 * @property {string} package
 * @property {string} version
 * @property {string} advisory the advisory's id, spelled as the audit prints it
 * @property {string} reason why it is accepted
 */

/** A list that cannot be used: which line, and what is wrong with it. */
export class ListProblem extends Error {
  /** @param {number} line @param {string} problem */
  constructor(line, problem) {
    super(problem);
    this.line = line;
  }
}

/**
 * The entries of the list's text: one JSON object a line; empty lines and lines starting with `#` hold none.
 * Throws a `ListProblem` for the first line that is not a whole entry.
 * @param {string} text
 * @returns {Acceptance[]}
 */
export function parseAcceptedList(text) {
  const entries = text.split("\n").flatMap((written, index) => {
    const holdsEntry = written.trim() !== "" && !written.startsWith("#");
    return holdsEntry ? [parseEntry(written, index + 1)] : [];
  });
  requireNoRepeat(entries);
  return entries;
}

/** @param {string} written @param {number} line */
function parseEntry(written, line) {
  const entry = parseObject(written, line);
  const undeclared = Object.keys(entry).find((field) => !FIELDS.includes(field));
  requireEntry(undeclared === undefined, line, `the entry has a field the list does not know, ${shown(undeclared)}`);
  for (const field of FIELDS) {
    const missing = typeof entry[field] !== "string" || entry[field].trim() === "";
    requireEntry(!missing, line, `the entry has no ${field}`);
  }
  for (const field of NAMING_FIELDS) {
    requireEntry(isPlainField(entry[field]), line, `the entry's ${field} is not a plain word as the audit prints one`);
  }
  const whole = Array.from(/** @type {string} */ (entry.reason)).length <= LONGEST_FIELD;
  requireEntry(whole, line, `the entry's reason is longer than ${LONGEST_FIELD} characters`);
  return /** @type {Acceptance} */ ({ line, ...entry });
}

/** @param {string} written @param {number} line */
function parseObject(written, line) {
  let value;
  try {
    value = JSON.parse(written);
  } catch {
    value = undefined;
  }
  const isObject = typeof value === "object" && value !== null && !Array.isArray(value);
  requireEntry(isObject, line, "the line is not one JSON object");
  return /** @type {Record<string, unknown>} */ (value);
}

/** @param {Acceptance[]} entries */
function requireNoRepeat(entries) {
  const seen = new Map();
  for (const entry of entries) {
    const named = `${entry.lock} ${printedName(entry)}`;
    requireEntry(!seen.has(named), entry.line, `the entry repeats the one of line ${seen.get(named)}`);
    seen.set(named, entry.line);
  }
}

/**
 * Throws a `ListProblem` for the first entry whose lock is not one the audit scans: no scan would ever judge it.
 * @param {Acceptance[]} entries
 * @param {string[]} scannedLocks the locks as the audit prints them
 */
export function requireScannedLocks(entries, scannedLocks) {
  for (const entry of entries) {
    requireEntry(scannedLocks.includes(entry.lock), entry.line, "the entry names a lock the audit does not scan");
  }
}

/**
 * Sets the findings of one lock that its entries accept apart from the vulnerable ones. The lines are the ones a
 * reader of findings.mjs gives, `vulnerable <package> <version> <advisory> <title>`. An entry's package, version and
 * advisory are plain words, which a finding prints as they are and prints nothing else as, so comparing the printed
 * fields compares the values, case and all.
 * @param {string[]} vulnerable
 * @param {Acceptance[]} entries the entries of this lock
 * @returns {{ vulnerable: string[], accepted: string[], unmatched: string[] }} lines: the findings left vulnerable;
 *   `accepted <package> <version> <advisory> <title> reason <reason>`; and, for each entry no finding matched,
 *   `unmatched <package> <version> <advisory> line <line of the list>`
 */
export function splitAccepted(vulnerable, entries) {
  const acceptanceOf = (/** @type {string} */ finding) => entries.find((entry) => accepts(entry, finding));
  return {
    vulnerable: vulnerable.filter((finding) => acceptanceOf(finding) === undefined),
    accepted: vulnerable.flatMap((finding) => formatAccepted(finding, acceptanceOf(finding))),
    unmatched: entries
      .filter((entry) => !vulnerable.some((finding) => accepts(entry, finding)))
      .map((entry) => `unmatched ${printedName(entry)} line ${entry.line}`),
  };
}

/** @param {Acceptance} entry @param {string} finding a `vulnerable` line */
function accepts(entry, finding) {
  return finding.startsWith(`vulnerable ${printedName(entry)} `);
}

/** @param {string} finding @param {Acceptance | undefined} acceptance */
function formatAccepted(finding, acceptance) {
  if (acceptance === undefined) {
    return [];
  }
  return [`accepted ${finding.slice("vulnerable ".length)} reason ${escapeField(acceptance.reason)}`];
}

/** The package, version and advisory as a finding's line prints them. @param {Acceptance} entry */
function printedName(entry) {
  return `${entry.package} ${entry.version} ${entry.advisory}`;
}

/** @param {unknown} text */
function shown(text) {
  return escapeField(String(text));
}

/** @param {boolean} holds @param {number} line @param {string} problem */
function requireEntry(holds, line, problem) {
  if (!holds) {
    throw new ListProblem(line, problem);
  }
}
