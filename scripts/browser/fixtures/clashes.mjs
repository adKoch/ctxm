// Adds to a root with a library three projects whose plans hold a version clash (REQ-010 d): `coding` released at
// 2.0 and 3.0, each version linked by a template the project holds, so both write `C.md`. Their folders begin with
// the hostile project's name (fixtures/hostile.mjs), so every clash screen shows a hostile name too.
// - `incoming`: `python@1.0` (coding@2.0) and `godot`, and `godot@1.1` incoming: no newer release removes the clash.
// - `draft`: `lua@1.0` (coding@2.0) applied, and a draft that adds `godot`; `lua@1.1` links coding@3.0 and so removes
//   it. A project is registered by its first apply, so the draft screen is reached only from an applied project.
// - `unread`: `tools` (linking `ruby@1.0`, coding@2.0) and `godot`, in a library that lost the tree of `ruby@1.1`:
//   the check for a release that removes the clash opens it and cannot, so the clashes stay unread. No move of the
//   project's own reaches `ruby@1.1` (the link is inside `tools`), so the library still lists its templates.

import { realpathSync, rmSync } from "node:fs";
import { isAbsolute, join, relative, resolve } from "node:path";
import { HOSTILE_PROJECT } from "./hostile.mjs";

/** The three projects' folders under the root. */
export const CLASH_PROJECTS = {
  incoming: `${HOSTILE_PROJECT}-incoming`,
  draft: `${HOSTILE_PROJECT}-draft`,
  unread: `${HOSTILE_PROJECT}-unread`,
};

const CODING = `[[entry]]\nfragment = "coding/c.md"\ntarget = "C.md"\nmerge-type = "replace"\n`;
const GODOT_FILE = `[[entry]]\nfragment = "godot/g.md"\ntarget = "G.md"\nmerge-type = "replace"\n`;

/**
 * The order of the steps is part of the fixture; `clash-warning` fails when a reordering changes what it makes.
 * - `ruby@1.0` is released before `tools`, which links it.
 * - `incoming` and `unread` take the 1.0 releases before any 1.1 exists, so `godot@1.1` is incoming to both.
 * - `draft` is applied after the 1.1 releases, pinned to `lua@1.0`, so its plan has a release that removes the clash.
 * - The tree is lost last, so no step after it opens `ruby@1.1`.
 * @param {import("./root.mjs").Root} root a root that has a library
 */
export function clashedProjects(root) {
  releaseCoding(root);
  releaseFirstVersions(root);
  applyEach(root, CLASH_PROJECTS.incoming, ["python", "godot"]);
  applyEach(root, CLASH_PROJECTS.unread, ["tools", "godot"]);
  releaseSecondVersions(root);
  applyEach(root, CLASH_PROJECTS.draft, ["lua@1.0"]);
  root.ctxm(CLASH_PROJECTS.draft, ["draft", "add", "godot"]);
  loseReleaseTree(root, "ruby@1.1");
}

/** @param {import("./root.mjs").Root} root */
function releaseFirstVersions(root) {
  const toCoding2 = link("coding@2.0");
  releaseEach(root, "1.0", { python: toCoding2, godot: link("coding@3.0"), lua: toCoding2, ruby: toCoding2 });
  releaseEach(root, "1.0", { tools: link("ruby@1.0") });
}

/**
 * `ruby@1.1` alone, then a commit that changes the library: a release of what is committed already commits no new
 * tree, and the tree lost must not be the head's.
 * @param {import("./root.mjs").Root} root
 */
function releaseSecondVersions(root) {
  const toCoding3 = link("coding@3.0");
  releaseEach(root, "1.1", { ruby: toCoding3 });
  root.writeLibrary("fragments/godot/g.md", "godot\n");
  releaseEach(root, "1.1", { lua: toCoding3, godot: `${toCoding3}\n${GODOT_FILE}` });
}

/** @param {import("./root.mjs").Root} root */
function releaseCoding(root) {
  root.writeLibrary("templates/coding/template.toml", CODING);
  for (const version of ["2.0", "3.0"]) {
    root.writeLibrary("fragments/coding/c.md", `coding ${version}\n`);
    root.commit(`coding ${version}`);
    root.release("coding", version);
  }
}

/**
 * Writes each template's template.toml, commits them, and releases each at the version, in order.
 * @param {import("./root.mjs").Root} root @param {string} version @param {Record<string, string>} manifests
 */
function releaseEach(root, version, manifests) {
  for (const [template, manifest] of Object.entries(manifests)) {
    root.writeLibrary(`templates/${template}/template.toml`, manifest);
  }
  root.commit(`${Object.keys(manifests).join(" ")} ${version}`);
  for (const template of Object.keys(manifests)) {
    root.release(template, version);
  }
}

/** @param {string} reference */
function link(reference) {
  return `[[entry]]\nlink = "${reference}"\n`;
}

/** @param {import("./root.mjs").Root} root @param {string} project @param {string[]} templates */
function applyEach(root, project, templates) {
  root.makeProject(project);
  for (const template of templates) {
    root.ctxm(project, ["apply", template]);
  }
}

/**
 * Deletes the tree a release's commit records from the library's objects, as a damaged copy of a library loses it;
 * the commit and its tag stay. Refused for the head's own tree, which would make the whole library unreadable.
 * @param {import("./root.mjs").Root} root @param {string} release `<template>@<version>`
 */
function loseReleaseTree(root, release) {
  const tree = root.git("rev-parse", `refs/tags/${release}^{tree}`).trim();
  if (root.git("rev-parse", "HEAD^{tree}").trim() === tree) {
    throw new Error(`fixture: ${release} has the library head's tree; release another template after it`);
  }
  const object = root.git("rev-parse", "--git-path", `objects/${tree.slice(0, 2)}/${tree.slice(2)}`).trim();
  rmSync(libraryFile(root, object));
}

/**
 * The file a path git answered names, resolved through any link, refused unless it lies under the root's library: a
 * fixture deletes nothing outside its own root, whatever repository git found. A missing file is refused too.
 * @param {import("./root.mjs").Root} root @param {string} path as git printed it, from the library's folder
 */
function libraryFile(root, path) {
  const library = realpathSync(join(root.folder, "lib"));
  const file = realpathSync(resolve(library, path));
  const inside = relative(library, file);
  if (inside === "" || inside.startsWith("..") || isAbsolute(inside)) {
    throw new Error("fixture: git named a file outside the root's library; nothing was deleted");
  }
  return file;
}
