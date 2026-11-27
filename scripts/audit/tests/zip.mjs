// Builds zip archives for the audit's tests, in the form `zip` writes osv-scanner's npm database: one record per
// file, the list of files, a plain end record.
import { deflateRawSync } from "node:zlib";

const STORED_FILE = 0x04034b50;
const LISTED_FILE = 0x02014b50;
const END_RECORD = 0x06054b50;
const DEFLATE = 8;

/**
 * @typedef {object} ZipEntry
 * @property {string} name
 * @property {string} content
 * @property {number} [packing] how the file is packed: 8 deflate (the default), 0 stored, or a number no reader knows
 * @property {number} [flags] the general-purpose flags; 1 marks the file as encrypted
 */

/**
 * An archive of the entries, in their order.
 * @param {ZipEntry[]} entries
 */
export function zipOf(entries) {
  const stored = [];
  const listed = [];
  let offset = 0;
  for (const entry of entries) {
    const record = storedRecord(entry);
    stored.push(record);
    listed.push(listedRecord(entry, record, offset));
    offset += record.length;
  }
  const list = Buffer.concat(listed);
  return Buffer.concat([...stored, list, endRecord(entries.length, list.length, offset)]);
}

/** A file's own record: its header, name and packed bytes. @param {ZipEntry} entry */
function storedRecord({ name, content, packing = DEFLATE, flags = 0 }) {
  const packed = packing === DEFLATE ? deflateRawSync(content) : Buffer.from(content);
  const header = Buffer.alloc(30);
  header.writeUInt32LE(STORED_FILE, 0);
  header.writeUInt16LE(flags, 6);
  header.writeUInt16LE(packing, 8);
  header.writeUInt32LE(packed.length, 18);
  header.writeUInt32LE(Buffer.byteLength(content), 22);
  header.writeUInt16LE(Buffer.byteLength(name), 26);
  return Buffer.concat([header, Buffer.from(name), packed]);
}

/** A file's entry in the list. @param {ZipEntry} entry @param {Buffer} record its own record @param {number} offset */
function listedRecord({ name, content, packing = DEFLATE, flags = 0 }, record, offset) {
  const header = Buffer.alloc(46);
  header.writeUInt32LE(LISTED_FILE, 0);
  header.writeUInt16LE(flags, 8);
  header.writeUInt16LE(packing, 10);
  header.writeUInt32LE(record.length - 30 - Buffer.byteLength(name), 20);
  header.writeUInt32LE(Buffer.byteLength(content), 24);
  header.writeUInt16LE(Buffer.byteLength(name), 28);
  header.writeUInt32LE(offset, 42);
  return Buffer.concat([header, Buffer.from(name)]);
}

/** @param {number} files @param {number} listBytes @param {number} listOffset */
function endRecord(files, listBytes, listOffset) {
  const record = Buffer.alloc(22);
  record.writeUInt32LE(END_RECORD, 0);
  record.writeUInt16LE(files, 8);
  record.writeUInt16LE(files, 10);
  record.writeUInt32LE(listBytes, 12);
  record.writeUInt32LE(listOffset, 16);
  return record;
}
