// The judging functions of scripts/check-default-shell.sh (scripts/lib/default-shell-closures.sh), run in a scratch
// copy on the files the evaluation would leave in the work folder: no Nix runs, so the cases are the check's refusals
// alone. The real flake's evaluation is the check's own run (scripts/check.sh).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const STORE = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz";
const SCRIPT_PATH = `${STORE}-util-linux-minimal-2.42.3-bin/bin/script`;
const SOURCING =
  "cd \"$(dirname \"$0\")\"; source scripts/lib/common.sh; source scripts/lib/default-shell-closures.sh; WORK_DIR=.cache/check-default-shell; CLOSURE=$WORK_DIR/closure";
const DERIVATION = `${STORE}-nix-shell.drv`;

/** Writes the work folder's files (name to lines) in a copy and runs the bash code there after sourcing the helpers. */
function runInCopy(name, files, code) {
  const root = copyScripts(name);
  const work = join(root, ".cache", "check-default-shell");
  mkdirSync(work, { recursive: true });
  for (const [file, lines] of Object.entries(files)) writeFileSync(join(work, file), lines.map((line) => `${line}\n`).join(""));
  const caseScript = join(root, "case.sh");
  writeFileSync(caseScript, ["#!/usr/bin/env bash", SOURCING, code, ""].join("\n"), { mode: 0o755 });
  const run = spawnSync(caseScript, {
    cwd: root,
    env: scriptEnvironment(root, { CTXM_DEVSHELL: "1" }),
    encoding: "utf8",
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

// catches: a named shell that sets no CTXM_SHELL (the evaluation prints an empty value for it) passes, as a shell named `none` did
// when the placeholder was the word `none`.
test("a shell that sets no CTXM_SHELL is refused, whatever its name", () => {
  const { status, stderr } = runInCopy("shell-none", {}, "require_own_name devShells.x86_64-linux.none ''");
  assert.equal(status, 1);
  assert.equal(stderr, "error: devShells.x86_64-linux.none sets CTXM_SHELL to '', not to its own name; set CTXM_SHELL = \"none\"\n");
  assert.equal(runInCopy("shell-unnamed", {}, "require_own_name devShells.x86_64-linux. ''").status, 1);
});

// catches: a CTXM_SHELL from the flake reaches the message as it is, control characters included.
test("a CTXM_SHELL naming another shell is refused, and is printed escaped", () => {
  const { status, stderr } = runInCopy("shell-escaped", {}, "require_own_name devShells.x86_64-linux.audit $'a\\tb'");
  assert.equal(status, 1);
  assert.equal(stderr, "error: devShells.x86_64-linux.audit sets CTXM_SHELL to $'a\\tb', not to its own name; set CTXM_SHELL = \"audit\"\n");
});

// catches: CTXM_SCRIPT or CTXM_SETPRIV set to a path outside the store, or to the other program's, goes unseen.
test("a program path that is not that program of util-linuxMinimal in the store is refused", () => {
  for (const [variable, value] of [
    ["CTXM_SCRIPT", "/usr/bin/script"],
    ["CTXM_SCRIPT", `${STORE}-util-linux-minimal-2.42.3-bin/bin/setpriv`],
    ["CTXM_SETPRIV", SCRIPT_PATH],
    ["CTXM_SETPRIV", `${STORE}-util-linux-2.42.3-bin/bin/setpriv`],
    ["CTXM_CHROMIUM", "/usr/bin/chromium"],
    ["CTXM_SCRIPT", ""],
  ]) {
    const { status, stderr } = runInCopy("store-path", {}, `require_store_path devShells.x86_64-linux.default.${variable} '${value}'`);
    assert.equal(status, 1, `${variable} ${value}`);
    assert.match(stderr, /^error: devShells\.x86_64-linux\.default\.CTXM_\w+ is .*, not a store path of the program CTXM_\w+ names; set it with getExe\n$/);
  }
});

// catches: the check refuses the paths the flake really gives.
test("the store paths the flake gives are accepted", () => {
  const code = [
    `require_store_path devShells.x86_64-linux.default.CTXM_SCRIPT ${SCRIPT_PATH}`,
    `require_store_path devShells.x86_64-linux.default.CTXM_SETPRIV ${STORE}-util-linux-minimal-2.42.3-bin/bin/setpriv`,
    `require_store_path devShells.x86_64-linux.browser.CTXM_CHROMIUM ${STORE}-chromium-141.0/bin/chromium`,
  ].join("; ");
  assert.deepEqual(runInCopy("store-path-ok", {}, code), { status: 0, stdout: "", stderr: "" });
});

// catches: grep's error (a list that cannot be read) is swallowed by `|| true`, so the closure passes unchecked.
test("a list grep cannot read fails the check instead of reporting a clean closure", () => {
  const files = { closure: [DERIVATION], "stand-in-paths": [], changed: [] };
  const { status, stdout, stderr } = runInCopy("grep-error", files, `list_pulled devShells.x86_64-linux.default`);
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /error: grep failed \(status 2\) on the closure or a list beside it \(\.cache\/check-default-shell\)\n$/);
});

// catches: a closure holding an input at the path flake.lock records (a fetch by the flake's own code) passes.
test("a closure holding an advisory input at its locked path is reported", () => {
  const locked = `${STORE}-source`;
  const files = { closure: [DERIVATION, locked], "stand-in-paths": [`${STORE}-other-source`], "locked-paths": [locked], changed: [] };
  assert.deepEqual(runInCopy("self-fetch", files, "list_pulled devShells.x86_64-linux.default"), {
    status: 0,
    stdout: `${locked}\n`,
    stderr: "",
  });
});

// catches: outputs paired by line position, so a list in another order reports a change that is none (or hides one).
test("derivations are compared by output name, not by line", () => {
  const same = "checked packages.x86_64-linux.ctxm /nix/store/aaa-ctxm.drv";
  const other = "checked packages.x86_64-linux.release-source /nix/store/bbb-source.drv";
  const reordered = { "derivations-first": [same, other], "derivations-second": [other, same] };
  assert.deepEqual(runInCopy("compare-order", reordered, 'compare_stand_in_sets second "means nothing"'), {
    status: 0,
    stdout: "",
    stderr: "",
  });
  const changed = { "derivations-first": [same, other], "derivations-second": [other.replace("bbb", "ccc"), same] };
  assert.equal(runInCopy("compare-changed", changed, 'compare_stand_in_sets second "means nothing"').stdout, "packages.x86_64-linux.release-source\n");
});

// catches: the audit shell's derivation equal between two sets passes (the check blind to the inputs' use or date).
test("an audit shell that does not differ between the sets fails with what that means", () => {
  const audit = ["audit devShells.x86_64-linux.audit /nix/store/aaa-nix-shell.drv", "named devShells.x86_64-linux.audit audit"];
  const files = { "derivations-first": audit, "derivations-dated": audit };
  const { status, stderr } = runInCopy("audit-same", files, 'compare_stand_in_sets dated "the date is not seen"');
  assert.equal(status, 1);
  assert.equal(stderr, "error: devShells.x86_64-linux.audit is the same with either set of stand-ins; the date is not seen\n");
});
