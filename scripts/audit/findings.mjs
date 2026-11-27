// Reads the JSON report of an audit tool into findings, each a line safe to print (scripts/audit.sh). Pure: no file
// and no output; scripts/audit/answer.mjs decides the answer from them and report.mjs is the edge around both.
// A report that does not answer (an unexpected shape, a setting that hides advisories, a lock without packages)
// throws: the audit treats no answer as a failure, never as "nothing found".
// Every text of a lock or an advisory goes through `escapeField`, here and nowhere else.

/**
 * @typedef {{ vulnerable: string[], warnings: string[] }} Findings
 * `vulnerable` fails the audit; `warnings` are advisories that name no vulnerability (unsound, unmaintained).
 */

/** The most characters of a field that are printed; the rest is cut. */
export const LONGEST_FIELD = 200;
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
  requireNothingHidden(report?.settings);
  requireAnswer(isCount(report?.lockfile?.["dependency-count"]), "the lock lists no package");
  return {
    vulnerable: requireList(report?.vulnerabilities?.list).map((found) => formatCrateLine("vulnerable", found)),
    warnings: Object.entries(requireRecord(report?.warnings)).flatMap(([kind, found]) =>
      requireList(found).map((warning) => formatCrateLine(`warning ${escapeField(kind)}`, warning)),
    ),
  };
}

// cargo-audit leaves out what an ignore, a severity threshold or a target filter of a configuration hides, and says
// so only in these settings.
/** @param {unknown} settings */
function requireNothingHidden(settings) {
  const chosen = requireRecord(settings);
  requireAnswer(requireList(chosen.ignore).length === 0, "an advisory is ignored by a configuration");
  requireAnswer(chosen.severity === null, "a configuration sets a severity threshold");
  requireAnswer(requireList(chosen.target_arch).length === 0, "a configuration filters by target architecture");
  requireAnswer(requireList(chosen.target_os).length === 0, "a configuration filters by target system");
}

/** @param {string} label @param {any} found */
function formatCrateLine(label, found) {
  const { package: crate, advisory } = found ?? {};
  return formatLine(label, [crate?.name, crate?.version, advisory?.id, advisory?.title]);
}

/**
 * The findings in osv-scanner's report (`osv-scanner scan source --format json`); it has no warnings.
 * @param {any} report
 * @returns {Findings}
 */
export function npmFindings(report) {
  const packages = requireList(report?.results).flatMap((result) => requireList(result?.packages));
  return { vulnerable: packages.flatMap(formatNpmLines), warnings: [] };
}

/** @param {any} found */
function formatNpmLines(found) {
  return requireList(found?.vulnerabilities).map((advisory) =>
    formatLine("vulnerable", [found?.package?.name, found?.package?.version, advisory?.id, advisory?.summary ?? ""]),
  );
}

/** @param {string} label @param {unknown[]} fields package, version, advisory, title */
function formatLine(label, fields) {
  return [label, ...fields.map(escapeField)].join(" ");
}

/**
 * One field of a line: bare when it is a plain word, otherwise cut to a length, escaped and quoted, so that no text
 * of a lock or an advisory can end the line, start a field or reach the terminal as a control sequence.
 * @param {unknown} text
 */
export function escapeField(text) {
  requireAnswer(typeof text === "string", "a field of a finding is not text");
  if (isPlainField(text)) {
    return /** @type {string} */ (text);
  }
  const characters = Array.from(/** @type {string} */ (text));
  const cut = characters.length > LONGEST_FIELD ? "..." : "";
  return `"${escapeUnsafeCharacters(characters.slice(0, LONGEST_FIELD).join(""))}"${cut}`;
}

/**
 * Whether `escapeField` prints the text as it is: a plain word that is not cut. Only such a text can be compared
 * with a printed field (scripts/audit/accepted.mjs).
 * @param {unknown} text
 */
export function isPlainField(text) {
  return typeof text === "string" && PLAIN_FIELD.test(text) && Array.from(text).length <= LONGEST_FIELD;
}

/** @param {string} text */
function escapeUnsafeCharacters(text) {
  return text.replace(UNSAFE_CHARACTER, escapeCharacter);
}

/** @param {string} character */
function escapeCharacter(character) {
  return NAMED_ESCAPES.get(character) ?? `\\u{${/** @type {number} */ (character.codePointAt(0)).toString(16)}}`;
}

/** @param {unknown} value */
function isCount(value) {
  return Number.isSafeInteger(value) && /** @type {number} */ (value) > 0;
}

/** @param {unknown} value */
function requireList(value) {
  requireAnswer(Array.isArray(value), "a list of the report is missing");
  return /** @type {any[]} */ (value);
}

/** @param {unknown} value */
function requireRecord(value) {
  const isRecord = typeof value === "object" && value !== null && !Array.isArray(value);
  requireAnswer(isRecord, "a part of the report is missing");
  return /** @type {Record<string, unknown>} */ (value);
}

/**
 * Throws the audit's "no answer" unless the condition holds.
 * @param {boolean} holds
 * @param {string} problem
 */
export function requireAnswer(holds, problem) {
  if (!holds) {
    throw new Error(`the report gives no answer: ${problem}`);
  }
}
