// The one deletion a fixture makes of a path it did not write itself: a file git named in the root's library (a
// release's tree, fixtures/clashes.mjs). Refused unless the path, resolved through any link, is a file strictly under
// the library (refuseDeletionUnlessLibraryFile): a fixture deletes nothing outside its own root, whatever repository
// git answered from. That rests on the caller's `library` being a real folder of the root, not a link: a link would
// be taken for the library itself. The abuse cases: tests/fixtures.test.mjs.

import { existsSync, lstatSync, realpathSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { Refusal, refuseDeletionUnlessLibraryFile } from "../lib/guards.mjs";

/**
 * Deletes the file the path names once the guard accepted it; a refusal deletes nothing.
 * @param {string} library the root's library folder, a real folder of the root
 * @param {string} path as git printed it: relative to the library, or absolute
 */
export function deleteLibraryFile(library, path) {
  rmSync(resolvedFile(library, path));
}

/**
 * @param {string} library
 * @param {string} path
 * @returns {string} the file's resolved path, strictly under the library's resolved folder
 */
function resolvedFile(library, path) {
  const folder = realpathSync(library);
  const named = resolve(folder, path);
  if (!existsSync(named)) {
    throw new Refusal("fixture: git named no file in the root's library; nothing was deleted");
  }
  const file = realpathSync(named);
  refuseDeletionUnlessLibraryFile({ folder, file, isFile: lstatSync(file).isFile() });
  return file;
}
