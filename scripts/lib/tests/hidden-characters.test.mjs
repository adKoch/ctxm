// scripts/check-hidden-characters.sh in a scratch copy: a raw bidirectional or zero-width character in any checked
// folder is refused, naming the file and line and never printing it. The characters are made from their code points
// here, so this file holds none raw.
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const CHECKED_FOLDERS = ["scripts", "crates", "web/src", "tests"];
const HIDDEN_CODE_POINTS = [
  ...range(0x202a, 0x202e),
  ...range(0x2066, 0x2069),
  ...range(0x200b, 0x200f),
  0xfeff,
];
const BYTE_ORDER_MARK = String.fromCodePoint(0xfeff);

/** @param {number} from @param {number} to @returns {number[]} every code point from..to */
function range(from, to) {
  return Array.from({ length: to - from + 1 }, (_, index) => from + index);
}

/** A scratch copy holding every checked folder, as the repository does; returns its root. */
function makeCopy(name) {
  const root = copyScripts(name);
  for (const folder of CHECKED_FOLDERS) mkdirSync(join(root, folder), { recursive: true });
  return root;
}

function runCheck(root) {
  const environment = scriptEnvironment(root, { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1" });
  const run = spawnSync(join(root, "scripts", "check-hidden-characters.sh"), { env: environment, encoding: "utf8" });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

const REFUSAL = "error: a raw bidirectional or zero-width character is committed (file:line above); remove it, or write it as an escape\n";

// catches: a raw RLO or another hidden character committed unseen (1D committed one twice).
test("each listed character, in each checked folder, is refused with its file and line and not printed", () => {
  const root = makeCopy("hidden-each");
  for (const folder of CHECKED_FOLDERS) {
    const file = join(root, folder, "seed.txt");
    for (const codePoint of HIDDEN_CODE_POINTS) {
      writeFileSync(file, `first line\nsecond ${String.fromCodePoint(codePoint)} line\n`);
      const { status, stdout, stderr } = runCheck(root);
      const label = `U+${codePoint.toString(16)} in ${folder}`;
      assert.equal(status, 1, label);
      assert.equal(stdout, "", label);
      assert.equal(stderr, `${folder}/seed.txt:2\n${REFUSAL}`, label);
    }
    rmSync(file);
  }
});

// catches: a tree without a hidden character fails, or a BOM of the golden merge cases is refused.
test("a clean tree passes, and a byte order mark under tests/vectors is allowed", () => {
  const root = makeCopy("hidden-clean");
  mkdirSync(join(root, "tests", "vectors", "text"), { recursive: true });
  writeFileSync(join(root, "tests", "vectors", "text", "existing"), `${BYTE_ORDER_MARK}line\n`);
  writeFileSync(join(root, "crates", "plain.rs"), "fn main() {}\n");
  assert.deepEqual(runCheck(root), {
    status: 0,
    stdout: "no raw hidden character under scripts crates web/src tests\n",
    stderr: "",
  });
});

// catches: the vectors' allowance for a BOM widens to every folder or to every hidden character.
test("a byte order mark outside tests/vectors, and another hidden character inside it, are refused", () => {
  const root = makeCopy("hidden-allowance");
  mkdirSync(join(root, "tests", "vectors"), { recursive: true });
  writeFileSync(join(root, "tests", "other.txt"), `${BYTE_ORDER_MARK}line\n`);
  writeFileSync(join(root, "tests", "vectors", "bidi"), `a ${String.fromCodePoint(0x202e)}b\n`);
  assert.equal(runCheck(root).stderr, `tests/other.txt:1\ntests/vectors/bidi:1\n${REFUSAL}`);
});

// catches: a file grep could not read passes as clean (grep's error swallowed).
test("a folder that cannot be read fails the check instead of passing", () => {
  const root = makeCopy("hidden-unreadable");
  const folder = join(root, "crates", "locked");
  mkdirSync(folder);
  chmodSync(folder, 0o000);
  const { status, stdout, stderr } = runCheck(root);
  chmodSync(folder, 0o755);
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /^grep: .*locked.*\nerror: grep failed while reading scripts crates web\/src tests \(status 2; its message is above\)\n$/);
});

// catches: a checked folder that went missing leaves the check passing over nothing.
test("a missing checked folder is refused", () => {
  const root = makeCopy("hidden-missing");
  rmSync(join(root, "web", "src"), { recursive: true });
  assert.deepEqual(runCheck(root), {
    status: 1,
    stdout: "",
    stderr: "error: web/src is missing, so it cannot be checked; restore it or update this check\n",
  });
});
