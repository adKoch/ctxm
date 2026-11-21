// Prints the number of files in a zip archive, read from its end record (scripts/update-advisories.sh: the audit
// shell has no tool that lists a zip). Refuses an archive with a comment or with more files than the end record
// counts (65534), instead of printing a wrong number.
// Usage: node zip-records.mjs <archive.zip>

import { readFileSync } from "node:fs";

const END_RECORD_BYTES = 22;
const END_RECORD_SIGNATURE = 0x06054b50;
const RECORDS_OFFSET = 10;
const COUNTED_ELSEWHERE = 0xffff;

try {
  process.stdout.write(`${recordsOf(readFileSync(process.argv[2] ?? ""))}\n`);
} catch (error) {
  process.stderr.write(`zip-records.mjs: ${error instanceof Error ? error.message : error}\n`);
  process.exitCode = 1;
}

/** @param {Buffer} archive */
function recordsOf(archive) {
  const end = archive.length - END_RECORD_BYTES;
  if (end < 0 || archive.readUInt32LE(end) !== END_RECORD_SIGNATURE) {
    throw new Error("the archive does not end with a plain end record");
  }
  const records = archive.readUInt16LE(end + RECORDS_OFFSET);
  if (records === COUNTED_ELSEWHERE) {
    throw new Error("the archive has more files than its end record counts");
  }
  return records;
}
