// Scratch folders and scratch copies of scripts/ for the scripts' tests: under the repository's ignored .cache/ (nix
// rule 8), one per call, removed when the calling file's tests end.
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after } from "node:test";
import { fileURLToPath } from "node:url";

/** The repository (or scratch copy) these tests belong to. */
export const REPO_ROOT = fileURLToPath(new URL("../../../", import.meta.url));

const STAND_IN_TEST = 'import { test } from "node:test";\ntest("a stand-in for the test of this name", () => {});\n';

/**
 * Makes a new folder under .cache/script-tests/ and removes it after the calling file's tests.
 * @param {string} name what the folder is for, in its name
 */
export function makeScratchDir(name) {
  const parent = join(REPO_ROOT, ".cache", "script-tests");
  mkdirSync(parent, { recursive: true });
  const folder = mkdtempSync(join(parent, `${name}-`));
  after(() => rmSync(folder, { recursive: true, force: true }));
  return folder;
}

/**
 * Makes a scratch copy of scripts/: `<scratch>/repo/scripts`, beside which a test keeps what the run needs (a home,
 * stand-in tools, marks). Every test file of the copy is replaced by a stand-in holding one passing test, so a run
 * of the copy's tests never starts the real ones, which would copy and run again. The flake's files come too, for the
 * hash a named shell carries.
 * @param {string} name what the copy is for, in its folder's name
 * @returns {string} the copy's root, `<scratch>/repo`
 */
export function copyScripts(name) {
  const root = join(makeScratchDir(name), "repo");
  cpSync(join(REPO_ROOT, "scripts"), join(root, "scripts"), { recursive: true });
  for (const file of ["flake.nix", "flake.lock", "nix"]) {
    cpSync(join(REPO_ROOT, file), join(root, file), { recursive: true });
  }
  for (const entry of readdirSync(join(root, "scripts"), { recursive: true, withFileTypes: true })) {
    if (entry.isFile() && entry.name.endsWith(".test.mjs"))
      writeFileSync(join(entry.parentPath, entry.name), STAND_IN_TEST);
  }
  return root;
}

/**
 * The variables a script of a copy runs with: the caller's PATH (the dev shell's), a home beside the copy, and
 * nothing else of the caller's (the budget it runs in, a shell's mark, a token).
 * @param {string} root the copy's root
 * @param {Record<string, string>} [more] what the case adds or replaces
 * @returns {Record<string, string>}
 */
export function scriptEnvironment(root, more = {}) {
  const home = join(root, "..", "home");
  mkdirSync(home, { recursive: true });
  return { PATH: process.env.PATH ?? "", HOME: home, ...more };
}

/**
 * The hash of the copy's flake files that a named shell of the copy carries (`CTXM_FLAKE_HASH`).
 * @param {string} root the copy's root
 * @param {Record<string, string>} [more] variables the hash is made with, over the caller's (a locale)
 * @returns {string}
 */
export function flakeHashOf(root, more = {}) {
  const common = join(root, "scripts", "lib", "common.sh");
  const env = { ...process.env, ...more };
  return execFileSync("bash", ["-c", 'source "$1"; print_flake_hash', "_", common], { encoding: "utf8", env }).trim();
}
