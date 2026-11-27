// What a run of a script wrote, for the tests of scripts/audit.sh and scripts/update-advisories.sh: both may write
// only under their checkout's .cache/ (and the refresh, on success, flake.lock).
import { createHash } from "node:crypto";
import { lstatSync, readdirSync, readFileSync, readlinkSync } from "node:fs";
import { dirname, join, relative } from "node:path";

/** The folder of the scratch folder where the stand-ins keep their own files and marks: not the run's writing. */
export const MARKS = "stand-in-marks";

/**
 * Every file, folder and link of the scratch folder outside the copy's .cache/ and the stand-ins' marks, by its
 * path from there, with a digest of what it holds.
 * @param {string} root the copy's root; the scratch folder is the one holding it and what the run uses beside it
 * @returns {Map<string, string>}
 */
export function snapshotOutsideCache(root) {
  const scratch = dirname(root);
  const unwatched = [join(root, ".cache"), join(scratch, MARKS)];
  const held = new Map();
  for (const entry of readdirSync(scratch, { recursive: true, withFileTypes: true })) {
    const path = join(entry.parentPath, entry.name);
    const watched = !unwatched.some((folder) => path === folder || path.startsWith(`${folder}/`));
    if (watched) held.set(relative(scratch, path), digest(path));
  }
  return held;
}

/**
 * The paths that appeared, vanished or changed between two snapshots, sorted.
 * @param {Map<string, string>} before @param {Map<string, string>} after
 */
export function listChanged(before, after) {
  const paths = new Set([...before.keys(), ...after.keys()]);
  return [...paths].filter((path) => before.get(path) !== after.get(path)).sort();
}

/** @param {string} path */
function digest(path) {
  const status = lstatSync(path);
  if (status.isSymbolicLink()) return `link ${readlinkSync(path)}`;
  if (status.isDirectory()) return "folder";
  return `file ${status.mode} ${createHash("sha256").update(readFileSync(path)).digest("hex")}`;
}
