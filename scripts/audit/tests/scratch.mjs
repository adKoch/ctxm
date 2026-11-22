// Scratch folders for the audit's tests: under the repository's ignored .cache/ (nix rule 8), one per test file,
// removed when the file's tests end.
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { after } from "node:test";
import { fileURLToPath } from "node:url";

/** The repository (or scratch copy) these tests belong to. */
export const REPO_ROOT = fileURLToPath(new URL("../../../", import.meta.url));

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
