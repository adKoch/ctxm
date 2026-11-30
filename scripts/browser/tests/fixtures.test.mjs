// The fixtures' guards (fixtures/library-file.mjs, fixtures/root.mjs): a fixture deletes no file outside its root's
// library, and runs git only in its root's own library repository, never in one above the root. Each refusal is
// checked for what it left: the file still there, the repository above untouched.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";
import { deleteLibraryFile } from "../fixtures/library-file.mjs";
import { Root } from "../fixtures/root.mjs";
import { refuseDeletionUnlessLibraryFile } from "../lib/guards.mjs";
import { refusedFor } from "./refusals.mjs";

const OBJECT = join(".git", "objects", "ab", "cdef");
/** @type {string} a folder holding a library, a file beside it and a folder of files outside it */
let base;
/** @type {string} */
let library;
/** @type {string} */
let outside;

beforeEach(() => {
  base = realpathSync(mkdtempSync(join(tmpdir(), "browser-fixture-test-")));
  library = join(base, "lib");
  outside = join(base, "outside");
  mkdirSync(join(library, ".git", "objects", "ab"), { recursive: true });
  writeFileSync(join(library, OBJECT), "object");
  mkdirSync(outside);
  writeFileSync(join(outside, "f"), "outside");
  symlinkSync(outside, join(library, ".git", "objects", "zz"));
  symlinkSync(join(library, OBJECT), join(library, "inside-link"));
});

afterEach(() => {
  rmSync(base, { recursive: true, force: true });
});

/** @param {string} path @param {string} words what the refusal says */
function expectRefusedKeepingAll(path, words) {
  assert.throws(() => deleteLibraryFile(library, path), refusedFor(words));
  assert.ok(existsSync(join(outside, "f")), "the file outside the library is still there");
  assert.ok(existsSync(join(library, OBJECT)), "the library's own file is still there");
}

// catches: a deletion of a path git names that reaches outside the library through `..`.
test("a path that climbs out of the library is refused and deletes nothing", () => {
  expectRefusedKeepingAll(join("..", "outside", "f"), "no file under the root's library");
  expectRefusedKeepingAll(join(".git", "..", "..", "outside", "f"), "no file under the root's library");
});

// catches: an absolute path git printed, outside the library, deleted as it is.
test("an absolute path outside the library is refused and deletes nothing", () => {
  expectRefusedKeepingAll(join(outside, "f"), "no file under the root's library");
});

// catches: a link inside the library followed to a file outside it.
test("a link out of the library is refused and deletes nothing", () => {
  expectRefusedKeepingAll(join(".git", "objects", "zz", "f"), "no file under the root's library");
});

// catches: a folder git names, the library or its parent or one under it, removed as if it were a file.
test("a folder is refused and deletes nothing", () => {
  expectRefusedKeepingAll(".", "no file under the root's library");
  expectRefusedKeepingAll("..", "no file under the root's library");
  expectRefusedKeepingAll(join(".git", "objects", "ab"), "no file under the root's library");
});

// catches: the containment test taking the library folder itself, or its parent, for a place inside the library.
test("the library folder and its parent are outside it whatever they are", () => {
  for (const file of [library, base]) {
    assert.throws(
      () => refuseDeletionUnlessLibraryFile({ folder: library, file, isFile: true }),
      refusedFor("no file under the root's library"),
    );
  }
});

// catches: a link inside the library deleted itself in place of the file inside the library it points to.
test("a link to a file inside the library deletes the file it points to, not the link", () => {
  deleteLibraryFile(library, "inside-link");
  assert.ok(!existsSync(join(library, OBJECT)), "the target is deleted");
  assert.ok(lstatSync(join(library, "inside-link"), { throwIfNoEntry: false }), "the link itself is left");
  assert.ok(existsSync(join(outside, "f")), "the file outside the library is still there");
});

// catches: a missing object deleted without a word, or failing with something other than the guard's refusal.
test("a path that names no file is refused", () => {
  expectRefusedKeepingAll(join(".git", "objects", "ab", "none"), "named no file");
});

// catches: a guard so strict that the fixture could never lose its release tree.
test("a file under the library is deleted", () => {
  deleteLibraryFile(library, OBJECT);
  assert.ok(!existsSync(join(library, OBJECT)));
});

/** @param {string} folder @param {...string} args @returns {import("node:child_process").SpawnSyncReturns<string>} */
function gitIn(folder, ...args) {
  return spawnSync("git", ["-C", folder, ...args], { env: { PATH: process.env.PATH, HOME: base }, encoding: "utf8" });
}

/** A repository above a root that has no library repository yet, with a change a fixture wrote into the library. */
function rootInsideARepository() {
  assert.equal(gitIn(base, "init", "-q").status, 0);
  const folder = join(base, "root");
  mkdirSync(join(folder, "lib", "local"), { recursive: true });
  writeFileSync(join(folder, "lib", "local", "written.txt"), "by a fixture");
  return new Root(folder, "/nonexistent/ctxm");
}

function expectRepositoryAboveUntouched() {
  assert.equal(gitIn(base, "ls-files", "--cached").stdout, "", "nothing was staged above the root");
  assert.notEqual(gitIn(base, "rev-parse", "--verify", "HEAD").status, 0, "nothing was committed above the root");
}

// catches: a driver that forgot `emptyLibrary` committing its fixture into the repository above the root.
test("git is refused without the root's library repository, and the repository above stays as it was", () => {
  const root = rootInsideARepository();
  assert.throws(() => root.commit("fixture"), refusedFor("no library repository"));
  expectRepositoryAboveUntouched();
});

// catches: a link in place of the library's repository, which git would follow to another repository.
test("git is refused when the library's repository is a link, and the repository above stays as it was", () => {
  const root = rootInsideARepository();
  symlinkSync(join(base, ".git"), join(root.folder, "lib", ".git"));
  assert.throws(() => root.commit("fixture"), refusedFor("no library repository"));
  expectRepositoryAboveUntouched();
});

// catches: a gitfile in place of the library's repository (a file, "gitdir: …"), which git would follow elsewhere.
test("git is refused when the library's repository is a file, and the repository above stays as it was", () => {
  const root = rootInsideARepository();
  writeFileSync(join(root.folder, "lib", ".git"), `gitdir: ${join(base, ".git")}\n`);
  assert.throws(() => root.commit("fixture"), refusedFor("no library repository"));
  expectRepositoryAboveUntouched();
});

// catches: the environment of the root's commands letting git find the repository above the root.
test("the root's environment stops git looking above the root", () => {
  const root = rootInsideARepository();
  const found = spawnSync("git", ["-C", join(root.folder, "lib"), "rev-parse", "--show-toplevel"], {
    env: root.environment(),
    encoding: "utf8",
  });
  assert.notEqual(found.status, 0, `git found a repository: ${found.stdout}`);
});
