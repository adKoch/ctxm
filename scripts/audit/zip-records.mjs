// Prints the number of files in a zip archive, read from its end record (scripts/update-advisories.sh: the default
// shell, where the refresh runs, has no tool that lists a zip). An archive of more files than the plain end record
// holds (65535 or more) is counted from its zip64 end record. Refuses an archive with a comment, or one whose end
// records cannot be read, instead of printing a wrong number.
// Usage: node zip-records.mjs <archive.zip>

import { readFileSync } from "node:fs";

const END_RECORD_BYTES = 22;
const END_RECORD_SIGNATURE = 0x06054b50;
const END_RECORD_FILES = 10;
const COUNTED_IN_ZIP64 = 0xffff;
const ZIP64_LOCATOR_BYTES = 20;
const ZIP64_LOCATOR_SIGNATURE = 0x07064b50;
const ZIP64_LOCATOR_RECORD_OFFSET = 8;
const ZIP64_END_RECORD_SIGNATURE = 0x06064b50;
const ZIP64_END_RECORD_FILES = 32;

try {
  process.stdout.write(`${countFiles(readFileSync(process.argv[2] ?? ""))}\n`);
} catch (error) {
  process.stderr.write(`zip-records.mjs: ${error instanceof Error ? error.message : error}\n`);
  process.exitCode = 1;
}

/** @param {Buffer} archive */
function countFiles(archive) {
  const end = archive.length - END_RECORD_BYTES;
  requireSignature(archive, end, END_RECORD_SIGNATURE, "the archive does not end with a plain end record");
  const files = archive.readUInt16LE(end + END_RECORD_FILES);
  return files === COUNTED_IN_ZIP64 ? countFilesInZip64(archive, end) : files;
}

/** @param {Buffer} archive @param {number} end where the plain end record starts */
function countFilesInZip64(archive, end) {
  const locator = end - ZIP64_LOCATOR_BYTES;
  requireSignature(archive, locator, ZIP64_LOCATOR_SIGNATURE, "the archive counts its files in no zip64 end record");
  const record = Number(archive.readBigUInt64LE(locator + ZIP64_LOCATOR_RECORD_OFFSET));
  requireSignature(archive, record, ZIP64_END_RECORD_SIGNATURE, "the archive's zip64 end record cannot be read");
  return Number(archive.readBigUInt64LE(record + ZIP64_END_RECORD_FILES));
}

/** @param {Buffer} archive @param {number} offset @param {number} signature @param {string} problem */
function requireSignature(archive, offset, signature, problem) {
  const fits = Number.isSafeInteger(offset) && offset >= 0 && offset + 4 <= archive.length;
  if (!fits || archive.readUInt32LE(offset) !== signature) {
    throw new Error(problem);
  }
}
