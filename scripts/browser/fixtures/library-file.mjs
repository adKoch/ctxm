// The one deletion a fixture makes of a path it did not write itself: a file git named in the root's library (a
// release's tree, fixtures/clashes.mjs). Refused unless the path, resolved through any link, is a file strictly under
// the library: a fixture deletes nothing outside its own root, whatever repository git answered from. The abuse
// cases: tests/fixtures.test.mjs.

import { existsSync, lstatSync, realpathSync, rmSync } from "node:fs";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { Refusal } from "../lib/guards.mjs";

/**
 * Deletes the file the path names, once `libraryFile` accepted it; a refusal deletes nothing.
 * @param {string} library the root's library folder
 * @param {string} path as git printed it: relative to the library, or absolute
 */
export function deleteLibraryFile(library, path) {
  rmSync(libraryFile(library, path));
}

/**
 * @param {string} library the root's library folder
 * @param {string} path relative to the library, or absolute
 * @returns {string} the file's resolved path, strictly under the library's resolved folder
 */
export function libraryFile(library, path) {
  const folder = realpathSync(library);
  const named = resolve(folder, path);
  if (!existsSync(named)) {
    throw new Refusal("fixture: git named no file in the root's library; nothing was deleted");
  }
  const file = realpathSync(named);
  if (!isStrictlyUnder(folder, file) || !lstatSync(file).isFile()) {
    throw new Refusal("fixture: git named a path that is no file under the root's library; nothing was deleted");
  }
  return file;
}

/** @param {string} folder @param {string} path both resolved */
function isStrictlyUnder(folder, path) {
  const inside = relative(folder, path);
  return inside !== "" && inside !== ".." && !inside.startsWith(`..${sep}`) && !isAbsolute(inside);
}
