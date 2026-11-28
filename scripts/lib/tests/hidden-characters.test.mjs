// scripts/check-hidden-characters.sh in a scratch copy: a raw bidirectional or zero-width character in any checked
// place is refused, naming the file and line and never printing it. The characters are made from their code points
// here, so this file holds none raw.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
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
const CHECKED_FILE = "flake.nix";
const PLACES_LINE =
  "scripts crates web/src web/stub web/tests web/scripts tests nix flake.nix wiki docs agents records" +
  " web/*.ts web/*.json web/index.html Cargo.toml";
const HIDDEN_CODE_POINTS = [...range(0x202a, 0x202e), ...range(0x2066, 0x2069), ...range(0x200b, 0x200f), 0xfeff];
const BYTE_ORDER_MARK = String.fromCodePoint(0xfeff);
const REFUSAL =
  "error: a raw bidirectional or zero-width character is in a checked file (file:line above); remove it, or write it" +
  " as an escape\n";

/** @param {number} from @param {number} to @returns {number[]} every code point from..to */
function range(from, to) {
  return Array.from({ length: to - from + 1 }, (_, index) => from + index);
}

/**
 * A scratch copy holding every checked place, as the repository does; returns its root.
 * @param {string} name
 */
function makeCopy(name) {
  const root = copyScripts(name);
  for (const folder of CHECKED_FOLDERS) mkdirSync(join(root, folder), { recursive: true });
  writeFileSync(join(root, CHECKED_FILE), "{ }\n");
  return root;
}

