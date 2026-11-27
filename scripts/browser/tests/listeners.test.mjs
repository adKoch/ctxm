// The reader of listening sockets (lib/listeners.mjs) against the kernel itself: sockets this test's own process
// listens on must be found through its descriptors and the socket tables. The tables' text: guards.test.mjs.

import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { listenersHeldBy } from "../lib/listeners.mjs";

/** @returns {Promise<import("node:net").Server>} a server of this process, listening */
async function listeningOn(where) {
  const server = createServer();
  server.listen(where);
  await once(server, "listening");
  return server;
}

// catches: the reader finds nothing a process holds (a descriptor's link or a table's inode column read wrong), so
// the start could not see a browser's listeners.
test("the sockets this process listens on are read from the kernel", async () => {
  const folder = mkdtempSync(join(tmpdir(), "listeners-test-"));
  const unix = await listeningOn(join(folder, "socket"));
  const tcp = await listeningOn({ host: "127.0.0.1", port: 0 });
  try {
    const found = listenersHeldBy([process.pid]).map(({ kind, where }) => `${kind} ${where}`);
    assert.ok(found.includes(`unix ${join(folder, "socket")}`), found.join(", "));
    const { port } = /** @type {import("node:net").AddressInfo} */ (tcp.address());
    assert.ok(found.includes(`tcp 127.0.0.1:${port}`), found.join(", "));
  } finally {
    unix.close();
    tcp.close();
    rmSync(folder, { recursive: true, force: true });
  }
});
