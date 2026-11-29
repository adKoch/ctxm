// The projects the merge drivers resolve: a template `rust` of three files (LF, CRLF, tab-indented) released at 1.0
// and applied to `game`, `site` and `gone`; `game` edited and left conflicted in all three by an update to 1.1,
// `site` with a local edit and an incoming update, `gone` deleted from disk. A driver resolves the conflicts, so every
// run needs a fresh root.

import { rmSync } from "node:fs";
import { join } from "node:path";
import { CONFLICTS_LEFT, emptyLibrary } from "./root.mjs";

const TEMPLATE = ["CLAUDE.md", "win.txt", "tabs.txt"]
  .map((file) => `[[entry]]\nfragment = "rust/${file}"\ntarget = "${file}"\nmerge-type = "replace"\n`)
  .join("\n");
const FIRST = {
  "CLAUDE.md": "# Rules\n\nBe precise.\n",
  "win.txt": "one\r\ntwo\r\nthree\r\n",
  "tabs.txt": "a\n\tb\n\t\tc\n",
};
const LOCAL = {
  "CLAUDE.md": "# Rules\n\nBe careful.\n",
  "win.txt": "one\r\nTWO LOCAL\r\nthree\r\n",
  "tabs.txt": "a\n\tb LOCAL\n\t\tc\n",
};
const SECOND = {
  "CLAUDE.md": "# Rules\n\nBe quick.\n",
  "win.txt": "one\r\ntwo LIB\r\nthree\r\n",
  "tabs.txt": "a\n\tb LIB\n\t\tc\n",
};

/** @param {import("./root.mjs").Root} root a new root */
export function conflictedProjects(root) {
  emptyLibrary(root);
  root.writeLibrary("templates/rust/template.toml", TEMPLATE);
  writeFragments(root, FIRST);
  root.commit("first");
  root.release("rust", "1.0");
  for (const project of ["game", "site", "gone"]) {
    root.makeProject(project);
    root.ctxm(project, ["apply", "rust"]);
  }
  for (const [file, content] of Object.entries(LOCAL)) {
    root.write(join("game", file), content);
  }
  root.write("site/CLAUDE.md", "# Rules\n\nBe precise.\nlocal line\n");
  writeFragments(root, SECOND);
  root.commit("second");
  root.release("rust", "1.1");
  root.ctxm("game", ["update"], CONFLICTS_LEFT);
  rmSync(join(root.folder, "gone"), { recursive: true });
}

/** @param {import("./root.mjs").Root} root @param {Record<string, string>} files */
function writeFragments(root, files) {
  for (const [file, content] of Object.entries(files)) {
    root.writeLibrary(join("fragments", "rust", file), content);
  }
}
