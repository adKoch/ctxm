// Steps that know ctxm's screens, shared by the drivers: opening the app, leaving a screen with unsaved changes,
// finding a project, working in the merge view. A step a second driver needs moves here from the first.

import { insertText, selectAll, typeLines } from "./input.mjs";
import { sleep } from "./page.mjs";

const MERGE_RESULT = ".cm-merge-a .cm-content";
const LEAVE_UNSAVED = `(()=>{const d=document.querySelector('dialog[open]');const b=d&&[...d.querySelectorAll('button')].find(x=>x.textContent.trim()==='Leave without saving');if(b)b.click()})()`;
/** The lines of the merge view's result as the editor shows them, as an expression of the page. */
export const MERGE_RESULT_LINES = "[...document.querySelectorAll('.cm-merge-a .cm-line')].map(l=>l.textContent)";
const PROJECT_LINKS = `[...document.querySelectorAll('main section.card button, main section.card a')].map(b=>b.textContent.trim())`;

/** Loads the app at the address `ctxm serve` printed and waits for its navigation. */
export async function openApp(page, address) {
  await page.load(address);
  await page.waitFor("!!document.querySelector('nav')", "the app to load");
}

/** Clicks, then answers the app's question about unsaved changes with "Leave without saving" when it asks. */
export async function clickLeaving(page, label) {
  await page.click(label);
  await leaveUnsaved(page);
}

/** Goes back in history, as the app has no Back button, leaving unsaved changes when asked. */
export async function backLeaving(page) {
  await page.back();
  await leaveUnsaved(page);
}

async function leaveUnsaved(page) {
  await page.evaluate(LEAVE_UNSAVED);
  await sleep(200);
}

/** @returns {Promise<string[]>} the projects screen's links, each a project's path as shown */
export function projectLinks(page) {
  return page.evaluate(PROJECT_LINKS);
}

/** Opens the merge view by the button with this label (`resolve <file>`) and waits for its editors. */
export async function openConflict(page, label) {
  await clickLeaving(page, label);
  await page.waitFor(`!!document.querySelector('${MERGE_RESULT}')`, "the merge view");
  await sleep(500);
}

/** Replaces the merge view's result by typing the lines. */
export async function typeMergeResult(page, lines) {
  await selectMergeResult(page);
  await typeLines(page, lines);
}

/** Replaces the merge view's result by one insertion of the whole text. */
export async function insertMergeResult(page, text) {
  await selectMergeResult(page);
  await insertText(page, text);
}

/** Focuses the merge view's result and selects all of it. */
export async function selectMergeResult(page) {
  await page.evaluate(`document.querySelector('${MERGE_RESULT}').focus()`);
  await selectAll(page);
}

/** @returns {Promise<string[]>} the lines of the merge view's result as the editor shows them */
export function mergeResultLines(page) {
  return page.evaluate(MERGE_RESULT_LINES);
}
