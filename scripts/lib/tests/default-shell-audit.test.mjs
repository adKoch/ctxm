// What scripts/check-default-shell.sh asks of the host's Nix and of the audit shell beside its closure: the dates of
// the stand-ins and the paths of the audit's tools (scripts/lib/default-shell-closures.sh), run in a scratch copy
// without Nix.
import assert from "node:assert/strict";
import { test } from "node:test";
import { runInCopy, STORE } from "./default-shell-copy.mjs";

// catches: a host Nix that gives every path input one date (or a set whose dates were not read) passes, and a
// checked output reading only an input's date looks the same with both sets.
test("a stand-in the host's Nix does not date from its files fails the check", () => {
  const inputs = ["advisories-github sha256-aaaa=", "advisories-rustsec sha256-bbbb="];
  const dated = { inputs, "dates-second": ["advisories-github 172800", "advisories-rustsec 172800"] };
  assert.deepEqual(runInCopy("dates-seen", dated, "require_stand_ins_dated second 172800"), {
    status: 0,
    stdout: "",
    stderr: "",
  });
  for (const [dates, shown] of [
    [["advisories-github 172800", "advisories-rustsec 0"], "0"],
    [["advisories-github 172800", "advisories-rustsec null"], "null"],
    [["advisories-github 172800"], "''"],
  ]) {
    const run = runInCopy(
      "dates-unseen",
      { inputs, "dates-second": /** @type {string[]} */ (dates) },
      "require_stand_ins_dated second 172800",
    );
    assert.deepEqual(run, {
      status: 1,
      stdout: "",
      stderr:
        `error: the host's Nix dates the stand-in of advisories-rustsec in the set second as ${shown}, not from its` +
        " files (172800): this check would not see a use of an input's date alone\n",
    });
  }
});

// catches: the audit shell names a tool outside the store, of another package (one whose name only starts with the
// tool's, `cargo-audit-planted-1.0`, too) or the other tool, and the audit starts it by that path.
test("the audit shell's tool paths are store paths of their own programs", () => {
  const good = [
    `require_store_path devShells.x86_64-linux.audit.CTXM_CARGO_AUDIT ${STORE}-cargo-audit-0.22.1/bin/cargo-audit`,
    `require_store_path devShells.x86_64-linux.audit.CTXM_OSV_SCANNER ${STORE}-osv-scanner-2.3.3/bin/osv-scanner`,
  ].join("; ");
  assert.deepEqual(runInCopy("audit-tools-ok", {}, good), { status: 0, stdout: "", stderr: "" });
  for (const [variable, value] of [
    ["CTXM_CARGO_AUDIT", "/usr/bin/cargo-audit"],
    ["CTXM_CARGO_AUDIT", `${STORE}-planted-1.0/bin/cargo-audit`],
    ["CTXM_CARGO_AUDIT", `${STORE}-cargo-audit-planted-1.0/bin/cargo-audit`],
    ["CTXM_OSV_SCANNER", `${STORE}-osv-scanner-planted-1.0/bin/osv-scanner`],
    ["CTXM_CARGO_AUDIT", `${STORE}-osv-scanner-2.3.3/bin/osv-scanner`],
    ["CTXM_OSV_SCANNER", `${STORE}-osv-scanner-2.3.3/bin/../../x/osv-scanner`],
    ["CTXM_OSV_SCANNER", ""],
  ]) {
    const code = `require_store_path devShells.x86_64-linux.audit.${variable} '${value}'`;
    const { status, stderr } = runInCopy("audit-tools", {}, code);
    assert.equal(status, 1, `${variable} ${value}`);
    assert.match(stderr, / is .*, not a store path of the program CTXM_\w+ names; set it with getExe\n$/);
  }
});