/** @param {string} root */
function runCheck(root) {
  const environment = scriptEnvironment(root, { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1" });
  const run = spawnSync(join(root, "scripts", "check-hidden-characters.sh"), { env: environment, encoding: "utf8" });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/** Every file a seed goes into: one new file per checked folder, the checked file and the files beside the folders. */
function seedFiles() {
  const beside = ["web/seed.config.ts", "web/package.json", "web/index.html", "Cargo.toml"];
  return [...CHECKED_FOLDERS.map((folder) => `${folder}/seed.txt`), CHECKED_FILE, ...beside];
}

/**
 * Writes the character into the file's second line, runs the check and asserts it names that line alone.
 * @param {string} root
 * @param {string} file
 * @param {number} codePoint
 */
function assertRefused(root, file, codePoint) {
  writeFileSync(join(root, file), `first line\nsecond ${String.fromCodePoint(codePoint)} line\n`);
  const label = `U+${codePoint.toString(16)} in ${file}`;
  assert.deepEqual(runCheck(root), { status: 1, stdout: "", stderr: `${file}:2\n${REFUSAL}` }, label);
}

// catches: a raw RLO or another hidden character committed unseen (1D committed one twice).
test("each listed character is refused with its file and line and not printed", () => {
  const root = makeCopy("hidden-each-character");
  for (const codePoint of HIDDEN_CODE_POINTS) assertRefused(root, "crates/seed.txt", codePoint);
});

// catches: a place the check claims is not searched (a raw BOM and a raw RLO sat in web/stub/ and wiki/ unchecked;
// raw RLOs and zero-width spaces sat in the archive agents/tester/, in runnable .mjs and .sh files).
test("a hidden character in each checked place is refused with its file and line", () => {
  const root = makeCopy("hidden-each-place");
  for (const file of seedFiles()) {
    assertRefused(root, file, 0x202e);
    writeFileSync(join(root, file), "{ }\n");
  }
});

// catches: two characters on one line print the place twice.
test("a line holding two hidden characters is named once", () => {
  const root = makeCopy("hidden-twice");
  const [overrideRight, isolateLeft] = [String.fromCodePoint(0x202e), String.fromCodePoint(0x2066)];
  writeFileSync(join(root, "crates", "two.rs"), `a ${overrideRight} b ${isolateLeft}\n`);
  assert.deepEqual(runCheck(root), { status: 1, stdout: "", stderr: `crates/two.rs:1\n${REFUSAL}` });
});

// catches: a tree without a hidden character fails, or a BOM of the golden merge cases is refused.
test("a clean tree passes, and a byte order mark under tests/vectors is allowed", () => {
  const root = makeCopy("hidden-clean");
  mkdirSync(join(root, "tests", "vectors", "text"), { recursive: true });
  writeFileSync(join(root, "tests", "vectors", "text", "existing"), `${BYTE_ORDER_MARK}line\n`);
  writeFileSync(join(root, "crates", "plain.rs"), "fn main() {}\n");
  assert.deepEqual(runCheck(root), { status: 0, stdout: `no raw hidden character in ${PLACES_LINE}\n`, stderr: "" });
});

// catches: the vectors' allowance for a BOM widens to every folder or to every hidden character.
test("a byte order mark outside tests/vectors, and another hidden character inside it, are refused", () => {
  const root = makeCopy("hidden-allowance");
  mkdirSync(join(root, "tests", "vectors"), { recursive: true });
  writeFileSync(join(root, "tests", "other.txt"), `${BYTE_ORDER_MARK}line\n`);
  writeFileSync(join(root, "tests", "vectors", "bidi"), `a ${String.fromCodePoint(0x202e)}b\n`);
  assert.deepEqual(runCheck(root), {
    status: 1,
    stdout: "",
    stderr: `tests/other.txt:1\ntests/vectors/bidi:1\n${REFUSAL}`,
  });
});

// catches: the check fails in the main checkout on the old tester's git-ignored scratch agents/tester/tmp-task/ (its
// hostile inputs, its unreadable files), or the scratch's allowance widens to the rest of the archive or to a tmp-task
// folder elsewhere.
test("an agent's scratch folder is not read, and a hidden character beside it is refused", () => {
  const root = makeCopy("hidden-agents-scratch");
  const refused = ["agents/README.md", "agents/tester/notes/tmp-task/x.md", "crates/tmp-task/x.rs"];
  for (const file of ["agents/tester/tmp-task/a/hostile.md", ...refused]) {
    mkdirSync(join(root, file, ".."), { recursive: true });
    writeFileSync(join(root, file), `a ${String.fromCodePoint(0x202e)}b\n`);
  }
  writeFileSync(join(root, "agents", "tester", "tmp-task", "unread.txt"), "", { mode: 0o000 });
  const stderr = `${refused.map((file) => `${file}:1\n`).join("")}${REFUSAL}`;
  assert.deepEqual(runCheck(root), { status: 1, stdout: "", stderr });
  for (const file of refused) rmSync(join(root, file));
  assert.equal(runCheck(root).status, 0);
});

// catches: a folder of agents/ that cannot be listed passes as clean (find's error swallowed).
test("a folder of agents/ that cannot be read fails the check instead of passing", (context) => {
  if (process.getuid?.() === 0) return context.skip("root reads a folder without permissions");
  const root = makeCopy("hidden-agents-unreadable");
  const folder = join(root, "agents", "locked");
  mkdirSync(folder);
  chmodSync(folder, 0o000);
  let run;
  try {
    run = runCheck(root);
  } finally {
    chmodSync(folder, 0o755);
  }
  const findRefusal = "find: 'agents/locked': Permission denied\n";
  const listingRefusal = "error: the checked places cannot be listed (its message is above)\n";
  assert.deepEqual(run, { status: 1, stdout: "", stderr: `${findRefusal}${listingRefusal}` });
});

// catches: a file grep could not read passes as clean (grep's error swallowed).
test("a folder that cannot be read fails the check instead of passing", (context) => {
  if (process.getuid?.() === 0) return context.skip("root reads a folder without permissions");
  const root = makeCopy("hidden-unreadable");
  const folder = join(root, "crates", "locked");
  mkdirSync(folder);
  chmodSync(folder, 0o000);
  let run;
  try {
    run = runCheck(root);
  } finally {
    chmodSync(folder, 0o755);
  }
  assert.equal(run.status, 1);
  assert.equal(run.stdout, "");
  assert.match(
    run.stderr,
    /^grep: .*locked.*\nerror: grep failed while reading the checked places \(status 2; its message is above\)\n$/,
  );
});

// catches: a checked place that went missing leaves the check passing over nothing.
test("a missing checked folder or file is refused", () => {
  for (const place of ["web/src", CHECKED_FILE]) {
    const root = makeCopy("hidden-missing");
    rmSync(join(root, place), { recursive: true });
    assert.deepEqual(runCheck(root), {
      status: 1,
      stdout: "",
      stderr: `error: ${place} is missing, so it cannot be checked; restore it or update this check\n`,
    });
  }
});

// catches: a regular file named like an agent's scratch folder (agents/<role>/tmp-task, which .gitignore ignores only
// as a folder) is pruned unread, and a hidden character lands with it.
test("a file named like an agent's scratch folder is read", () => {
  const root = makeCopy("hidden-scratch-name-file");
  mkdirSync(join(root, "agents", "tester"), { recursive: true });
  writeFileSync(join(root, "agents", "tester", "tmp-task"), `a ${String.fromCodePoint(0x202e)}b\n`);
  assert.deepEqual(runCheck(root), { status: 1, stdout: "", stderr: `agents/tester/tmp-task:1\n${REFUSAL}` });
});
