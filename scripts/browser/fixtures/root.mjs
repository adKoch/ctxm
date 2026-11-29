// A fixture root: a throwaway home, library and projects for one driver, made with the real `ctxm` and the dev
// shell's `git`. Nothing of the host's is read: the home is the root's own, and so are the library and the registry.
// git runs only in the root's own library repository: refused without one, and never looking for a repository above
// the root (the abuse cases: tests/fixtures.test.mjs).

import { spawnSync } from "node:child_process";
import { lstatSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { Refusal } from "../lib/guards.mjs";

const COMMITTER = {
  GIT_AUTHOR_NAME: "t",
  GIT_AUTHOR_EMAIL: "t@t",
  GIT_COMMITTER_NAME: "t",
  GIT_COMMITTER_EMAIL: "t@t",
};
const OK = 0;
/** `ctxm update` ends with 2 when it left conflicts, which is what a conflict fixture wants. */
export const CONFLICTS_LEFT = 2;

/**
 * Makes a new folder into a root: only its home; the first fixture (`emptyLibrary`) makes the library.
 * @param {string} folder
 * @param {string} ctxm
 */
export function makeRoot(folder, ctxm) {
  mkdirSync(join(folder, "home"), { recursive: true });
  return new Root(folder, ctxm);
}

/**
 * A fixture: the root's library, with nothing in it. Every driver lists it first; the other fixtures add to it.
 * @param {Root} root a new root
 */
export function emptyLibrary(root) {
  root.ctxm(".", ["library", "init"]);
}

export class Root {
  /** @param {string} folder @param {string} ctxm the binary under test */
  constructor(folder, ctxm) {
    this.folder = folder;
    this.ctxmPath = ctxm;
  }

  /** The environment of every command on the root, `ctxm serve` included. */
  environment() {
    return {
      PATH: process.env.PATH,
      HOME: join(this.folder, "home"),
      CTXM_LIBRARY: join(this.folder, "lib"),
      // git looks for a repository no higher than the root: never this checkout's own, whatever folder it runs in.
      GIT_CEILING_DIRECTORIES: this.folder,
      ...COMMITTER,
    };
  }

  /**
   * Writes a file under the root, making its folders.
   * @param {string} path
   * @param {string} content
   */
  write(path, content) {
    mkdirSync(dirname(join(this.folder, path)), { recursive: true });
    writeFileSync(join(this.folder, path), content);
  }

  /** @param {string} path @returns {string} the content of a file under the root */
  read(path) {
    return readFileSync(join(this.folder, path), "utf8");
  }

  /**
   * Writes a file of the library; `commit` records it.
   * @param {string} path
   * @param {string} content
   */
  writeLibrary(path, content) {
    this.write(join("lib", "local", path), content);
  }

  /**
   * Makes a project's folder under the root, for a `ctxm apply` to it.
   * @param {string} project
   */
  makeProject(project) {
    mkdirSync(join(this.folder, project), { recursive: true });
  }

  /**
   * Runs `ctxm` in a folder of the root, answering its question with yes; fails on a status not expected.
   * @param {string} project
   * @param {string[]} args
   */
  ctxm(project, args, expected = OK) {
    return this.#run(this.ctxmPath, ["-C", join(this.folder, project), ...args], expected);
  }

  /**
   * Releases a committed template of the library at a version: `apply` and `update` take released versions only.
   * @param {string} template
   * @param {string} version
   */
  release(template, version) {
    this.ctxm(".", ["template", "release", template, version]);
  }

  /**
   * Runs `git` in the library's repository and returns what it printed; refused, running nothing, while the root
   * has no library repository of its own (a driver that does not list `emptyLibrary` first).
   * @param {...string} args
   */
  git(...args) {
    this.#refuseWithoutLibraryRepository();
    return this.#run("git", ["-C", join(this.folder, "lib"), ...args], OK);
  }

  // A folder, not a link or a file: git would otherwise follow it to another repository.
  #refuseWithoutLibraryRepository() {
    const repository = join(this.folder, "lib", ".git");
    if (!lstatSync(repository, { throwIfNoEntry: false })?.isDirectory()) {
      throw new Refusal("fixture: the root has no library repository (list emptyLibrary first); git was not run");
    }
  }

  /**
   * Records every change of the library as one commit.
   * @param {string} message
   */
  commit(message) {
    this.git("add", "-A");
    this.git("commit", "-qm", message);
  }

  /** @param {string} command @param {string[]} args @param {number} expected */
  #run(command, args, expected) {
    const run = spawnSync(command, args, { env: this.environment(), input: "y\n", encoding: "utf8" });
    if (run.status !== expected) {
      throw new Error(`fixture: ${command} ${args.join(" ")} ended with ${run.status}, not ${expected}: ${run.stderr}`);
    }
    return run.stdout;
  }
}
