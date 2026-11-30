// scripts/write-code-point.sh in a scratch copy: the character lands at the start of the line, a bidirectional one is
// then found by scripts/check-hidden-characters.sh, and every outside input that must be refused is, with one `error:`
// line and nothing written. The characters are made from code points here, so this file holds none raw.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const CHECKED_FOLDERS = [
  "scripts",
  "crates",
  "web/src",
  "web/stub",
  "web/tests",
  "web/scripts",
  "tests",
  "nix",
  "wiki",
  "docs",
  "agents",
  "records",
];
const CONTENT = "first\nsecond\nthird";
const RIGHT_TO_LEFT_OVERRIDE = String.fromCodePoint(0x202e);
const GRINNING_FACE = String.fromCodePoint(0x1f600);

/**
 * A scratch copy holding every checked place and `docs/page.txt`, beside which sit `outside.txt` and the run's home.
 * @param {string} name
 * @returns {string} the copy's root
 */
function makeRoot(name) {
  const root = copyScripts(name);
  for (const folder of CHECKED_FOLDERS) mkdirSync(join(root, folder), { recursive: true });
  writeFileSync(join(root, "flake.nix"), "{ }\n");
  writeFileSync(join(root, "docs", "page.txt"), CONTENT);
  writeFileSync(join(root, "..", "outside.txt"), CONTENT);
  scriptEnvironment(root);
  return root;
}

/**
 * @param {string} root
 * @param {string} script a script of the copy
 * @param {string[]} args
 * @param {boolean} [budgeted] the script starts its own budget, as a caller's run does
 */
function run(root, script, args, budgeted = false) {
  /** @type {Record<string, string>} */
  const more = budgeted ? { CTXM_DEVSHELL: "1" } : { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1" };
  const done = spawnSync(join(root, "scripts", script), args, {
    env: scriptEnvironment(root, more),
    encoding: "utf8",
  });
  return { status: done.status, stdout: done.stdout, stderr: done.stderr };
}

/** @param {string} root @returns {string[]} every path of the scratch folder, the copy and what lies beside it */
function listEverything(root) {
  return readdirSync(join(root, ".."), { recursive: true }).map(String).sort();
}

/**
 * A refusal: exit 1, one `error:` line and no output, with the copy and the file outside as they were.
 * @param {string} name
 * @param {(root: string) => string[]} makeArgs the arguments, and what the case adds to the copy
 * @param {RegExp} line
 */
function refusal(name, makeArgs, line) {
  test(`catches: ${name} is written, or is refused without its one error line`, () => {
    const root = makeRoot("write-code-point");
    const args = makeArgs(root);
    const before = listEverything(root);
    const done = run(root, "write-code-point.sh", args);
    assert.equal(done.status, 1);
    assert.match(done.stderr, line);
    assert.equal(done.stderr.trimEnd().split("\n").length, 1);
    assert.equal(done.stdout, "");
    assert.deepEqual(listEverything(root), before);
    assert.equal(readFileSync(join(root, "docs", "page.txt"), "utf8"), CONTENT);
    assert.equal(readFileSync(join(root, "..", "outside.txt"), "utf8"), CONTENT);
  });
}

/** @param {string[]} args @returns {() => string[]} */
const given = (args) => () => args;

refusal("a path outside the checkout", given(["../outside.txt", "1", "41"]), /^error: .*'\.\.'/);
refusal("a path with a '..' inside the checkout", given(["docs/../docs/page.txt", "1", "41"]), /^error: .*'\.\.'/);
refusal("an absolute path", given(["/etc/hostname", "1", "41"]), /^error: .*not a path from the/);
refusal(
  "an absolute path to a file of the checkout",
  (root) => [join(root, "docs", "page.txt"), "1", "41"],
  /^error: .*not a path/,
);
refusal("an empty path", given(["", "1", "41"]), /^error: .*not a path/);
refusal("a folder", given(["docs", "1", "41"]), /^error: .*not a file inside the checkout/);
refusal("a missing file", given(["docs/none.txt", "1", "41"]), /^error: .*no file of the checkout/);
refusal(
  "a symlink out of the checkout",
  (root) => {
    symlinkSync(join(root, "..", "outside.txt"), join(root, "docs", "link.txt"));
    return ["docs/link.txt", "1", "41"];
  },
  /^error: .*links may not leave it/,
);
refusal(
  "a symlinked folder out of the checkout",
  (root) => {
    symlinkSync(join(root, ".."), join(root, "docs", "up"));
    return ["docs/up/outside.txt", "1", "41"];
  },
  /^error: .*links may not leave it/,
);
refusal("a surrogate", given(["docs/page.txt", "1", "D800"]), /^error: U\+D800 is no Unicode scalar value/);
refusal("a code point above U+10FFFF", given(["docs/page.txt", "1", "110000"]), /^error: U\+110000 is no Unicode/);
refusal("a code point that is no number", given(["docs/page.txt", "1", "$(id)"]), /^error: the code point/);
refusal("a line past the end", given(["docs/page.txt", "4", "41"]), /^error: line 4 is past the end/);
refusal("line 0", given(["docs/page.txt", "0", "41"]), /^error: the line '0' is not a line number/);
refusal("a line that is no number", given(["docs/page.txt", "1;id", "41"]), /^error: the line/);
refusal("a missing argument", given(["docs/page.txt", "1"]), /^error: usage:/);

test("catches: a bidirectional character is written wrong, or the hidden-character check misses it", () => {
  const root = makeRoot("write-code-point-bidi");
  const done = run(root, "write-code-point.sh", ["docs/page.txt", "2", "202E"]);
  assert.equal(done.status, 0);
  assert.equal(readFileSync(join(root, "docs", "page.txt"), "utf8"), `first\n${RIGHT_TO_LEFT_OVERRIDE}second\nthird`);
  const check = run(root, "check-hidden-characters.sh", []);
  assert.equal(check.status, 1);
  assert.match(check.stderr, /docs\/page\.txt:2/);
});

test("catches: a character of four bytes, or one on a last line without a newline, is written wrong", () => {
  const root = makeRoot("write-code-point-last");
  assert.equal(run(root, "write-code-point.sh", ["docs/page.txt", "3", "U+1f600"]).status, 0);
  assert.equal(readFileSync(join(root, "docs", "page.txt"), "utf8"), `first\nsecond\n${GRINNING_FACE}third`);
});

test("catches: a path holding '=' or starting with '-' is taken for an assignment or an option", () => {
  const root = makeRoot("write-code-point-equals");
  for (const name of ["a=b.txt", "-n.txt", "$(id) 'x'.txt"]) {
    writeFileSync(join(root, "docs", name), CONTENT);
    assert.equal(run(root, "write-code-point.sh", [`docs/${name}`, "1", "41"], true).status, 0);
    assert.equal(readFileSync(join(root, "docs", name), "utf8"), `A${CONTENT}`);
  }
  assert.equal(readFileSync(join(root, "docs", "page.txt"), "utf8"), CONTENT);
});
