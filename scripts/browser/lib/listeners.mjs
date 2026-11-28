// Which listening sockets a set of processes holds, read from the kernel (Linux, the flake's platforms): a process's
// descriptors name its sockets by inode (/proc/<pid>/fd), and the socket tables say which inodes listen. The tables
// are those of this process's network namespace, the host's: a socket in a namespace of the browser's sandbox is
// not in them, and nothing outside that namespace reaches it.

import { readdirSync, readFileSync, readlinkSync } from "node:fs";

const TCP_TABLES = ["/proc/net/tcp", "/proc/net/tcp6"];
const UNIX_TABLE = "/proc/net/unix";
// The columns of a row of /proc/net/tcp and tcp6, and the state of a listening socket.
const TCP = { local: 1, state: 3, inode: 9, listening: "0A" };
// The columns of a row of /proc/net/unix (the path is the rest of the row), and the flags of a socket that accepts
// connections (`__SO_ACCEPTCON`).
const UNIX = { flags: 3, inode: 6, path: 7, listening: "00010000" };
const SOCKET_LINK = /^socket:\[(\d+)\]$/;

/**
 * @typedef {object} Listener
 * @property {"tcp" | "unix"} kind
 * @property {string} where `<address>:<port>`, or the socket's path (`@…` for a name outside the file system, empty
 *   for none)
 * @property {string} inode the socket's number, as a descriptor's link names it
 */

/**
 * @param {number[]} pids
 * @returns {Listener[]} the listening sockets those processes hold; a process that ended meanwhile holds none, one
 *   whose descriptors cannot be read is an error
 */
export function listenersHeldBy(pids) {
  const held = new Set(pids.flatMap(socketInodesOf));
  return [
    ...TCP_TABLES.flatMap((table) => tcpListenersIn(readFileSync(table, "utf8"))),
    ...unixListenersIn(readFileSync(UNIX_TABLE, "utf8")),
  ].filter(({ inode }) => held.has(inode));
}

/** @param {number} pid */
function socketInodesOf(pid) {
  return descriptorLinksOf(pid).flatMap((link) => SOCKET_LINK.exec(link)?.[1] ?? []);
}

/**
 * What each descriptor of the process is; one closed between the listing and the reading is skipped.
 * @param {number} pid
 */
function descriptorLinksOf(pid) {
  const folder = `/proc/${pid}/fd`;
  return unlessGone(() => readdirSync(folder), []).flatMap((fd) =>
    unlessGone(() => [readlinkSync(`${folder}/${fd}`)], []),
  );
}

/**
 * @template T
 * @param {() => T[]} read
 * @param {T[]} gone what a read of something that is gone gives
 * @returns {T[]}
 */
function unlessGone(read, gone) {
  try {
    return read();
  } catch (/** @type {any} */ error) {
    if (error.code === "ENOENT" || error.code === "ESRCH") return gone;
    throw error;
  }
}

/**
 * @param {string} table the text of /proc/net/tcp or /proc/net/tcp6
 * @returns {Listener[]} its listening sockets
 */
export function tcpListenersIn(table) {
  return rowsOf(table)
    .filter((row) => row[TCP.state] === TCP.listening)
    .map((row) => ({
      kind: "tcp",
      where: `${addressOf(row[TCP.local])}:${portOf(row[TCP.local])}`,
      inode: row[TCP.inode],
    }));
}

/**
 * @param {string} table the text of /proc/net/unix
 * @returns {Listener[]} its listening sockets
 */
export function unixListenersIn(table) {
  return rowsOf(table)
    .filter((row) => row[UNIX.flags] === UNIX.listening)
    .map((row) => ({ kind: "unix", where: row.slice(UNIX.path).join(" "), inode: row[UNIX.inode] }));
}

/** @param {string} table @returns {string[][]} the words of each row under the heading */
function rowsOf(table) {
  return table
    .split("\n")
    .slice(1)
    .filter((row) => row.trim() !== "")
    .map((row) => row.trim().split(/\s+/));
}

/** @param {string} local `<address in hex>:<port in hex>` */
function portOf(local) {
  return Number.parseInt(local.split(":")[1] ?? "", 16);
}

/**
 * The kernel prints an address as 32-bit words in the machine's byte order; both of the flake's platforms are
 * little-endian.
 * @param {string} local
 */
function addressOf(local) {
  const bytes = (local.split(":")[0].match(/.{8}/g) ?? []).flatMap((word) => (word.match(/../g) ?? []).reverse());
  if (bytes.length === 4) {
    return bytes.map((byte) => Number.parseInt(byte, 16)).join(".");
  }
  return (bytes.join("").match(/.{4}/g) ?? []).join(":").toLowerCase();
}
