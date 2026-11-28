// A terminal for the scripts' tests: util-linux's `script` gives a started script a pseudo-terminal of its own, so
// the keys that signal (Ctrl-C, Ctrl-\, Ctrl-Z) can be pressed without a real terminal. `script` is the flake's, by
// the path the dev shell gives in CTXM_SCRIPT, never one found by name on the host's PATH.
import { execFileSync, spawn } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { budgetedEnvironment, holderOf } from "./budgeted-script.mjs";

const FLAKE_SCRIPT = /^\/nix\/store\/[0-9a-z]{32}-util-linux-minimal-[0-9]+(\.[0-9]+)*-bin\/bin\/script$/;
/** The keys a terminal turns into signals, by the byte each sends (the terminal's default settings). */
export const KEYS = { "Ctrl-C": 3, "Ctrl-Z": 26, "Ctrl-\\": 28 };
// The shell a user starts a script from, with job control: the script is the terminal's foreground job, in a group
// of its own, and a job that Ctrl-Z stopped is continued in the foreground (`fg`) when the test says so, by the file
// $MARKS/continue. It ends as the script did. The started script is named only by a variable, so no path is read as
// shell text.
const USERS_SHELL = [
  "set -m",
  'bash "$CTXM_TEST_STARTED"',
  "status=$?",
  'while [[ -n "$(jobs -s)" ]]; do',
  '  until [[ -e "$MARKS/continue" ]]; do sleep 0.05; done',
  '  rm "$MARKS/continue"',
  "  fg >/dev/null",
  "  status=$?",
  "done",
  'exit "$status"',
].join("\n");

/**
 * The `script` the dev shell provides, or a refusal: `/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/script`.
 * Another program in the store, or a host one that a store path names, is refused.
 * @param {NodeJS.ProcessEnv} environment @returns {string} its path
 */
export function flakeScript(environment) {
  const path = environment.CTXM_SCRIPT ?? "";
  if (!FLAKE_SCRIPT.test(path)) {
    throw new Error(
      "CTXM_SCRIPT is not the flake's script (/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/script); run scripts/test.sh, which enters the dev shell",
    );
  }
  return path;
}

/**
 * Starts the script on a terminal of its own, as the foreground job of a shell with job control, and returns
 * `script`'s process: its output is what the terminal showed, its end the started script's (status 128 plus the
 * signal's number for one a signal ended).
 * @param {import("./budgeted-script.mjs").BudgetedScript} script
 * @param {Record<string, string>} [variables] added to its environment
 * @returns {import("./budgeted-script.mjs").Holder & { press: (key: keyof typeof KEYS) => void,
 *   continueJob: () => void }} `press` types a key, `continueJob` continues a job that Ctrl-Z stopped
 */
export function startOnTerminal(script, variables = {}) {
  const shell = execFileSync("bash", ["-c", "command -v bash"], { encoding: "utf8" }).trim();
  // `script` runs its command through $SHELL.
  const environment = budgetedEnvironment(script, { ...variables, SHELL: shell, CTXM_TEST_STARTED: script.path });
  const child = spawn(flakeScript(process.env), ["--quiet", "--return", "--command", USERS_SHELL, "/dev/null"], {
    cwd: script.root,
    env: environment,
    stdio: ["pipe", "pipe", "pipe"],
  });
  /** @param {keyof typeof KEYS} key */
  const press = (key) => child.stdin.write(Buffer.from([KEYS[key]]));
  return { ...holderOf(child), press, continueJob: () => writeFileSync(join(script.marks, "continue"), "") };
}
