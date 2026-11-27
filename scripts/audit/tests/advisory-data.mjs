// Writes advisory data for the tests of scripts/audit.sh and scripts/update-advisories.sh, each advisory in both
// forms from one description, so they cannot disagree: the form the stand-in tools of standins/ scan (a line of
// advisories.txt or npm.txt) and the form the real data has, which describe-data.mjs dates (a RustSec Markdown file
// with a TOML head; an OSV record in osv-scanner/npm/all.zip).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { zipOf } from "./zip.mjs";

/**
 * @typedef {object} CrateAdvisory
 * @property {string} crate
 * @property {string} version the version it is found in
 * @property {string} id
 * @property {string} kind `vulnerable`, or a warning's kind
 * @property {string} title
 * @property {string} date the advisory's `date`, as its file writes it
 * @typedef {object} NpmAdvisory
 * @property {string} name the package
 * @property {string} version the version it is found in
 * @property {string} id
 * @property {string} summary
 * @property {string} modified the record's `modified`, as its file writes it
 */

/** @type {CrateAdvisory} The crates control's advisory (scripts/audit/controls/crates.lock). */
export const CRATES_CONTROL = {
  crate: "time",
  version: "0.1.43",
  id: "RUSTSEC-2020-0071",
  kind: "vulnerable",
  title: "Potential segfault in the time crate",
  date: "2020-11-18",
};

/** @type {NpmAdvisory} The npm control's advisory (scripts/audit/controls/npm.json). */
export const NPM_CONTROL = {
  name: "lodash",
  version: "4.17.20",
  id: "GHSA-35jh-r3h4-6jhm",
  summary: "Command Injection in lodash",
  modified: "2021-05-06T16:05:51Z",
};

/**
 * Writes the RustSec tree and the npm database into two new folders of the scratch folder and returns them.
 * @param {string} scratch
 * @param {{ crates: CrateAdvisory[], npm: NpmAdvisory[] }} advisories
 * @returns {{ rustsec: string, npm: string }}
 */
export function writeAdvisoryData(scratch, { crates, npm }) {
  const data = { rustsec: join(scratch, "rustsec"), npm: join(scratch, "npm") };
  writeRustsecTree(data.rustsec, crates);
  writeNpmDatabase(data.npm, npm);
  return data;
}

/** @param {string} tree @param {CrateAdvisory[]} advisories */
function writeRustsecTree(tree, advisories) {
  mkdirSync(join(tree, "rust"), { recursive: true });
  const lines = advisories.map(({ crate, version, id, kind, title }) => `${crate} ${version} ${id} ${kind} ${title}\n`);
  writeFileSync(join(tree, "advisories.txt"), lines.join(""));
  for (const { crate, id, title, date } of advisories) {
    mkdirSync(join(tree, "crates", crate), { recursive: true });
    const head = `[advisory]\nid = "${id}"\npackage = "${crate}"\ndate = "${date}"\n`;
    writeFileSync(join(tree, "crates", crate, `${id}.md`), `\`\`\`toml\n${head}\`\`\`\n\n# ${title}\n`);
  }
}

/** @param {string} database @param {NpmAdvisory[]} advisories */
function writeNpmDatabase(database, advisories) {
  mkdirSync(join(database, "osv-scanner", "npm"), { recursive: true });
  const lines = advisories.map(({ name, version, id, summary }) => `${name} ${version} ${id} ${summary}\n`);
  writeFileSync(join(database, "npm.txt"), lines.join(""));
  const records = advisories.map(({ id, summary, modified }) => ({
    name: `${id}.json`,
    content: JSON.stringify({ id, summary, modified }),
  }));
  writeFileSync(join(database, "osv-scanner", "npm", "all.zip"), zipOf(records));
}
