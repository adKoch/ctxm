// Finds the newest advisory's own date in advisory data: the date the audit and the refresh print for it. Pure: no
// file, no clock and no output; scripts/audit/describe-data.mjs is the edge around it.
// The dates are text of the advisories, which the locked hash covers, and still outside input: a record whose date
// is missing, malformed or later than a record can be dated is never taken as the newest. It is left out, counted
// and named, so stale data cannot look fresh unseen.

import { escapeField } from "./findings.mjs";

const DAY_OR_UTC_TIME = /^(\d{4}-\d{2}-\d{2})(?:T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z)?$/;
const TOML_HEAD = /^```toml\n([\s\S]*?)\n```/;
const TOML_DATE = /^date[ \t]*=[ \t]*"([^"\n]*)"[ \t]*$/m;
const DAY_MILLISECONDS = 24 * 60 * 60 * 1000;

/**
 * @typedef {{ name: string, date: unknown }} DatedRecord a record's file name and the date its text gives
 * @typedef {object} DataDescription
 * @property {number} records how many records the data holds
 * @property {string | undefined} newest the newest day (YYYY-MM-DD) a record is dated; none when no date is usable
 * @property {DatedRecord[]} leftOut the records whose date was not usable, by name
 */

/**
 * The date of a RustSec advisory: `date` in the TOML head of its Markdown file.
 * @param {string} markdown
 * @returns {string | undefined}
 */
export function readRustsecDate(markdown) {
  return markdown.match(TOML_HEAD)?.[1].match(TOML_DATE)?.[1];
}

/**
 * The date of a GitHub advisory: `modified` of its OSV record, the last time it changed.
 * @param {string} json
 * @returns {unknown}
 */
export function readGithubDate(json) {
  try {
    return JSON.parse(json)?.modified;
  } catch {
    return undefined;
  }
}

/**
 * Describes the records by their dates. A date is usable when it is a day, or a UTC time, of the calendar and not
 * after the day following `today`: an advisory's day is its author's local one, up to a day ahead of UTC.
 * @param {DatedRecord[]} records
 * @param {string} today the current day, UTC, as YYYY-MM-DD
 * @returns {DataDescription}
 */
export function describeRecords(records, today) {
  const latest = followingDay(today);
  const dayOf = (/** @type {DatedRecord} */ record) => usableDay(record.date, latest);
  const days = records.flatMap((record) => dayOf(record) ?? []);
  return {
    records: records.length,
    newest: days.sort().at(-1),
    leftOut: records.filter((record) => dayOf(record) === undefined).sort(byName),
  };
}

/** @param {unknown} date @param {string} latest the last day a record can be dated */
function usableDay(date, latest) {
  const day = typeof date === "string" ? date.match(DAY_OR_UTC_TIME)?.[1] : undefined;
  return day !== undefined && isCalendarDay(day) && day <= latest ? day : undefined;
}

/** @param {string} day YYYY-MM-DD */
function isCalendarDay(day) {
  const time = Date.parse(`${day}T00:00:00Z`);
  return !Number.isNaN(time) && new Date(time).toISOString().startsWith(day);
}

/** @param {string} day YYYY-MM-DD */
function followingDay(day) {
  return new Date(Date.parse(`${day}T00:00:00Z`) + DAY_MILLISECONDS).toISOString().slice(0, 10);
}

/** @param {DatedRecord} one @param {DatedRecord} other */
function byName(one, other) {
  return one.name < other.name ? -1 : Number(one.name > other.name);
}

/**
 * The line describe-data.mjs prints: `<newest day> <records>`, and when records were left out, `<how many> <the
 * first one's name> <its date>` after it, name and date escaped. Throws when no record has a usable date: data
 * without a date has no answer to how old it is.
 * @param {DataDescription} description
 */
export function formatDescription({ records, newest, leftOut }) {
  if (newest === undefined) {
    throw new Error(`none of the ${records} records has a usable date`);
  }
  const [first] = leftOut;
  const named = first ? ` ${leftOut.length} ${escapeField(first.name)} ${escapeField(shownDate(first.date))}` : "";
  return `${newest} ${records}${named}`;
}

/** @param {unknown} date */
function shownDate(date) {
  return typeof date === "string" ? date : "";
}
