// Reads the end records of a zip archive: how many files it holds and where their list starts
// (scripts/audit/zip-files.mjs reads the files from there). Pure: no file and no output. An archive of more files
// than the plain end record holds (65535 or more) is read from its zip64 end record. Refuses an archive with a
// comment, or one whose end records cannot be read, instead of giving a wrong number.

const END_RECORD = { signature: 0x06054b50, bytes: 22, problem: "the archive does not end with a plain end record" };
const END_RECORD_FILES = 10;
const END_RECORD_LIST_OFFSET = 16;
const COUNTED_IN_ZIP64 = 0xffff;
const ZIP64_LOCATOR = {
  signature: 0x07064b50,
  bytes: 20,
  problem: "the archive counts its files in no zip64 end record",
};
const ZIP64_LOCATOR_RECORD_OFFSET = 8;
const ZIP64_END_RECORD = { signature: 0x06064b50, bytes: 56, problem: "the archive's zip64 end record cannot be read" };
const ZIP64_END_RECORD_FILES = 32;
const ZIP64_END_RECORD_LIST_OFFSET = 48;

/**
 * @typedef {object} FileList
 * @property {number} files how many files the archive holds
 * @property {number} offset where the list of the files starts
 */

/**
 * The number of files the archive's end records give; throws when they cannot be read.
 * @param {Buffer} archive
 */
export function countFiles(archive) {
  return locateFileList(archive).files;
}

/**
 * What the archive's end records say of its list of files; throws when they cannot be read.
 * @param {Buffer} archive
 * @returns {FileList}
 */
export function locateFileList(archive) {
  const end = archive.length - END_RECORD.bytes;
  requireRecord(archive, end, END_RECORD);
  const files = archive.readUInt16LE(end + END_RECORD_FILES);
  if (files === COUNTED_IN_ZIP64) {
    return locateFileListInZip64(archive, end);
  }
  return { files, offset: archive.readUInt32LE(end + END_RECORD_LIST_OFFSET) };
}

/** @param {Buffer} archive @param {number} end where the plain end record starts */
function locateFileListInZip64(archive, end) {
  const locator = end - ZIP64_LOCATOR.bytes;
  requireRecord(archive, locator, ZIP64_LOCATOR);
  const record = Number(archive.readBigUInt64LE(locator + ZIP64_LOCATOR_RECORD_OFFSET));
  // The record lies whole before its locator; one that would run into it is cut or forged.
  requireRecord(archive.subarray(0, locator), record, ZIP64_END_RECORD);
  return {
    files: Number(archive.readBigUInt64LE(record + ZIP64_END_RECORD_FILES)),
    offset: Number(archive.readBigUInt64LE(record + ZIP64_END_RECORD_LIST_OFFSET)),
  };
}

/**
 * Throws the kind's problem unless a whole record of that kind lies at the offset.
 * @param {Buffer} archive
 * @param {number} offset
 * @param {{ signature: number, bytes: number, problem: string }} kind
 */
export function requireRecord(archive, offset, kind) {
  const fits = Number.isSafeInteger(offset) && offset >= 0 && offset + kind.bytes <= archive.length;
  if (!fits || archive.readUInt32LE(offset) !== kind.signature) {
    throw new Error(kind.problem);
  }
}
