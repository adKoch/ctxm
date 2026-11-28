// The port to the product: `ctxm serve` on a fixture root, on a port the server picks.

import { stoppedAtExit } from "./at-exit.mjs";
import { startEndingWithCheck } from "./children.mjs";
import { hasEnded, waitSynchronouslyFor } from "./processes.mjs";

const START_TIMEOUT_MS = 20_000;
// TERM lets the server end on its own; one that has not after this long gets KILL.
const TERM_WAIT_MS = 3_000;
const KILL_WAIT_MS = 1_000;
// The whole word, so an address cut in two by the pipe is never taken.
const ADDRESS = /(http:\/\/\S+)\s/;

/**
 * @param {{ ctxm: string, setpriv: string }} programs the binary to serve with, by its whole path, and the flake's
 *   setpriv, which starts it (children.mjs)
 * @param {NodeJS.ProcessEnv} environment the fixture root's (fixtures/root.mjs, `Root.environment`)
 * @returns {Promise<{ address: string, stop: () => void }>} `address` carries this start's token: never print it
 */
export async function startServer({ ctxm, setpriv }, environment) {
  const server = startEndingWithCheck(setpriv, [ctxm, "serve", "--port", "0"], {
    env: environment,
    stdio: ["ignore", "pipe", "ignore"],
  });
  const stop = stoppedAtExit("ctxm serve", () => stopServer(server));
  try {
    return { address: await printedAddress(server), stop };
  } catch (error) {
    stop();
    throw error;
  }
}

/** @param {import("node:child_process").ChildProcess} server */
function printedAddress(server) {
  let printed = "";
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => fail("ctxm serve printed no address in time"), START_TIMEOUT_MS);
    /** @param {string} why */
    const fail = (why) => {
      clearTimeout(timer);
      reject(new Error(why));
    };
    server.once("error", (/** @type {NodeJS.ErrnoException} */ error) =>
      fail(`ctxm serve could not be started (${error.code})`),
    );
    server.once("exit", (code) => fail(`ctxm serve ended with ${code} before it printed its address`));
    /** @type {import("node:stream").Readable} */ (server.stdout).on("data", (chunk) => {
      printed += chunk;
      const address = ADDRESS.exec(printed);
      if (address) {
        clearTimeout(timer);
        resolve(address[1]);
      }
    });
  });
}

/**
 * TERM, then KILL when it does not end; throws when even KILL did not end it, as its listener may still be open.
 * @param {import("node:child_process").ChildProcess} server
 */
function stopServer(server) {
  server.kill("SIGTERM");
  if (waitSynchronouslyFor(() => hasEnded(server), TERM_WAIT_MS)) return;
  server.kill("SIGKILL");
  if (waitSynchronouslyFor(() => hasEnded(server), KILL_WAIT_MS)) return;
  throw new Error(`it still runs after TERM and KILL (PID ${server.pid}); stop it by its PID`);
}

/** @param {string} address @returns {string} the address without its token, fit for a log */
export function withoutToken(address) {
  return address.split("#")[0];
}
