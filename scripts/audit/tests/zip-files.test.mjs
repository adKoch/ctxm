// The audit dates the npm data from the records of osv-scanner's archive: an archive that cannot be read whole is
// refused, never read in part.
import assert from "node:assert/strict";
import { test } from "node:test";
import { readFiles } from "../zip-files.mjs";
import { zipOf } from "./zip.mjs";

const RECORDS = [
  { name: "GHSA-35jh-r3h4-6jhm.json", content: '{"id":"GHSA-35jh-r3h4-6jhm","modified":"2021-05-06T16:05:51Z"}' },
  { name: "GHSA-834v-8h66-3h79.json", content: `{"summary":"${"host code execution ".repeat(40)}"}` },
];
const LIST_PROBLEM = /^Error: the archive's list of files cannot be read$/;
const FILE_PROBLEM = /^Error: a file of the archive cannot be read$/;

/** The files as name and text. @param {Buffer} archive */
function readTexts(archive) {
  return readFiles(archive).map(({ name, content }) => ({ name, content: content.toString("utf8") }));
}

test("catches: a record's text is read from the wrong bytes of the archive", () => {
  assert.deepEqual(readTexts(zipOf(RECORDS)), RECORDS);
  assert.deepEqual(readTexts(zipOf(RECORDS.map((record) => ({ ...record, packing: 0 })))), RECORDS);
  assert.deepEqual(readFiles(zipOf([])), []);
});

test("catches: an archive that lists more files than it holds is read as the ones found", () => {
  const archive = zipOf(RECORDS);
  archive.writeUInt16LE(3, archive.length - 22 + 10);
  assert.throws(() => readFiles(archive), LIST_PROBLEM);
});

test("catches: a list of files that starts elsewhere, or past the archive, is read as records", () => {
  const archive = zipOf(RECORDS);
  for (const offset of [0, archive.length, 0xfffffff0]) {
    const moved = Buffer.from(archive);
    moved.writeUInt32LE(offset, moved.length - 22 + 16);
    assert.throws(() => readFiles(moved), LIST_PROBLEM, `list at ${offset}`);
  }
});

test("catches: an encrypted file, or one packed in a way the reader does not know, is read as text", () => {
  assert.throws(() => readFiles(zipOf([{ ...RECORDS[0], flags: 1 }])), LIST_PROBLEM);
  assert.throws(() => readFiles(zipOf([{ ...RECORDS[0], packing: 12 }])), FILE_PROBLEM);
});

test("catches: a file whose bytes are cut or are no deflate stream ends the reading with Node's own error", () => {
  const cut = zipOf([RECORDS[1]]);
  cut.fill(0xff, 30 + RECORDS[1].name.length, 30 + RECORDS[1].name.length + 8);
  assert.throws(() => readFiles(cut), FILE_PROBLEM);
  const pastTheEnd = zipOf(RECORDS);
  pastTheEnd.writeUInt32LE(0x7fffffff, pastTheEnd.indexOf(Buffer.from([0x50, 0x4b, 0x01, 0x02])) + 20);
  assert.throws(() => readFiles(pastTheEnd), FILE_PROBLEM);
});

test("catches: a file that needs zip64 sizes is read with the placeholder as its size", () => {
  const archive = zipOf(RECORDS);
  archive.writeUInt32LE(0xffffffff, archive.indexOf(Buffer.from([0x50, 0x4b, 0x01, 0x02])) + 42);
  assert.throws(() => readFiles(archive), LIST_PROBLEM);
});

test("catches: a file that unpacks to far more than a record fills the memory", () => {
  const bomb = zipOf([{ name: "GHSA-bomb.json", content: " ".repeat(17 * 1024 * 1024) }]);
  assert.throws(() => readFiles(bomb), FILE_PROBLEM);
});

test("catches: a name cut by the end of the archive, in its last entry, is read as the record's name", () => {
  const archive = zipOf(RECORDS);
  const lastListed = archive.lastIndexOf(Buffer.from([0x50, 0x4b, 0x01, 0x02]));
  archive.writeUInt16LE(0xffff, lastListed + 28);
  assert.throws(() => readFiles(archive), LIST_PROBLEM);
});
