// The refresh counts the npm records from the archive's end records: a wrong count would hide data that finds less.
import assert from "node:assert/strict";
import { test } from "node:test";
import { locateFileList } from "../zip-count.mjs";

const END_RECORD = 0x06054b50;
const ZIP64_LOCATOR = 0x07064b50;
const ZIP64_END_RECORD = 0x06064b50;

/** A plain end record giving `files`, with an optional comment. @param {number} files */
function endRecord(files, comment = "") {
  const record = Buffer.alloc(22 + comment.length);
  record.writeUInt32LE(END_RECORD, 0);
  record.writeUInt16LE(files, 8);
  record.writeUInt16LE(files, 10);
  record.writeUInt16LE(comment.length, 20);
  record.write(comment, 22, "latin1");
  return record;
}

/**
 * Files' bytes (left out), a zip64 end record giving `files`, its locator and a plain end record of 0xffff.
 * @param {number} files
 */
function zip64Archive(files, leading = 64) {
  const record = Buffer.alloc(56);
  record.writeUInt32LE(ZIP64_END_RECORD, 0);
  record.writeBigUInt64LE(BigInt(files), 24);
  record.writeBigUInt64LE(BigInt(files), 32);
  const locator = Buffer.alloc(20);
  locator.writeUInt32LE(ZIP64_LOCATOR, 0);
  locator.writeBigUInt64LE(BigInt(leading), 8);
  return Buffer.concat([Buffer.alloc(leading), record, locator, endRecord(0xffff)]);
}

test("a plain archive is counted from its end record", () => {
  assert.equal(locateFileList(Buffer.concat([Buffer.alloc(100), endRecord(8180)])).files, 8180);
  assert.equal(locateFileList(endRecord(0)).files, 0);
  assert.equal(locateFileList(endRecord(65534)).files, 65534);
});

test("an archive of 65535 files or more is counted from its zip64 end record", () => {
  assert.equal(locateFileList(zip64Archive(70000)).files, 70000);
  assert.equal(locateFileList(zip64Archive(65535)).files, 65535);
});

test("an archive with a comment, or that is not a zip, is refused", () => {
  assert.throws(() => locateFileList(endRecord(3, "note")), /plain end record/);
  assert.throws(() => locateFileList(Buffer.from("not a zip")), /plain end record/);
  assert.throws(() => locateFileList(Buffer.alloc(0)), /plain end record/);
});

test("an archive whose end record says zip64 but has no locator is refused", () => {
  assert.throws(() => locateFileList(Buffer.concat([Buffer.alloc(40), endRecord(0xffff)])), /no zip64 end record/);
});

test("a locator that points outside the archive or at no zip64 end record is refused", () => {
  const archive = zip64Archive(70000);
  const outside = Buffer.from(archive);
  outside.writeBigUInt64LE(2n ** 62n, archive.length - 22 - 20 + 8);
  assert.throws(() => locateFileList(outside), /zip64 end record cannot be read/);
  const elsewhere = Buffer.from(archive);
  elsewhere.writeBigUInt64LE(8n, archive.length - 22 - 20 + 8);
  assert.throws(() => locateFileList(elsewhere), /zip64 end record cannot be read/);
});

test("a zip64 end record cut short is refused", () => {
  const record = Buffer.alloc(8);
  record.writeUInt32LE(ZIP64_END_RECORD, 0);
  const locator = Buffer.alloc(20);
  locator.writeUInt32LE(ZIP64_LOCATOR, 0);
  assert.throws(
    () => locateFileList(Buffer.concat([record, locator, endRecord(0xffff)])),
    /zip64 end record cannot be read/,
  );
});

// catches: the files of an archive counted in its zip64 end record are looked for where the plain end record says.
test("the list of files of a zip64 archive is located from its zip64 end record", () => {
  const archive = zip64Archive(70000);
  archive.writeBigUInt64LE(4096n, 64 + 48);
  assert.deepEqual(locateFileList(archive), { files: 70000, offset: 4096 });
  assert.deepEqual(locateFileList(Buffer.concat([Buffer.alloc(100), endRecord(8180)])), { files: 8180, offset: 0 });
});
