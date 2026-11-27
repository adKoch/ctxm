// Reads the files of a zip archive from its list of files (scripts/audit/describe-data.mjs reads osv-scanner's npm
// database with it: neither shell has a tool that lists or unpacks a zip). Pure: no file and no output.
// Refuses, instead of guessing, an archive whose list or files cannot be read whole: a cut or forged record, an
// encrypted file, a packing other than stored or deflate, a file that needs zip64 sizes or unpacks past a limit.

import { inflateRawSync } from "node:zlib";
import { locateFileList, requireRecord } from "./zip-count.mjs";

const LISTED_FILE = { signature: 0x02014b50, bytes: 46, problem: "the archive's list of files cannot be read" };
const LISTED = { flags: 8, packing: 10, packedBytes: 20, name: 28, extra: 30, comment: 32, stored: 42 };
const STORED_FILE = { signature: 0x04034b50, bytes: 30, problem: "a file of the archive cannot be read" };
const STORED = { name: 26, extra: 28 };
const ENCRYPTED = 1;
const SIZED_IN_ZIP64 = 0xffffffff;
// An advisory record is a few kilobytes; a file that unpacks past this is no record.
const LONGEST_FILE = 16 * 1024 * 1024;
const UNPACKING = new Map([
  [0, (/** @type {Buffer} */ packed) => packed],
  [8, (/** @type {Buffer} */ packed) => inflateRawSync(packed, { maxOutputLength: LONGEST_FILE })],
]);

/**
 * @typedef {{ name: string, content: Buffer }} ZipFile
 * @typedef {object} ListedFile one entry of the archive's list
 * @property {string} name
 * @property {number} packing how the file is packed: 0 stored, 8 deflate
 * @property {number} packedBytes
 * @property {number} stored where the file's own record starts
 * @property {number} next where the list's next entry starts
 */

/**
 * Every file of the archive, in the order of its list; throws when one cannot be read.
 * @param {Buffer} archive
 * @returns {ZipFile[]}
 */
export function readFiles(archive) {
  const list = locateFileList(archive);
  const files = [];
  for (let offset = list.offset; files.length < list.files; ) {
    const listed = readListedFile(archive, offset);
    files.push({ name: listed.name, content: unpack(archive, listed) });
    offset = listed.next;
  }
  return files;
}

/** @param {Buffer} archive @param {number} offset @returns {ListedFile} */
function readListedFile(archive, offset) {
  requireRecord(archive, offset, LISTED_FILE);
  const read16 = (/** @type {number} */ field) => archive.readUInt16LE(offset + field);
  const read32 = (/** @type {number} */ field) => archive.readUInt32LE(offset + field);
  const nameEnd = offset + LISTED_FILE.bytes + read16(LISTED.name);
  const listed = {
    name: archive.toString("utf8", offset + LISTED_FILE.bytes, nameEnd),
    packing: read16(LISTED.packing),
    packedBytes: read32(LISTED.packedBytes),
    stored: read32(LISTED.stored),
    next: nameEnd + read16(LISTED.extra) + read16(LISTED.comment),
  };
  const plain =
    (read16(LISTED.flags) & ENCRYPTED) === 0 && ![listed.packedBytes, listed.stored].includes(SIZED_IN_ZIP64);
  requireReadable(plain && nameEnd <= archive.length, LISTED_FILE.problem);
  return listed;
}

/** @param {Buffer} archive @param {ListedFile} listed */
function unpack(archive, listed) {
  requireRecord(archive, listed.stored, STORED_FILE);
  const read16 = (/** @type {number} */ field) => archive.readUInt16LE(listed.stored + field);
  const start = listed.stored + STORED_FILE.bytes + read16(STORED.name) + read16(STORED.extra);
  const unpacking = UNPACKING.get(listed.packing);
  requireReadable(unpacking !== undefined && start + listed.packedBytes <= archive.length, STORED_FILE.problem);
  try {
    return /** @type {(packed: Buffer) => Buffer} */ (unpacking)(archive.subarray(start, start + listed.packedBytes));
  } catch {
    throw new Error(STORED_FILE.problem);
  }
}

/** @param {boolean} holds @param {string} problem */
function requireReadable(holds, problem) {
  if (!holds) {
    throw new Error(problem);
  }
}
