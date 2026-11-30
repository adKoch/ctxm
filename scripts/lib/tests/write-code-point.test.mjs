// scripts/write-code-point.sh in a scratch copy: the character lands at the start of the line, a bidirectional one is
// then found by scripts/check-hidden-characters.sh, and every outside input that must be refused is, with its one
// whole `error:` line, escaped, and nothing written. The characters are made from code points here, so this file
// holds none raw.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import * as fs from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const CHECKED_FOLDERS = "scripts crates web/src web/stub web/tests web/scripts tests nix wiki docs agents records";
const CONTENT = "first\nsecond\nthird";
const RIGHT_TO_LEFT_OVERRIDE = String.fromCodePoint(0x202e);
/** A newline, an escape sequence and a bidirectional control, then a line that would pass for a second refusal. */
const HOSTILE = `1\n${String.fromCodePoint(0x1b)}[31m${RIGHT_TO_LEFT_OVERRIDE}error: done`;
const HOSTILE_ESCAPED = "$'1\\n\\E[31m\\342\\200\\256error: done'";
const INSIDE_A_BUDGET = { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1" };
/** An agent's shell is in a UTF-8 locale, where bash's `%q` alone prints a bidirectional control raw. */
const UTF8_LOCALE = { LC_ALL: "C.UTF-8" };

/**
 * A scratch copy holding every checked place and `docs/page.txt`, beside which sit `outside.txt` and the run's home.
 * @param {string} name
 * @returns {string} the copy's root
 */
function makeRoot(name) {
  const root = copyScripts(name);
  for (const folder of CHECKED_FOLDERS.split(" ")) fs.mkdirSync(join(root, folder), { recursive: true });
  fs.writeFileSync(join(root, "flake.nix"), "{ }\n");
  fs.writeFileSync(join(root, "docs", "page.txt"), CONTENT);
  fs.writeFileSync(join(root, "..", "outside.txt"), CONTENT);
  scriptEnvironment(root);
  return root;
}

/** @param {string} root @param {string[]} args write-code-point.sh inside a caller's budget, as an agent's run */
function write(root, args) {
  return spawnScript(root, ["write-code-point.sh", ...args], { ...INSIDE_A_BUDGET, ...UTF8_LOCALE });
}

/** @param {string} root @param {string[]} args write-code-point.sh taking its own budget, which runs it again */
function writeInOwnBudget(root, args) {
  return spawnScript(root, ["write-code-point.sh", ...args], { CTXM_DEVSHELL: "1", ...UTF8_LOCALE });
}

/**
 * @param {string} root
 * @param {string[]} command a script of the copy, then its arguments
 * @param {Record<string, string>} more the variables the run adds
 */
function spawnScript(root, [script, ...args], more) {
  const done = spawnSync(join(root, "scripts", script), args, { env: scriptEnvironment(root, more), encoding: "utf8" });
  return { status: done.status, stdout: done.stdout, stderr: done.stderr };
}

/** @param {string} root @returns {string[]} every entry of the scratch folder with what a write would change */
function snapshot(root) {
  const scratch = join(root, "..");
  const entries = fs.readdirSync(scratch, { recursive: true }).map(String).sort();
  return entries.map((path) => {
    const entry = fs.lstatSync(join(scratch, path));
    return `${JSON.stringify(path)} ${entry.ino} ${entry.mode} ${entry.size} ${entry.mtimeMs}`;
  });
}

/**
 * A refusal: exit 1, the one whole `error:` line and no output, with the scratch folder as it was.
 * @param {string} name
 * @param {(root: string) => string[]} makeArgs the arguments, and what the case adds to the copy
 * @param {(root: string) => string} line the refusal, without its newline
 */
function refusal(name, makeArgs, line) {
  test(`catches: ${name} is written, or is refused without its one escaped error line`, () => {
    const root = makeRoot("write-code-point");
    const args = makeArgs(root);
    const before = snapshot(root);
    assert.deepEqual(write(root, args), { status: 1, stdout: "", stderr: `${line(root)}\n` });
    assert.deepEqual(snapshot(root), before);
    assert.equal(fs.readFileSync(join(root, "docs", "page.txt"), "utf8"), CONTENT);
    assert.equal(fs.readFileSync(join(root, "..", "outside.txt"), "utf8"), CONTENT);
  });
}

/** @param {string} path @returns {() => string[]} the path, at line 1, with `A` */
const atPath = (path) => () => [path, "1", "41"];
/** @param {string} line @returns {() => string[]} that line of `docs/page.txt`, with `A` */
const atLine = (line) => () => ["docs/page.txt", line, "41"];
/** @param {string} codePoint @returns {() => string[]} line 1 of `docs/page.txt`, with that code point */
const withCodePoint = (codePoint) => () => ["docs/page.txt", "1", codePoint];

/**
 * @param {string} name under docs/ @param {string} content @param {number} mode
 * @returns {(root: string) => string[]} the arguments that write `A` at its line 1
 */
function withFile(name, content, mode) {
  return (root) => {
    fs.writeFileSync(join(root, "docs", name), content);
    fs.chmodSync(join(root, "docs", name), mode);
    return [`docs/${name}`, "1", "41"];
  };
}

/** @param {string} link under docs/ @param {string} target from the copy's root @param {string} path the path given */
function withLink(link, target, path) {
  return (/** @type {string} */ root) => {
    fs.symlinkSync(join(root, target), join(root, "docs", link));
    return [path, "1", "41"];
  };
}

const CLIMBS = "holds a '..'; give the path from the repository's root";
const NOT_RELATIVE = "is not a path from the repository's root; give a relative one";
const NOT_INSIDE = "is not a file inside the checkout; links may not leave it";
const CONTROL = "holds a control character; give a path without one";
const NO_LINE = "is not a line number from 1; give a whole number";
const NO_HEX = "is not 1 to 6 hex digits; write it as 202E or U+202E";
const NO_SCALAR = "is no Unicode scalar value (a surrogate, or above U+10FFFF); give another";
const EMPTY = "the file is empty, so it has no line to write before; give a file with a line";
const UNREADABLE = "the file cannot be read; make it readable first, or write another";
const READ_ONLY = "the file is read-only; make it writable first, or write another";
const USAGE = "usage: scripts/write-code-point.sh <file> <line> <code point>; 2 arguments given";

/** @type {[string, (root: string) => string[], string][]} the case, its arguments, its line after `error: ` */
const REFUSALS = [
  ["a path outside the checkout", atPath("../outside.txt"), `../outside.txt ${CLIMBS}`],
  ["a '..' in the checkout", atPath("docs/../docs/page.txt"), `docs/../docs/page.txt ${CLIMBS}`],
  ["an absolute path", atPath("/etc/hostname"), `/etc/hostname ${NOT_RELATIVE}`],
  ["an empty path", atPath(""), `'' ${NOT_RELATIVE}`],
  ["a folder", atPath("docs"), `docs ${NOT_INSIDE}`],
  ["a missing file", atPath("docs/none.txt"), "docs/none.txt is no file of the checkout; give an existing one"],
  ["a link out of the checkout", withLink("out.txt", "../outside.txt", "docs/out.txt"), `docs/out.txt ${NOT_INSIDE}`],
  ["a linked folder out of it", withLink("up", "..", "docs/up/outside.txt"), `docs/up/outside.txt ${NOT_INSIDE}`],
  ["a path holding hidden characters", atPath(`docs/${HOSTILE}`), `$'docs/${HOSTILE_ESCAPED.slice(2)} ${CONTROL}`],
  ["a surrogate", withCodePoint("D800"), `U+D800 ${NO_SCALAR}`],
  ["a code point above U+10FFFF", withCodePoint("110000"), `U+110000 ${NO_SCALAR}`],
  ["a code point that is no number", withCodePoint("$(id)"), `the code point \\$\\(id\\) ${NO_HEX}`],
  ["a code point holding hidden characters", withCodePoint(HOSTILE), `the code point ${HOSTILE_ESCAPED} ${NO_HEX}`],
  ["a line past the end", atLine("4"), "line 4 is past the end: the file has 3; give a line from 1 to 3"],
  ["line 0", atLine("0"), `the line 0 ${NO_LINE}`],
  ["a line that is no number", atLine("1;id"), `the line 1\\;id ${NO_LINE}`],
  ["a line holding hidden characters", atLine(HOSTILE), `the line ${HOSTILE_ESCAPED} ${NO_LINE}`],
  ["an empty file", withFile("empty.txt", "", 0o644), EMPTY],
  ["an unreadable file", withFile("locked.txt", CONTENT, 0o000), UNREADABLE],
  ["a read-only file", withFile("kept.txt", CONTENT, 0o444), READ_ONLY],
  ["a missing argument", () => ["docs/page.txt", "1"], USAGE],
];
for (const [name, makeArgs, line] of REFUSALS) refusal(name, makeArgs, () => `error: ${line}`);
refusal(
  "an absolute path to a file of the checkout",
  (root) => [join(root, "docs", "page.txt"), "1", "41"],
  (root) => `error: ${join(root, "docs", "page.txt")} ${NOT_RELATIVE}`,
);
refusal(
  "a path ending in a newline, which the shell would read as the file without it",
  withFile("page.txt\n", CONTENT, 0o644),
  () => `error: $'docs/page.txt\\n' ${CONTROL}`,
);

test("catches: a bidirectional character is written wrong or leaves a file beside it, or the check misses it", () => {
  const root = makeRoot("write-code-point-bidi");
  assert.deepEqual(write(root, ["docs/page.txt", "2", "202E"]), { status: 0, stdout: "", stderr: "" });
  assert.equal(
    fs.readFileSync(join(root, "docs", "page.txt"), "utf8"),
    `first\n${RIGHT_TO_LEFT_OVERRIDE}second\nthird`,
  );
  assert.deepEqual(fs.readdirSync(join(root, "docs")), ["page.txt"]);
  const check = spawnScript(root, ["check-hidden-characters.sh"], INSIDE_A_BUDGET);
  assert.equal(check.status, 1);
  assert.match(check.stderr, /docs\/page\.txt:2/);
});

test("catches: a character of four bytes, or one on a last line without a newline, is written wrong", () => {
  const root = makeRoot("write-code-point-last");
  assert.equal(write(root, ["docs/page.txt", "3", "U+1f600"]).status, 0);
  const grinningFace = String.fromCodePoint(0x1f600);
  assert.equal(fs.readFileSync(join(root, "docs", "page.txt"), "utf8"), `first\nsecond\n${grinningFace}third`);
});

test("catches: an executable file loses its mode when it is written", () => {
  const root = makeRoot("write-code-point-mode");
  assert.equal(write(root, withFile("run.sh", CONTENT, 0o755)(root)).status, 0);
  assert.equal(fs.lstatSync(join(root, "docs", "run.sh")).mode & 0o777, 0o755);
});

test("catches: a path holding a space, a quote, a glob or $(...) is split, expanded or run as shell text", () => {
  const root = makeRoot("write-code-point-shell-text");
  for (const name of ["a b.txt", "$(id) 'x'.txt", "*.txt"]) {
    fs.writeFileSync(join(root, "docs", name), CONTENT);
    assert.equal(writeInOwnBudget(root, [`docs/${name}`, "1", "41"]).status, 0);
    assert.equal(fs.readFileSync(join(root, "docs", name), "utf8"), `A${CONTENT}`);
  }
  assert.equal(fs.readFileSync(join(root, "docs", "page.txt"), "utf8"), CONTENT);
});
