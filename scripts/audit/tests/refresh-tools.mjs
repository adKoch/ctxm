// The tools of a refresh and of an audit in the tests (refresh-run.mjs, audit-run.mjs). By name, only the host tools
// scripts/update-advisories.sh, scripts/audit.sh and their stand-ins start, linked from the dev shell the tests run in:
// the caller's PATH itself never reaches the run, so a cargo-audit or osv-scanner of the host (~/.cargo/bin) is not
// found by name, as in the default shell. By path, each audit shell of a refresh (of the data pinned now, and of the
// new data) names copies of its own, which mark that they ran.
// A tool the refresh, the audit or their stand-ins start by name must be listed in REFRESH_TOOLS or AUDIT_RUN_TOOLS.
// One that is missing ends the run with bash's `<name>: command not found` in the stderr of the failing test: add
// that name.
import { accessSync, chmodSync, constants, mkdirSync, readdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const STANDINS = fileURLToPath(new URL("./standins/", import.meta.url));
const AUDIT_TOOLS = ["cargo-audit", "osv-scanner"];

export const AUDIT_RUN_TOOLS = [
  "basename",
  "bash",
  "cat",
  "cut",
  "dirname",
  "env",
  "find",
  "grep",
  "head",
  "mkdir",
  "mktemp",
  "rm",
  "sed",
  "sha256sum",
  "tail",
  "tr",
];

const REFRESH_TOOLS = [
  "basename",
  "bash",
  "chmod",
  "cmp",
  "cp",
  "cut",
  "dirname",
  "env",
  "find",
  "grep",
  "jq",
  "mkdir",
  "mktemp",
  "mv",
  "rm",
  "sed",
  "sleep",
  "stat",
  "tail",
];

/**
 * Makes the folder `tools` in the scratch folder, holding a link to each of the named tools (the refresh's by
 * default), and returns it.
 * @param {string} scratch @param {string[]} [tools]
 */
export function writeToolFolder(scratch, tools = REFRESH_TOOLS) {
  const folder = join(scratch, "tools");
  mkdirSync(folder);
  for (const tool of tools) symlinkSync(findOnCallersPath(tool), join(folder, tool));
  return folder;
}

/**
 * Writes the shell's copies of the audit tools into its folder, each marking `ran <shell> <tool>` in the marks'
 * folder and then starting its stand-in, and returns their paths, in the shell's order of values.
 * @param {string} folder @param {{ shell: string, marks: string }} marking
 */
export function writeShellTools(folder, { shell, marks }) {
  return AUDIT_TOOLS.map((tool) => {
    const file = join(folder, tool);
    const mark = JSON.stringify(join(marks, `ran ${shell} ${tool}`));
    writeFileSync(file, `#!/usr/bin/env bash\n: >${mark}\nexec ${JSON.stringify(join(STANDINS, tool))} "$@"\n`);
    chmodSync(file, 0o755);
    return file;
  });
}

/** The audit tools a run started, `<shell> <tool>` each, sorted. @param {string} marks the marks' folder */
export function listToolsRun(marks) {
  const ran = readdirSync(marks).filter((name) => name.startsWith("ran "));
  return ran.map((name) => name.slice("ran ".length)).sort();
}

/** @param {string} tool */
function findOnCallersPath(tool) {
  for (const folder of (process.env.PATH ?? "").split(":").filter(Boolean)) {
    const path = join(folder, tool);
    if (isExecutable(path)) return path;
  }
  throw new Error(`${tool}, which the refresh's or the audit's tests need, is not on the dev shell's PATH`);
}

/** @param {string} path */
function isExecutable(path) {
  try {
    accessSync(path, constants.X_OK);
    return true;
  } catch {
    return false;
  }
}
