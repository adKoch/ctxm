// The date the audit prints is the newest advisory's own: a record whose date cannot be one never becomes it unseen.
import assert from "node:assert/strict";
import { test } from "node:test";
import { describeRecords, formatDescription, readGithubDate, readRustsecDate } from "../advisory-dates.mjs";
import { RAW_CONTROL } from "./reports.mjs";

const TODAY = "2026-11-27";
const RECORDS = [
  { name: "RUSTSEC-2020-0071.md", date: "2020-11-18" },
  { name: "RUSTSEC-2026-0544.md", date: "2026-11-19" },
  { name: "RUSTSEC-2026-0386.md", date: "2026-10-30" },
];

/** A RustSec advisory file whose TOML head holds the lines. @param {string[]} lines */
function advisoryFile(...lines) {
  return `\`\`\`toml\n[advisory]\nid = "RUSTSEC-2026-0544"\n${lines.join("\n")}\n\`\`\`\n\n# Title\ndate = "2999-01-01"\n`;
}

test("catches: the printed date is not the newest advisory's (the first read, or the lock's day)", () => {
  assert.deepEqual(describeRecords(RECORDS, TODAY), { records: 3, newest: "2026-11-19", leftOut: [] });
  assert.equal(formatDescription(describeRecords(RECORDS, TODAY)), "2026-11-19 3");
});

test("catches: a record dated far in the future becomes the printed date, so stale data looks fresh", () => {
  const future = { name: "RUSTSEC-2999-0001.md", date: "2999-01-01" };
  const description = describeRecords([...RECORDS, future], TODAY);
  assert.equal(description.newest, "2026-11-19");
  assert.deepEqual(description.leftOut, [future]);
  assert.equal(formatDescription(description), "2026-11-19 4 1 RUSTSEC-2999-0001.md 2999-01-01");
});

test("catches: an advisory dated on its author's local day, a day ahead of UTC, is named as left out", () => {
  const records = [...RECORDS, { name: "ahead.md", date: "2026-11-28" }, { name: "later.md", date: "2026-11-29" }];
  const description = describeRecords(records, TODAY);
  assert.equal(description.newest, "2026-11-28");
  assert.deepEqual(description.leftOut, [{ name: "later.md", date: "2026-11-29" }]);
});

test("catches: a malformed date is compared as text and wins, or is dropped without a sign", () => {
  const malformed = ["9999", "2026-13-01", "2026-02-30", "2026-11-19 ", "26-11-19", "2026-11-19T25:00", "", 20261119];
  const odd = malformed.map((date, index) => ({ name: `odd-${index}.md`, date }));
  const description = describeRecords([...RECORDS, ...odd, { name: "undated.md", date: undefined }], TODAY);
  assert.equal(description.newest, "2026-11-19");
  assert.equal(description.records, 12);
  assert.deepEqual(
    description.leftOut.map((record) => record.name),
    [...odd.map((record) => record.name), "undated.md"],
  );
});

test("catches: a UTC time of a GitHub record is not read as its day", () => {
  const records = [
    { name: "GHSA-a.json", date: "2026-11-20T00:23:45Z" },
    { name: "GHSA-b.json", date: "2021-08-30T21:12:50.5Z" },
  ];
  assert.equal(describeRecords(records, TODAY).newest, "2026-11-20");
  assert.deepEqual(
    describeRecords([{ name: "GHSA-c.json", date: "2026-11-20T00:23:45+14:00" }], TODAY).leftOut.length,
    1,
  );
});

test("catches: data without one usable date is described as if it had an age", () => {
  const description = describeRecords([{ name: "a.md", date: "soon" }], TODAY);
  assert.equal(description.newest, undefined);
  assert.throws(() => formatDescription(description), /^Error: none of the 1 records has a usable date$/);
  assert.throws(() => formatDescription(describeRecords([], TODAY)), /none of the 0 records/);
});

test("catches: the name or date of a record left out reaches the terminal raw", () => {
  const hostile = { name: "a\u001b[2J.md", date: "2999\nadvisory data: crates 2999-01-01" };
  const line = formatDescription(describeRecords([...RECORDS, hostile], TODAY));
  assert.doesNotMatch(line, RAW_CONTROL);
  assert.equal(line, '2026-11-19 4 1 "a\\u{1b}[2J.md" "2999\\nadvisory data: crates 2999-01-01"');
  const undated = formatDescription(describeRecords([...RECORDS, { name: "b.md", date: undefined }], TODAY));
  assert.equal(undated, '2026-11-19 4 1 b.md ""');
});

test("catches: a RustSec date is read from the advisory's text, not from its TOML head", () => {
  assert.equal(readRustsecDate(advisoryFile('package = "libz-sys"', 'date = "2026-11-02"')), "2026-11-02");
  assert.equal(readRustsecDate(advisoryFile('date    = "2026-02-26"')), "2026-02-26");
  assert.equal(readRustsecDate(advisoryFile('date = "2026-10-30" ')), "2026-10-30");
  assert.equal(readRustsecDate(advisoryFile('package = "x"')), undefined);
  assert.equal(readRustsecDate('# No head\ndate = "2026-11-02"\n'), undefined);
  assert.equal(readRustsecDate(advisoryFile('withdrawn-date = "2026-11-02"')), undefined);
});

test("catches: a GitHub record that is not JSON, or has no modified time, stops the reading", () => {
  assert.equal(
    readGithubDate('{"id":"GHSA-a","modified":"2026-11-20T00:23:45Z","published":"2017-10-24T18:33:35Z"}'),
    "2026-11-20T00:23:45Z",
  );
  for (const text of ["", "null", "[]", '{"published":"2017-10-24T18:33:35Z"}', "{"]) {
    assert.equal(readGithubDate(text), undefined);
  }
});
