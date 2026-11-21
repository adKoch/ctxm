// A fixture root: a throwaway home, library and projects for one driver, made with the real `ctxm` and the dev
// shell's `git`. Nothing of the host's is read: the home is the root's own, and so are the library and the registry.

import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const COMMITTER = {
  GIT_AUTHOR_NAME: "t",
  GIT_AUTHOR_EMAIL: "t@t",
  GIT_COMMITTER_NAME: "t",
  GIT_COMMITTER_EMAIL: "t@t",
};
const OK = 0;
/** `ctxm update` ends with 2 when it left conflicts, which is what a conflict fixture wants. */
export const CONFLICTS_LEFT = 2;

/** The environment of every command on the root, `ctxm serve` included. */
export function rootEnvironment(root) {
  return { PATH: process.env.PATH, HOME: join(root, "home"), CTXM_LIBRARY: join(root, "lib"), ...COMMITTER };
}

/** Makes a new folder into a root: only its home; the first fixture makes the library. */
export function makeRoot(folder, ctxm) {
  mkdirSync(join(folder, "home"), { recursive: true });
  return new Root(folder, ctxm);
}

export class Root {
  /** @param {string} folder @param {string} ctxm the binary under test */
  constructor(folder, ctxm) {
    this.folder = folder;
    this.binary = ctxm;
  }

  /** Writes a file under the root, making its folders. */
  write(path, content) {
    mkdirSync(dirname(join(this.folder, path)), { recursive: true });
    writeFileSync(join(this.folder, path), content);
  }

  /** Writes a file of the library; `commit` records it. */
  writeLibrary(path, content) {
    this.write(join("lib", "local", path), content);
  }

  /** Runs `ctxm` in a project of the root, answering its question with yes; fails on a status not expected. */
  ctxm(project, args, expected = OK) {
    mkdirSync(join(this.folder, project), { recursive: true });
    return this.#run(this.binary, ["-C", join(this.folder, project), ...args], expected);
  }

  /** Runs `git` in the library's repository and returns what it printed. */
  git(...args) {
    return this.#run("git", ["-C", join(this.folder, "lib"), ...args], OK);
  }

  /** Records every change of the library as one commit. */
  commit(message) {
    this.git("add", "-A");
    this.git("commit", "-qm", message);
  }

  #run(command, args, expected) {
    const run = spawnSync(command, args, { env: rootEnvironment(this.folder), input: "y\n", encoding: "utf8" });
    if (run.status !== expected) {
      throw new Error(`fixture: ${command} ${args.join(" ")} ended with ${run.status}, not ${expected}: ${run.stderr}`);
    }
    return run.stdout;
  }
}
