// Holds one browser for the kill check (lib/kill-check.mjs), which then KILLs this process: starts the flake's
// browser as the check starts a driver's, and sends the check, on the IPC channel the check gave it, one message with
// its end of the browser's debugging pipe; then it waits. Not run by hand.
// Usage: node kill-check-holder.mjs <cache folder> <folder inside it>
// Sends `{ product, folders: { profile, home, temporary } }` with the pipe's end, or prints `error: …` and exits 1.

import { flakeSetpriv } from "./lib/children.mjs";
import { flakeBrowser, startBrowser } from "./lib/chromium.mjs";
import { printError } from "./lib/terminal.mjs";

const [cacheFolder, folder] = process.argv.slice(2);
// The kill check KILLs this process at once; one that never does still leaves no browser behind.
const WAIT_TO_BE_KILLED_MS = 60_000;

startBrowser({ binary: flakeBrowser(process.env), setpriv: flakeSetpriv(process.env), cacheFolder, folder }).then(
  (browser) => {
    const held = { product: browser.product, folders: browser.folders };
    const end = /** @type {import("node:net").Socket} */ (browser.pipe.toBrowser);
    /** @type {NonNullable<typeof process.send>} */ (process.send)(held, end, { keepOpen: true });
    setTimeout(() => process.exit(1), WAIT_TO_BE_KILLED_MS);
  },
  (error) => {
    printError(error.message);
    process.exit(1);
  },
);
