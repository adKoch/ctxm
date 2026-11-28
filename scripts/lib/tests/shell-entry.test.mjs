// How a script enters a shell of the flake (scripts/lib/common.sh): once, and a shell that then does not say it was
// entered, or is still stale, is refused, with advice that fits. `nix` is a stand-in (standins/nix): a shell that
// sets CTXM_DEVSHELL, sets no CTXM_SHELL of its own, and counts the entries. Each script starts outside the dev shell.
// A case that starts it in a named shell gives that shell's CTXM_SHELL and CTXM_FLAKE_HASH; the stand-in passes both
// through, so a stale hash is still stale after the entry, and the refusal comes, unless the case gives the stand-in
// the hash of a fresh shell (STANDIN_FLAKE_HASH).
import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, test } from "node:test";
import { makeBudgetedScript, pathWithStandIns, startScript } from "./budgeted-script.mjs";
import { stopWhatIsLeft } from "./processes.mjs";
import { flakeHashOf } from "./scratch.mjs";

const SOURCE_COMMON = 'source "$(dirname "$0")/lib/common.sh"';
const LEAVE_MARK = ': >"$MARKS/ran"';
/** A `quiet` shell entered before the flake changed: its name, and a hash no flake files give. */
const STALE_QUIET_SHELL = { CTXM_SHELL: "quiet", CTXM_FLAKE_HASH: "0".repeat(64) };

afterEach(stopWhatIsLeft);

/**
 * A script that enters shells with the given calls, then leaves the mark `ran`.
 * @param {...string} entryCalls
 */
function makeScriptEntering(...entryCalls) {
  const script = makeBudgetedScript("");
  writeFileSync(script.path, `${["#!/usr/bin/env bash", SOURCE_COMMON, ...entryCalls, LEAVE_MARK].join("\n")}\n`);
  return script;
}

/**
 * Starts the script outside the dev shell, with the stand-in nix and the case's variables, and returns its end, its
 * stderr and the entries made.
 * @param {import("./budgeted-script.mjs").BudgetedScript} script
 */
async function runOnHost(script, variables = {}) {
  const holder = startScript(script, { CTXM_DEVSHELL: "", PATH: pathWithStandIns(), ...variables });
  const end = await holder.ended;
  const entries = join(script.marks, "entries");
  return {
    status: end.status,
    stderr: (await holder.output).stderr,
    entered: existsSync(entries) ? readFileSync(entries, "utf8").trim().split("\n") : [],
    ran: existsSync(join(script.marks, "ran")),
  };
}

// catches: a script that asks for two shells enters the one that does not say its name again and again without end.
test("a script that asks for the default shell and one that does not say its name is refused at the second entry", async () => {
  const script = makeScriptEntering('ensure_devshell "$@"', 'ensure_named_shell quiet "$@"');
  assert.deepEqual(await runOnHost(script), {
    status: 1,
    stderr:
      "error: the quiet shell was entered but does not say so; set CTXM_SHELL to its name in nix/named-shells.nix, or unset CTXM_ENTERED_SHELL if it was set outside the scripts\n",
    entered: ["default", "quiet"],
    ran: false,
  });
});

// catches: ensure_named_shell enters the default shell, which sets no CTXM_SHELL, and blames the flake for it.
test("a script that asks ensure_named_shell for the default shell is refused before any entry", async () => {
  const script = makeScriptEntering('ensure_named_shell default "$@"');
  assert.deepEqual(await runOnHost(script), {
    status: 1,
    stderr: "error: scripts/fake.sh asks ensure_named_shell for the default shell; use ensure_devshell for it\n",
    entered: [],
    ran: false,
  });
});

// catches: a CTXM_ENTERED_SHELL left in the caller's environment is answered with advice to change the flake.
test("a script started with the entry mark already set is refused and told to unset it", async () => {
  const script = makeScriptEntering('ensure_devshell "$@"');
  assert.deepEqual(await runOnHost(script, { CTXM_ENTERED_SHELL: "default" }), {
    status: 1,
    stderr:
      "error: the default shell was entered but does not say so; set CTXM_DEVSHELL=1 in nix/default-shell.nix, or unset CTXM_ENTERED_SHELL if it was set outside the scripts\n",
    entered: [],
    ran: false,
  });
});

// catches: a named shell entered before the flake changed is reused, so a script runs with tools the flake no longer
// gives.
test("a named shell built from other flake files than the ones now is entered again", async () => {
  const script = makeScriptEntering('ensure_named_shell quiet "$@"');
  const fresh = { STANDIN_FLAKE_HASH: flakeHashOf(script.root) };
  assert.deepEqual(await runOnHost(script, { ...STALE_QUIET_SHELL, ...fresh }), {
    status: 0,
    stderr: "",
    entered: ["quiet"],
    ran: true,
  });
});

// catches: a shell still stale after entering is told to set CTXM_SHELL in the flake, which it already does.
test("a named shell still built from other flake files after entering it is refused", async () => {
  const script = makeScriptEntering('ensure_named_shell quiet "$@"');
  assert.deepEqual(await runOnHost(script, STALE_QUIET_SHELL), {
    status: 1,
    stderr:
      "error: the quiet shell was entered but was built from other flake files than the ones now; git add any new nix/ file, or unset CTXM_ENTERED_SHELL if it was set outside the scripts\n",
    entered: ["quiet"],
    ran: false,
  });
});

// catches: a current named shell is entered again on every run, so each script pays for a second shell.
test("a named shell built from the flake's files as they are now is reused", async () => {
  const script = makeScriptEntering('ensure_named_shell quiet "$@"');
  const current = { CTXM_SHELL: "quiet", CTXM_FLAKE_HASH: flakeHashOf(script.root) };
  assert.deepEqual(await runOnHost(script, current), { status: 0, stderr: "", entered: [], ran: true });
});
