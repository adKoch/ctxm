// Reads the JSON report of an audit tool into findings, each a line safe to print (scripts/audit.sh). Pure: no file
// and no output; scripts/audit/report.mjs is the edge around it.
// A report that does not answer (an unexpected shape, an ignored advisory, a lock without packages) throws: the audit
// treats no answer as a failure, never as "nothing found".
// Every text of a lock or an advisory goes through `shown`, here and nowhere else.

/**
 * @typedef {{ vulnerable: string[], warnings: string[] }} Findings
 * `vulnerable` fails the audit; `warnings` are advisories that name no vulnerability (unsound, unmaintained).
 */

const LONGEST_FIELD = 200;
const PLAIN_FIELD = /^[A-Za-z0-9@/._+~-]+$/;
// Quote and backslash, every control, format, surrogate, private-use and unassigned character, and the line and
// paragraph separators, in the form of the CLI's escaping (docs/cli.md, Output): `\n`, `\"`, `\\`, `\u{1b}`.
const UNSAFE_CHARACTER = /["\\\p{C}\p{Zl}\p{Zp}]/gu;
const NAMED_ESCAPES = new Map([
  ["\n", "\\n"],
  ["\r", "\\r"],
  ["\t", "\\t"],
  ['"', '\\"'],
  ["\\", "\\\\"],
]);

/**
 * The findings in cargo-audit's report (`cargo-audit audit --json`).
 * @param {any} report
 * @returns {Findings}
 */
export function crateFindings(report) {
  requireAnswer(list(report?.settings?.ignore).length === 0, "an advisory is ignored by a configuration");
  requireAnswer(report?.lockfile?.["dependency-count"] > 0, "the lock lists no package");
  return {
    vulnerable: list(report?.vulnerabilities?.list).map((found) => crateLine("vulnerable", found)),
    warnings: Object.entries(record(report?.warnings)).flatMap(([kind, found]) =>
      list(found).map((warning) => crateLine(`warning ${shown(kind)}`, warning)),
    ),
  };
}

/** @param {string} label @param {any} found */
function crateLine(label, found) {
  return line(label, [found?.package?.name, found?.package?.version, found?.advisory?.id, found?.advisory?.title]);
}

/**
 * The findings in osv-scanner's report (`osv-scanner scan source --format json`); it has no warnings.
 * @param {any} report
 * @returns {Findings}
 */
export function npmFindings(report) {
  const packages = list(report?.results).flatMap((result) => list(result?.packages));
  return { vulnerable: packages.flatMap(npmLines), warnings: [] };
}

/** @param {any} found */
function npmLines(found) {
  return list(found?.vulnerabilities).map((advisory) =>
    line("vulnerable", [found?.package?.name, found?.package?.version, advisory?.id, advisory?.summary ?? ""]),
  );
}

/** @param {string} label @param {unknown[]} fields package, version, advisory, title */
function line(label, fields) {
  return [label, ...fields.map(shown)].join(" ");
}

/**
 * One field of a line: bare when it is a plain word, otherwise cut to a length, escaped and quoted, so that no text
 * of a lock or an advisory can end the line, start a field or reach the terminal as a control sequence.
 * @param {unknown} text
 */
export function shown(text) {
  requireAnswer(typeof text === "string", "a field of a finding is not text");
  const characters = Array.from(/** @type {string} */ (text));
  if (characters.length <= LONGEST_FIELD && PLAIN_FIELD.test(/** @type {string} */ (text))) {
    return /** @type {string} */ (text);
  }
  const cut = characters.length > LONGEST_FIELD ? "..." : "";
  return `"${escaped(characters.slice(0, LONGEST_FIELD).join(""))}"${cut}`;
}

/** @param {string} text */
function escaped(text) {
  return text.replace(UNSAFE_CHARACTER, escapeOf);
}

/** @param {string} character */
function escapeOf(character) {
  return NAMED_ESCAPES.get(character) ?? `\\u{${/** @type {number} */ (character.codePointAt(0)).toString(16)}}`;
}

/** @param {unknown} value */
function list(value) {
  requireAnswer(Array.isArray(value), "a list of the report is missing");
  return /** @type {any[]} */ (value);
}

/** @param {unknown} value */
function record(value) {
  const isRecord = typeof value === "object" && value !== null && !Array.isArray(value);
  requireAnswer(isRecord, "a part of the report is missing");
  return /** @type {Record<string, unknown>} */ (value);
}

/** @param {boolean} holds @param {string} problem */
function requireAnswer(holds, problem) {
  if (!holds) {
    throw new Error(`the report gives no answer: ${problem}`);
  }
}
