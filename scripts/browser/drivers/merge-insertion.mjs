// Repeats one thing: select all in a conflicted file's merge view and insert three lines in one go, then read the
// editor back. CodeMirror once lost or doubled such an insertion (wiki/pages/web-ui/editor/merge-view.md); run this
// after a change to the editor's input handling. Not in the default run.
// INSERT picks how the text arrives: `text` (the default, an input method's insertion), `paste` (a synthetic paste
// event) or `native` (the real clipboard and the browser's paste command). REPEAT is the count per file (default 4).

import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { sleep } from "../lib/page.mjs";
import {
  clickLeaving,
  insertMergeResult,
  mergeResultLines,
  openApp,
  openConflict,
  projectLinks,
  selectMergeResult,
} from "../lib/screens.mjs";

export const mergeInsertion = { name: "merge-insertion", inDefaultRun: false, fixtures: [conflictedProjects], drive };

const FILES = ["win.txt", "tabs.txt", "CLAUDE.md"];
const INSERTED = "one\ntwo\nthree\n";
const SYNTHETIC_PASTE = `(()=>{const dt=new DataTransfer();dt.setData('text/plain',${JSON.stringify(INSERTED)});document.querySelector('.cm-merge-a .cm-content').dispatchEvent(new ClipboardEvent('paste',{clipboardData:dt,bubbles:true,cancelable:true}))})()`;
const INSERTIONS = { text: insertAsText, paste: pasteSynthetically, native: pasteFromClipboard };

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  const insert = INSERTIONS[process.env.INSERT ?? "text"];
  if (!insert) throw new Error(`INSERT must be one of ${Object.keys(INSERTIONS).join(", ")}`);
  for (const file of FILES) {
    for (let round = 1; round <= Number(process.env.REPEAT ?? 4); round += 1) {
      await openTheConflict(visit, file);
      await insert(visit);
      await sleep(300);
      const lines = await mergeResultLines(visit.page);
      visit.report.expect(lines.join("\n") === INSERTED, `${file} round ${round}: ${JSON.stringify(lines)}`);
    }
  }
}

/** A fresh load each round, so no round starts from the last one's editor. */
async function openTheConflict(visit, file) {
  await openApp(visit.page, visit.address);
  await clickLeaving(visit.page, "Projects");
  const links = await projectLinks(visit.page);
  await clickLeaving(
    visit.page,
    links.find((link) => link.endsWith("/game")),
  );
  await openConflict(visit.page, `resolve ${file}`);
}

function insertAsText(visit) {
  return insertMergeResult(visit.page, INSERTED);
}

async function pasteSynthetically(visit) {
  await selectMergeResult(visit.page);
  await visit.page.evaluate(SYNTHETIC_PASTE);
}

async function pasteFromClipboard(visit) {
  const permissions = {
    permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"],
    origin: new URL(visit.address).origin,
  };
  await visit.page.command("Browser.grantPermissions", permissions).catch(() => {});
  await selectMergeResult(visit.page);
  await visit.page.evaluate(`navigator.clipboard.writeText(${JSON.stringify(INSERTED)}).then(()=>true)`);
  await visit.page.command("Input.dispatchKeyEvent", { type: "keyDown", key: "v", code: "KeyV", commands: ["paste"] });
}
