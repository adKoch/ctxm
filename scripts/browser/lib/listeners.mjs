// Which local addresses listen on a TCP port, read from the kernel's socket tables (Linux, the flake's platforms).
// The browser only says where DevTools listens; these tables show where it does.

import { readFileSync } from "node:fs";

const TABLES = ["/proc/net/tcp", "/proc/net/tcp6"];
const LISTENING = "0A";

/** @param {number} port @returns {string[]} the local addresses listening on it, IPv4 and IPv6 */
export function listenersOn(port) {
  return TABLES.flatMap((table) => listenersIn(readFileSync(table, "utf8"), port));
}

/**
 * @param {string} table the text of /proc/net/tcp or /proc/net/tcp6
 * @param {number} port
 * @returns {string[]} the local address of each listening socket on the port
 */
export function listenersIn(table, port) {
  return table
    .split("\n")
    .slice(1)
    .map((row) => row.trim().split(/\s+/))
    .filter(([, local, , state]) => state === LISTENING && portOf(local) === port)
    .map(([, local]) => addressOf(local));
}

/** @param {string | undefined} local `<address in hex>:<port in hex>` */
function portOf(local) {
  return Number.parseInt(local?.split(":")[1] ?? "", 16);
}

/**
 * The kernel prints an address as 32-bit words in the machine's byte order; both of the flake's platforms are
 * little-endian.
 */
function addressOf(local) {
  const bytes = (local.split(":")[0].match(/.{8}/g) ?? []).flatMap((word) => (word.match(/../g) ?? []).reverse());
  if (bytes.length === 4) {
    return bytes.map((byte) => Number.parseInt(byte, 16)).join(".");
  }
  return (bytes.join("").match(/.{4}/g) ?? []).join(":").toLowerCase();
}
