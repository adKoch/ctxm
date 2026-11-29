// Repeats one thing: select all in a conflicted file's merge view and insert three lines in one go, then read the
// editor back. CodeMirror once lost or doubled such an insertion (wiki/pages/web-ui/editor/merge-view.md); run this
// after a change to the editor's input handling. Not in the default run.
// INSERT picks how the text arrives: `text` (the default, an input method's insertion), `paste` (a synthetic paste
// event) or `native` (the real clipboard and the browser's paste command). REPEAT is the count per file (default 4).

import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { emptyLibrary } from "../fixtures/root.mjs";
import { Refusal } from "../lib/guards.mjs";
import {
  clickLeaving,
  insertMergeResult,
  MERGE_RESULT_LINES,
  mergeResultLines,
  openApp,
  openConflict,
  projectLinks,
  selectMergeResult,
} from "../lib/screens.mjs";

export const mergeInsertion = {
  name: "merge-insertion",
  inDefaultRun: false,
  fixtures: [emptyLibrary, conflictedProjects],
  refuseSettings: chosenInsertion,
  drive,
};

const FILES = ["win.txt", "tabs.txt", "CLAUDE.md"];
const INSERTED = "one\ntwo\nthree\n";
const SYNTHETIC_PASTE = `(()=>{const dt=new DataTransfer();dt.setData('text/plain',${JSON.stringify(INSERTED)});document.querySelector('.cm-merge-a .cm-content').dispatchEvent(new ClipboardEvent('paste',{clipboardData:dt,bubbles:true,cancelable:true}))})()`;
const INSERTIONS = { text: insertAsText, paste: pasteSynthetically, native: pasteFromClipboard };
const MOST_ROUNDS = 100;

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  const { insert, rounds } = chosenInsertion(process.env);
  for (const file of FILES) {
    for (let round = 1; round <= rounds; round += 1) {
      await openTheConflict(visit, file);
      await insert(visit);
      const held = await visit.page.becomes(`${MERGE_RESULT_LINES}.join("\\n")===${JSON.stringify(INSERTED)}`);
      const lines = await mergeResultLines(visit.page);
      visit.report.expect(held, `${file} round ${round}: ${JSON.stringify(lines)}`);
    }
  }
}

/**
 * INSERT and REPEAT, or a refusal before anything starts (check.mjs calls it first as `refuseSettings`): a round
 * count that is no whole number from 1 to MOST_ROUNDS would check nothing and pass. Neither value is echoed back.
 */
function chosenInsertion({ INSERT = "text", REPEAT = "4" }) {
  if (!Object.hasOwn(INSERTIONS, INSERT)) {
    throw new Refusal(`INSERT must be one of ${Object.keys(INSERTIONS).join(", ")}; nothing was driven`);
  }
  if (!/^[1-9][0-9]*$/.test(REPEAT) || Number(REPEAT) > MOST_ROUNDS) {
    throw new Refusal(`REPEAT must be a whole number from 1 to ${MOST_ROUNDS}; nothing was driven`);
  }
  return { insert: INSERTIONS[/** @type {keyof typeof INSERTIONS} */ (INSERT)], rounds: Number(REPEAT) };
}

/**
 * A fresh load each round, so no round starts from the last one's editor.
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {string} file
 */
async function openTheConflict(visit, file) {
  await openApp(visit.page, visit.address);
  await clickLeaving(visit.page, "Projects");
  const links = await projectLinks(visit.page);
  await clickLeaving(visit.page, /** @type {string} */ (links.find((link) => link.endsWith("/game"))));
  await openConflict(visit.page, `resolve ${file}`);
}

/** @param {import("../lib/visit.mjs").Visit} visit */
function insertAsText(visit) {
  return insertMergeResult(visit.page, INSERTED);
}

/** @param {import("../lib/visit.mjs").Visit} visit */
async function pasteSynthetically(visit) {
  await selectMergeResult(visit.page);
  await visit.page.evaluate(SYNTHETIC_PASTE);
}

/** @param {import("../lib/visit.mjs").Visit} visit */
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
