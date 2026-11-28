// DevTools over the debugging pipe (lib/devtools.mjs), on two streams of this process in place of the browser's.

import assert from "node:assert/strict";
import { PassThrough } from "node:stream";
import { test } from "node:test";
import { connectDevTools } from "../lib/devtools.mjs";

// The test's own limit, well under the 30 s a command waits for its answer.
const AT_ONCE_MS = 2_000;

/**
 * Whether the promise rejects before the test's limit: a timeout's rejection would come only after it.
 * @param {Promise<unknown>} promise
 */
function rejectsAtOnce(promise) {
  return Promise.race([
    promise.then(
      () => "answered",
      () => "rejected",
    ),
    new Promise((resolve) => setTimeout(resolve, AT_ONCE_MS, "still waiting").unref()),
  ]);
}

// catches: a browser that ends in the middle of a driver leaves each waiting command to its 30 s timeout, and the
// failure's screenshot after them.
test("commands fail at once when the browser's end of the pipe closes, also those sent afterwards", async () => {
  const fromBrowser = new PassThrough();
  const devTools = connectDevTools({ toBrowser: new PassThrough(), fromBrowser });
  const waiting = devTools.send("Page.navigate", { url: "about:blank" });
  fromBrowser.destroy();
  assert.equal(await rejectsAtOnce(waiting), "rejected");
  assert.equal(await rejectsAtOnce(devTools.send("Page.captureScreenshot")), "rejected");
});
