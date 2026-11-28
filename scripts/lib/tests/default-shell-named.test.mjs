// What a named shell must say of itself, as scripts/check-default-shell.sh judges it
// (scripts/lib/default-shell-named.sh): its name, the hash of the flake's files, and the control that both are judged
// for every named shell. Run in a scratch copy on the lines the evaluation would give: no Nix runs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { runInCopy } from "./default-shell-copy.mjs";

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

// catches: the refusal of a CTXM_FLAKE_HASH does not say what to do in its likeliest case, a new nix/ file git does
// not track yet.
test("a CTXM_FLAKE_HASH that print_flake_hash does not give is refused with what to do", () => {
  const { stderr } = runInCopy("flake-hash-remedy", {}, 'check_each_derivation <<<"flakehash devShells.x.audit 0"');
  assert.match(stderr, /: the two read other files; `git add` a new nix\/ file, or change nix\/named-shells\.nix /);
  assert.match(stderr, / and print_flake_hash together\n$/);
});

const AUDIT_LINES = {
  audit: "audit devShells.x86_64-linux.audit /nix/store/aaa-nix-shell.drv",
  named: "named devShells.x86_64-linux.audit audit",
  flakehash: "flakehash devShells.x86_64-linux.audit 0123abc",
};

/** @param {string[]} lines the evaluation's lines @returns the control's status and words */
function judgedOn(lines) {
  return runInCopy(
    "named-judged",
    { "derivations-first": lines },
    'require_named_shells_judged "$WORK_DIR/derivations-first"',
  );
}

// catches: a role dropped from the evaluation (SHELL_ROLES) leaves a named shell's name or hash unjudged, and the
// check passes with nothing failing.
test("a named shell without its name line or its hash line is refused, naming the missing line", () => {
  const { audit, named, flakehash } = AUDIT_LINES;
  /** @type {[string[], string][]} the lines, and the line the control must miss */
  const cases = [
    [[audit, named], "flakehash"],
    [[audit, flakehash], "named"],
    [[audit], "named"],
    [["browser devShells.x86_64-linux.browser /nix/store/bbb-nix-shell.drv"], "named"],
    [["named devShells.x86_64-linux.$nothing_set "], "flakehash"],
  ];
  for (const [lines, missing] of cases) {
    const { status, stdout, stderr } = judgedOn(lines);
    assert.equal(status, 1, lines.join(" | "));
    assert.equal(stdout, "");
    assert.match(stderr, new RegExp(` has no ${missing} line in the evaluation; update this check with the flake\\n$`));
  }
});

// catches: the control refuses the lines the evaluation gives, empty values included.
test("named shells with both lines pass the control", () => {
  const empty = ["named devShells.x86_64-linux.browser ", "flakehash devShells.x86_64-linux.browser "];
  const lines = [...Object.values(AUDIT_LINES), "browser devShells.x86_64-linux.browser /nix/store/b.drv", ...empty];
  assert.deepEqual(judgedOn(lines), { status: 0, stdout: "", stderr: "" });
});
