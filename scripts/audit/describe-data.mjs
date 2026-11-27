// Prints what advisory data holds: the newest advisory's own date and the number of records (scripts/audit.sh prints
// the date; scripts/update-advisories.sh the date and the number, before and after). The edge around
// advisory-dates.mjs: it reads the data, as the audit's tool reads it, and the clock.
// Usage: node describe-data.mjs crates <RustSec tree> | npm <osv-scanner database>
// Prints one line: `<newest day> <records>`, then `<left out> <name> <date>` when records had no usable date (the
// number of them, and the first one's file name and date, escaped).
// Exit: 0 described; 1 with one line on stderr when the data cannot be read or no record has a usable date.

import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { describeRecords, formatDescription, readGithubDate, readRustsecDate } from "./advisory-dates.mjs";
import { escapeField } from "./findings.mjs";
import { readFiles } from "./zip-files.mjs";

// The folders of the RustSec tree cargo-audit loads advisories from: for crates and for Rust itself.
const RUSTSEC_FOLDERS = ["crates", "rust"];
const NPM_ARCHIVE = join("osv-scanner", "npm", "all.zip");
const READERS = new Map([
  ["crates", readRustsecRecords],
  ["npm", readNpmRecords],
]);

try {
  const [ecosystem = "", data = ""] = process.argv.slice(2);
  const readRecords = READERS.get(ecosystem);
  if (!readRecords) {
    throw new Error("usage: node describe-data.mjs crates|npm <data>");
  }
  const today = new Date().toISOString().slice(0, 10);
  process.stdout.write(`${formatDescription(describeRecords(readRecords(data), today))}\n`);
} catch (error) {
  // A file system or parse error can quote a name or text of the data.
  process.stderr.write(`describe-data.mjs: ${escapeField(String(error instanceof Error ? error.message : error))}\n`);
  process.exitCode = 1;
}

/** One record per Markdown file under the tree's advisory folders. @param {string} tree */
function readRustsecRecords(tree) {
  return RUSTSEC_FOLDERS.flatMap((folder) =>
    readdirSync(join(tree, folder), { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
      .map((entry) => ({
        name: entry.name,
        date: readRustsecDate(readFileSync(join(entry.parentPath, entry.name), "utf8")),
      })),
  );
}

/** One record per file of the database's archive. @param {string} database */
function readNpmRecords(database) {
  return readFiles(readFileSync(join(database, NPM_ARCHIVE))).map(({ name, content }) => ({
    name,
    date: readGithubDate(content.toString("utf8")),
  }));
}
