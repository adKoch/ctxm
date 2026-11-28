// The judging functions of scripts/check-default-shell.sh (scripts/lib/default-shell-closures.sh), run in a scratch
// copy on the files the evaluation would leave in the work folder: no Nix runs, so the cases are the check's refusals
// alone. The real flake's evaluation is the check's own run (scripts/check.sh).
import assert from "node:assert/strict";
import { test } from "node:test";
import { DERIVATION, NIX_STORE_STAND_IN, runInCopy, SCRIPT_PATH, STORE } from "./default-shell-copy.mjs";

// catches: a named shell that sets no CTXM_SHELL (the evaluation prints an empty value for it) passes, as a shell
// named `none` did when the placeholder was the word `none`.
test("a shell that sets no CTXM_SHELL is refused, whatever its name", () => {
  const { status, stderr } = runInCopy("shell-none", {}, "require_own_name devShells.x86_64-linux.none ''");
  assert.equal(status, 1);
  assert.equal(
    stderr,
    "error: devShells.x86_64-linux.none sets CTXM_SHELL to '', not to its own name; set CTXM_SHELL = \"none\"\n",
  );
  assert.equal(runInCopy("shell-unnamed", {}, "require_own_name devShells.x86_64-linux. ''").status, 1);
});

// catches: a CTXM_SHELL from the flake reaches the message as it is, control characters included.
test("a CTXM_SHELL naming another shell is refused, and is printed escaped", () => {
  const { status, stderr } = runInCopy("shell-escaped", {}, "require_own_name devShells.x86_64-linux.audit $'a\\tb'");
  assert.equal(status, 1);
  assert.equal(
    stderr,
    "error: devShells.x86_64-linux.audit sets CTXM_SHELL to $'a\\tb', not to its own name;" +
      ' set CTXM_SHELL = "audit"\n',
  );
});

