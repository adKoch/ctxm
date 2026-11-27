// The port to the check's child processes (the browser, `ctxm serve`): each is started through the flake's setpriv,
// which asks the kernel to KILL the child when the process that started it ends, then becomes the child's program.
// So a child ends with the check however the check ends, also by a KILL, where no stop of at-exit.mjs runs.
// What the kernel's signal does not cover: wiki/pages/web-ui/checks/browser-drivers/pipe-and-children.md.

import { spawn } from "node:child_process";
import { refuseDetachedChild, refuseProgramByName, refuseSetprivNotTheFlakes } from "./guards.mjs";

const END_WITH_STARTER = ["--pdeathsig", "KILL", "--"];

/**
 * The setpriv every shell of the flake provides, or a refusal: never one found by name on the host's PATH.
 * @param {NodeJS.ProcessEnv} environment @returns {string} its path
 */
export function flakeSetpriv(environment) {
  refuseSetprivNotTheFlakes(environment.CTXM_SETPRIV);
  return /** @type {string} */ (environment.CTXM_SETPRIV);
}

/**
 * Starts a child that ends with this process. The only place the check starts a process that outlives a call.
 * @param {string} setpriv the flake's (flakeSetpriv); another is refused and nothing starts
 * @param {string[]} command the program by its whole path, then its arguments
 * @param {import("node:child_process").SpawnOptions} options the child's environment and descriptors; a
 *   `detached` one is refused (boundary.md)
 * @returns {import("node:child_process").ChildProcess} its PID is the program's own: setpriv starts no process
 */
export function startEndingWithCheck(setpriv, command, options) {
  refuseSetprivNotTheFlakes(setpriv);
  refuseProgramByName(command[0]);
  refuseDetachedChild(options);
  return spawn(setpriv, [...END_WITH_STARTER, ...command], options);
}
