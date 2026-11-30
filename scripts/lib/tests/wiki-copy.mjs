// A scratch copy of scripts/ with a wiki and the code places scripts/check-wiki.sh reads, for the tests of that check.
// The copy passes the check: its wiki holds a page for every page the copied code names. The check reads these files
// too, as code: a path under the wiki's pages is joined from PAGES here and in the tests, never written out whole,
// unless the page is in the repository.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

/** The folder of the wiki's pages, from the root. */
export const PAGES = ["wiki", "pages"].join("/");
/** The folders the check reads as code (CODE_PLACES of scripts/lib/wiki-findings.sh), without the file flake.nix. */
export const CODE_FOLDERS = ["scripts", "crates", "web/src", "web/stub", "web/tests", "web/scripts", "tests", "nix"];
/** The line of a page at which the body given to writePage starts. */
export const FIRST_BODY_LINE = 9;
// The places of the copy that hold code from the repository, which names real pages.
const COPIED_CODE_FOLDERS = ["scripts", "nix"];
const COPIED_CODE_FILE = "flake.nix";

/**
 * Makes the copy and returns its root: every code place is there, and the wiki passes the check.
 * @param {string} name what the copy is for, in its folder's name
 */
export function makeWikiCopy(name) {
  const root = copyScripts(name);
  for (const folder of CODE_FOLDERS) mkdirSync(join(root, folder), { recursive: true });
  writePage(root, "README.md");
  for (const page of pagesNamedInCode(root)) writePage(root, page);
  return root;
}

/**
 * Writes a page that passes the check unless its content breaks a rule, and a README.md into each folder above it
 * that lacks one.
 * @param {string} root the copy's root
 * @param {string} page its path under the wiki's pages
 * @param {{ covers?: string, body?: string[] }} [content] the value of `covers:` and the lines under the summary
 */
export function writePage(root, page, { covers = "[]", body = [] } = {}) {
  const front = `---\ncovers: ${covers}\nreviewed: 2026-01-01\n---\n`;
  mkdirSync(join(root, PAGES, dirname(page)), { recursive: true });
  writeFileSync(join(root, PAGES, page), `${front}# A page\n\nA page of the scratch wiki.\n\n${body.join("\n")}\n`);
  writeMissingReadmes(root, dirname(page));
}

/** @param {string} root @param {string} folder under the wiki's pages; `.` is the pages' own folder */
function writeMissingReadmes(root, folder) {
  if (!existsSync(join(root, PAGES, folder, "README.md"))) writePage(root, join(folder, "README.md"));
  if (folder !== ".") writeMissingReadmes(root, dirname(folder));
}

/**
 * The pages (paths under the wiki's pages) that the code copied from the repository names.
 * @param {string} root
 * @returns {Set<string>}
 */
function pagesNamedInCode(root) {
  const named = new RegExp(`${PAGES}/([\\w./-]*\\.md)`, "g");
  const copied = COPIED_CODE_FOLDERS.flatMap((folder) => filesUnder(join(root, folder)));
  const texts = [...copied, join(root, COPIED_CODE_FILE)].map((file) => readFileSync(file, "utf8"));
  return new Set(texts.flatMap((text) => [...text.matchAll(named)].map((match) => match[1])));
}

/** @param {string} folder @returns {string[]} every file under it */
function filesUnder(folder) {
  const entries = readdirSync(folder, { recursive: true, withFileTypes: true });
  return entries.filter((entry) => entry.isFile()).map((entry) => join(entry.parentPath, entry.name));
}

/**
 * Runs the copy's check-wiki.sh inside the shell and the budget the test already has.
 * @param {string} root
 */
export function runWikiCheck(root) {
  const environment = scriptEnvironment(root, { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1" });
  const run = spawnSync(join(root, "scripts", "check-wiki.sh"), { env: environment, encoding: "utf8" });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}