// catches: CTXM_SCRIPT or CTXM_SETPRIV set to a path outside the store, or to the other program's, goes unseen, or a
// program path in a package whose name only starts with the right one's (`<package>-planted-1.0`) is taken for it.
test("a program path that is not that program of util-linuxMinimal in the store is refused", () => {
  for (const [variable, value] of [
    ["CTXM_SCRIPT", "/usr/bin/script"],
    ["CTXM_SCRIPT", `${STORE}-util-linux-minimal-2.42.3-bin/bin/setpriv`],
    ["CTXM_SETPRIV", SCRIPT_PATH],
    ["CTXM_SETPRIV", `${STORE}-util-linux-2.42.3-bin/bin/setpriv`],
    ["CTXM_SCRIPT", `${STORE}-util-linux-minimal-planted-1.0-bin/bin/script`],
    ["CTXM_SETPRIV", `${STORE}-util-linux-minimal-planted-1.0-bin/bin/setpriv`],
    ["CTXM_CHROMIUM", "/usr/bin/chromium"],
    ["CTXM_CHROMIUM", `${STORE}-chromium-planted-1.0/bin/chromium`],
    ["CTXM_SCRIPT", ""],
  ]) {
    const code = `require_store_path devShells.x86_64-linux.default.${variable} '${value}'`;
    const { status, stderr } = runInCopy("store-path", {}, code);
    assert.equal(status, 1, `${variable} ${value}`);
    assert.match(stderr, /^error: devShells\.\S+\.CTXM_\w+ is .*, not a store path of the program CTXM_\w+ names; /);
    assert.match(stderr, / names; set it with getExe\n$/);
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

// catches: a variable line added to the evaluation without a store path pattern passes unchecked: the refusal ended
// only the `$(...)` inside the match, and the empty pattern left matches every value.
test("a variable the check has no store path pattern for is refused, through the evaluation's lines too", () => {
  const refusal =
    "error: this check does not know the variable CTXM_OTHER; give it a store path pattern with the flake\n";
  for (const code of [
    "require_store_path devShells.x86_64-linux.default.CTXM_OTHER /anything",
    "check_each_derivation <<<'variable devShells.x86_64-linux.default.CTXM_OTHER /anything'",
  ]) {
    assert.deepEqual(runInCopy("unknown-variable", {}, code), { status: 1, stdout: "", stderr: refusal }, code);
  }
});

// catches: a line of a kind the check does not know (a role added to the evaluation alone) is skipped.
test("an evaluation line of an unknown kind is refused, escaped", () => {
  assert.deepEqual(runInCopy("unknown-kind", {}, "check_each_derivation <<<$'other\\001x devShells.x /nix/store/x'"), {
    status: 1,
    stdout: "",
    stderr: "error: the evaluation gave a line of an unknown kind ($'other\\001x'); update this check with the flake\n",
  });
});

// catches: grep's error inside the checked output's `found="$(...)"` ends only the substitution, and the output is
// printed as ok.
test("a list grep cannot read fails a checked output instead of printing it as ok", () => {
  const files = { "stand-in-paths": [], changed: [] };
  const code = `${NIX_STORE_STAND_IN}; require_kept_out devShells.x86_64-linux.default ${DERIVATION}`;
  const { status, stdout, stderr } = runInCopy("kept-out-grep-error", files, code);
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /error: grep failed \(status 2\) on the closure or a list beside it/);
});

// catches: grep's error (a list that cannot be read) is swallowed by `|| true`, so the closure passes unchecked.
test("a list grep cannot read fails the check instead of reporting a clean closure", () => {
  const files = { closure: [DERIVATION], "stand-in-paths": [], changed: [] };
  const { status, stdout, stderr } = runInCopy("grep-error", files, `list_pulled devShells.x86_64-linux.default`);
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(
    stderr,
    /error: grep failed \(status 2\) on the closure or a list beside it \(\.cache\/check-default-shell\)\n$/,
  );
});

// catches: a closure holding an input at the path flake.lock records (a fetch by the flake's own code) passes.
test("a closure holding an advisory input at its locked path is reported", () => {
  const locked = `${STORE}-source`;
  const files = {
    closure: [DERIVATION, locked],
    "stand-in-paths": [`${STORE}-other-source`],
    "locked-paths": [locked],
    changed: [],
  };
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
  const { stdout } = runInCopy("compare-changed", changed, 'compare_stand_in_sets second "means nothing"');
  assert.equal(stdout, "packages.x86_64-linux.release-source\n");
});

// catches: an output only the other evaluation lists passes unseen (the presence check ran one way), and an output
// name read as code a second time (`[[ -v array[...] ]]`).
test("an output in either evaluation alone is refused", () => {
  const one = "checked packages.x86_64-linux.ctxm /nix/store/aaa-ctxm.drv";
  const extra = "checked packages.x86_64-linux.$nothing_set /nix/store/bbb-other.drv";
  for (const files of [
    { "derivations-first": [one, extra], "derivations-second": [one] },
    { "derivations-first": [one], "derivations-second": [one, extra] },
  ]) {
    assert.deepEqual(runInCopy("compare-unpaired", files, 'compare_stand_in_sets second "means nothing"'), {
      status: 1,
      stdout: "",
      stderr: "error: packages.x86_64-linux.\\$nothing_set is in one evaluation and not in the other\n",
    });
  }
});

// catches: the audit shell's derivation equal between two sets passes (the check blind to the inputs' use or date).
test("an audit shell that does not differ between the sets fails with what that means", () => {
  const audit = [
    "audit devShells.x86_64-linux.audit /nix/store/aaa-nix-shell.drv",
    "named devShells.x86_64-linux.audit audit",
  ];
  const files = { "derivations-first": audit, "derivations-second": audit };
  const meaning = "this check no longer sees the inputs' use";
  const { status, stderr } = runInCopy("audit-same", files, `compare_stand_in_sets second "${meaning}"`);
  assert.equal(status, 1);
  assert.equal(stderr, `error: devShells.x86_64-linux.audit is the same with either set of stand-ins; ${meaning}\n`);
});

// catches: a named shell whose CTXM_FLAKE_HASH is not print_flake_hash's (the hashed file set changed on one side
// only) passes the check, and every named-shell script is refused at its first use instead.
test("a named shell's CTXM_FLAKE_HASH that print_flake_hash does not give is refused, and the same one is not", () => {
  const line = (/** @type {string} */ hash) =>
    `check_each_derivation <<<"flakehash devShells.x86_64-linux.audit ${hash}"`;
  for (const hash of ["", "0123abc", "$(print_flake_hash | rev)"]) {
    const { status, stdout, stderr } = runInCopy("flake-hash-differs", {}, line(hash));
    assert.equal(status, 1, hash);
    assert.equal(stdout, "");
    assert.match(
      stderr,
      /^error: devShells\.x86_64-linux\.audit sets CTXM_FLAKE_HASH to .*, not what print_flake_hash /,
    );
  }
  assert.deepEqual(runInCopy("flake-hash-same", {}, line("$(print_flake_hash)")), {
    status: 0,
    stdout: "",
    stderr: "",
  });
});
