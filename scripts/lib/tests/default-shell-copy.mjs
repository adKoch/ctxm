// Runs the judging functions of scripts/check-default-shell.sh (scripts/lib/default-shell-closures.sh) in a scratch
// copy, on the files the evaluation would leave in the work folder: no Nix runs. For the check's test files.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

export const STORE = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz";
export const SCRIPT_PATH = `${STORE}-util-linux-minimal-2.42.3-bin/bin/script`;
const SOURCING = [
  'cd "$(dirname "$0")"',
  "source scripts/lib/common.sh",
  "source scripts/lib/default-shell-closures.sh",
  "WORK_DIR=.cache/check-default-shell",
  "CLOSURE=$WORK_DIR/closure",
].join("; ");
// A nix-store that answers `--query --requisites <derivation>` with the derivation alone, so no Nix runs.
export const NIX_STORE_STAND_IN = "nix-store() { printf '%s\\n' \"$3\"; }";
export const DERIVATION = `${STORE}-nix-shell.drv`;
// No case waits without a limit: one that hangs ends here, with no status.
const LONGEST_CASE_MILLISECONDS = 60_000;

/**
 * Writes the work folder's files (name to lines) in a copy and runs the bash code there after sourcing the helpers.
 * @param {string} name
 * @param {Record<string, string[]>} files
 * @param {string} code
 */
export function runInCopy(name, files, code) {
  const root = copyScripts(name);
  const work = join(root, ".cache", "check-default-shell");
  mkdirSync(work, { recursive: true });
  for (const [file, lines] of Object.entries(files))
    writeFileSync(join(work, file), lines.map((line) => `${line}\n`).join(""));
  const caseScript = join(root, "case.sh");
  writeFileSync(caseScript, ["#!/usr/bin/env bash", SOURCING, code, ""].join("\n"), { mode: 0o755 });
  const run = spawnSync(caseScript, {
    timeout: LONGEST_CASE_MILLISECONDS,
    cwd: root,
    env: scriptEnvironment(root, { CTXM_DEVSHELL: "1" }),
    encoding: "utf8",
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}
