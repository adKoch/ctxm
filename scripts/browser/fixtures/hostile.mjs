// Adds to a root with a library (`emptyLibrary`, root.mjs) a template `hostile` and a project whose folder name, and
// whose managed file's name and content, hold RLO (U+202E), ZWSP (U+200B) and NBSP (U+00A0); an update leaves its
// file conflicted. The library refuses RLO and ZWSP in a template's target, so the file's name holds only NBSP.

import { join } from "node:path";
import { CONFLICTS_LEFT } from "./root.mjs";

const RLO = "\u202E";
const ZWSP = "\u200B";
const NBSP = "\u00A0";
/** The hostile project's folder and its managed file, as they are on disk. */
export const HOSTILE_PROJECT = `ho${RLO}st${ZWSP}d${NBSP}ir`;
export const HOSTILE_FILE = `ev${NBSP}il.txt`;

/** @param {import("./root.mjs").Root} root a root that has a library */
export function hostileProject(root) {
  root.writeLibrary(
    "templates/hostile/template.toml",
    `[[entry]]\nfragment = "hostile/f.txt"\ntarget = "${HOSTILE_FILE}"\nmerge-type = "replace"\n`,
  );
  root.writeLibrary("fragments/hostile/f.txt", `line\nbase${RLO}base\n`);
  root.commit("hostile-first");
  root.release("hostile", "1.0");
  root.makeProject(HOSTILE_PROJECT);
  root.ctxm(HOSTILE_PROJECT, ["apply", "hostile"]);
  root.write(join(HOSTILE_PROJECT, HOSTILE_FILE), `line\nlocal${ZWSP}${NBSP}local\n`);
  root.writeLibrary("fragments/hostile/f.txt", `line\nlib${NBSP}${RLO}lib\n`);
  root.commit("hostile-second");
  root.release("hostile", "1.1");
  root.ctxm(HOSTILE_PROJECT, ["update"], CONFLICTS_LEFT);
}
