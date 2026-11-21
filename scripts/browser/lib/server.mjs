// The port to the product: `ctxm serve` on a fixture root (fixtures/root.mjs), on a port the server picks.

import { spawn } from "node:child_process";
import { rootEnvironment } from "../fixtures/root.mjs";
import { stoppedAtExit } from "./at-exit.mjs";

const START_TIMEOUT_MS = 20_000;
// The whole word, so an address cut in two by the pipe is never taken.
const ADDRESS = /(http:\/\/\S+)\s/;

/**
 * @param {string} ctxm the binary to serve with @param {string} root a fixture root
 * @returns {Promise<{ address: string, stop: () => void }>} `address` carries this start's token: never print it
 */
export async function startServer(ctxm, root) {
  const server = spawn(ctxm, ["serve", "--port", "0"], {
    env: rootEnvironment(root),
    stdio: ["ignore", "pipe", "ignore"],
  });
  const stop = stoppedAtExit(() => server.kill());
  try {
    return { address: await printedAddress(server), stop };
  } catch (error) {
    stop();
    throw error;
  }
}

function printedAddress(server) {
  let printed = "";
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => fail("ctxm serve printed no address in time"), START_TIMEOUT_MS);
    const fail = (why) => {
      clearTimeout(timer);
      reject(new Error(why));
    };
    server.once("error", (error) => fail(`ctxm serve could not be started (${error.code})`));
    server.once("exit", (code) => fail(`ctxm serve ended with ${code} before it printed its address`));
    server.stdout.on("data", (chunk) => {
      printed += chunk;
      const address = ADDRESS.exec(printed);
      if (address) {
        clearTimeout(timer);
        resolve(address[1]);
      }
    });
  });
}

/** @param {string} address @returns {string} the address without its token, fit for a log */
export function withoutToken(address) {
  return address.split("#")[0];
}
