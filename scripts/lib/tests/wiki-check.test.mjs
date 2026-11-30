// scripts/check-wiki.sh in a scratch copy (wiki-copy.mjs): what keeps the wiki true. A prose line over 120
// characters, a `covers:` entry that matches no file and a page named in the code that is not there are each named,
// with the page or the file and its line; what follows the rules passes.
import assert from "node:assert/strict";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { CODE_FOLDERS, FIRST_BODY_LINE, makeWikiCopy, PAGES, runWikiCheck, writePage } from "./wiki-copy.mjs";

const PASSED = { status: 0, stdout: "wiki: ok\n", stderr: "" };
const TOO_LONG = "(max 120); wrap it, and give a code span too long for any line a line of its own";
const MATCHES_NO_FILE = "matches no file; name the path the page describes now, or take it out";
const NOT_THERE = "which is not there; name the page that holds it now";

/** @param {number} length @returns {string} words of two letters, that many characters in all */
function prose(length) {
  return `${"ab ".repeat(length).slice(0, length - 1)}b`;
}

/** @param {string[]} findings what the check names, in its order @returns what a run that found them gives */
function failedWith(findings) {
  const stdout = findings.map((finding) => `wiki: ${finding}\n`).join("");
  return { status: 1, stdout, stderr: `error: ${findings.length} wiki problem(s)\n` };
}

// catches: a line that no longer fits a 120-column view lands unseen; a line after a code block, or in a list, is
// taken for part of what is not prose.
test("a prose line over 120 characters is named with its page and line", () => {
  const root = makeWikiCopy("wiki-long-lines");
  const span = `\`${"c".repeat(60)}\``;
  const body = [prose(121), "", `- ${prose(119)}`, "```", "~~~", prose(121), "```", prose(121), `${span} ${prose(70)}`];
  writePage(root, "lines/long.md", { body });
  const place = (/** @type {number} */ index) => `${PAGES}/lines/long.md:${FIRST_BODY_LINE + index}`;
  const long = [0, 2, 7, 8].map((index) => `${place(index)}: ${body[index].length} characters ${TOO_LONG}`);
  assert.deepEqual(runWikiCheck(root), failedWith(long));
});

// catches: bytes counted for characters; a table, a heading, a code block or the front matter judged as prose; a
// command in a code span, which no wrap can shorten, refused.
test("a line of 120 characters, a line that is not prose and a line that cannot be wrapped pass", () => {
  const root = makeWikiCopy("wiki-allowed-lines");
  const accented = String.fromCodePoint(0xe9).repeat(60);
  const command = `  \`${"c ".repeat(70)}c\`;`;
  const notProse = [`| ${prose(130)} |`, "", `## ${prose(130)}`, "", "~~~", prose(130), "~~~"];
  const body = [prose(120), `${accented} ${accented.slice(1)}`, "", ...notProse, command, `- <${"u".repeat(130)}>`];
  writePage(root, "lines/allowed.md", { covers: `[${Array(12).fill("flake.nix").join(", ")}]`, body });
  assert.deepEqual(runWikiCheck(root), PASSED);
});

// catches: a page goes on naming a file that was moved or deleted (W3 found a deleted `pinned.rs` only by a one-off
// lookup); an entry that leaves the checkout passes on a file outside it.
test("a covers: entry that matches no file is named, and one that matches a file passes", () => {
  const root = makeWikiCopy("wiki-stale-covers");
  mkdirSync(join(root, "crates", "deep", "in"), { recursive: true });
  for (const file of ["crates/there.rs", "crates/deep/in/leaf.rs", ".hidden"]) writeFileSync(join(root, file), "");
  const matching = ["crates/there.rs", "crates/*.rs", "crates/deep/**", "crates/**/leaf.rs", ".hidden", "scripts/**"];
  const stale = ["crates/gone.rs", "crates/*.toml", "crates/none/**", "crates/**/none.rs", "../repo/crates/there.rs"];
  writePage(root, "covers/stale.md", { covers: `[${[...matching, ...stale].join(", ")}]` });
  const named = stale.map((entry) => `${PAGES}/covers/stale.md: covers: ${entry} ${MATCHES_NO_FILE}`);
  assert.deepEqual(runWikiCheck(root), failedWith(named));
});

// catches: a `covers:` written as a list over several lines is read as holding no entry, and passes unchecked.
test("a covers: that is not a list on one line is named", () => {
  const root = makeWikiCopy("wiki-unread-covers");
  writePage(root, "covers/unread.md", { covers: "\n  - crates/gone.rs" });
  const unread = "covers: is not a list on one line, so its paths are not checked; write it as covers: [a, b]";
  assert.deepEqual(runWikiCheck(root), failedWith([`${PAGES}/covers/unread.md: ${unread}`]));
});

// catches: a comment goes on naming a page that was moved, split or removed (web/src/lib/graph/drawing.ts named the
// web UI's contract page long after it had moved); a full stop, a glob or a placeholder after a path is read as
// part of it, and a page that is there is refused.
test("a page named in the code that is not there is named with its file and line", () => {
  const root = makeWikiCopy("wiki-missing-page");
  writePage(root, "there/page.md");
  const there = [`${PAGES}/there/page.md.`, `${PAGES}/there/`, `${PAGES}/there/*.md`, `${PAGES}/there/<name>.md`];
  const gone = [`${PAGES}/gone/page.md`, `${PAGES}/gone/*`, `${PAGES}/../pages/there/page.md`];
  const lines = [`// ${there.join(" and ")}`, `// ${gone[0]}. Then ${gone[1]}.md and ${gone[2]}`];
  writeFileSync(join(root, "crates", "seed.rs"), `${lines.join("\n")}\n`);
  const named = gone.map((path) => `crates/seed.rs:2: names ${path}, ${NOT_THERE}`);
  assert.deepEqual(runWikiCheck(root), failedWith(named.sort()));
});

// catches: a place that holds code is not searched, so a stale path there is never found.
test("a missing page named in each place that holds code is named", () => {
  const root = makeWikiCopy("wiki-each-code-place");
  const files = [...CODE_FOLDERS.map((folder) => `${folder}/seed.txt`), "flake.nix"];
  for (const file of files) writeFileSync(join(root, file), `# see ${PAGES}/gone.md\n`);
  const named = files.map((file) => `${file}:1: names ${PAGES}/gone.md, ${NOT_THERE}`);
  assert.deepEqual(runWikiCheck(root), failedWith(named.sort()));
});

// catches: a place that holds code went missing, and the check passes over nothing.
test("a place that holds code and is missing fails the check instead of passing", () => {
  const root = makeWikiCopy("wiki-missing-code-place");
  rmSync(join(root, "web", "stub"), { recursive: true });
  const unread = "error: the wiki check could not read every file (list_missing_pages; its message is above)\n";
  const stderr = `grep: web/stub: No such file or directory\n${unread}`;
  assert.deepEqual(runWikiCheck(root), { status: 1, stdout: "", stderr });
});
