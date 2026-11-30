// The reader of listening sockets (lib/listeners.mjs) against the kernel itself: sockets this test's own process
// listens on must be found through its descriptors and the socket tables. The tables' text: guards.test.mjs.

import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { test } from "node:test";
import { listenersHeldBy } from "../lib/listeners.mjs";

// A socket's path holds 108 bytes at most, and the caller's TMPDIR may be long (a task's folder): the socket's folder
// is in /tmp, as the browser's is (lib/browser-surroundings.mjs).
const SHORT_FOLDER_PARENT = "/tmp";

/**
 * A server of this process, listening, kept in `opened` before it listens, so one that fails to is closed too.
 * @param {import("node:net").Server[]} opened
 * @param {string | import("node:net").ListenOptions} where
 * @returns {Promise<import("node:net").Server>}
 */
async function listeningOn(opened, where) {
  const server = createServer();
  opened.push(server);
  server.listen(where);
  await once(server, "listening");
  return server;
}

/** @param {import("node:net").Server} server */
function portOf(server) {
  return /** @type {import("node:net").AddressInfo} */ (server.address()).port;
}

// catches: the reader finds nothing a process holds (a descriptor's link or a table's inode column read wrong), or
// reads /proc/net/tcp and not tcp6, so the start could not see a browser's listeners.
test("the sockets this process listens on are read from the kernel, unix, TCP and TCP over IPv6", async () => {
  const folder = mkdtempSync(join(SHORT_FOLDER_PARENT, "listeners-test-"));
  /** @type {import("node:net").Server[]} */
  const opened = [];
  try {
    await listeningOn(opened, join(folder, "socket"));
    const tcp = await listeningOn(opened, { host: "127.0.0.1", port: 0 });
    const tcp6 = await listeningOn(opened, { host: "::1", port: 0, ipv6Only: true });
    const found = listenersHeldBy([process.pid]).map(({ kind, where }) => `${kind} ${where}`);
    assert.ok(found.includes(`unix ${join(folder, "socket")}`), found.join(", "));
    assert.ok(found.includes(`tcp 127.0.0.1:${portOf(tcp)}`), found.join(", "));
    assert.ok(found.includes(`tcp 0000:0000:0000:0000:0000:0000:0000:0001:${portOf(tcp6)}`), found.join(", "));
  } finally {
    for (const server of opened) server.close();
    rmSync(folder, { recursive: true, force: true });
  }
});
