// Walks the library and the projects, then resolves the three conflicts of `game` in the merge view: by typing
// (a CRLF file), by the revert arrows (a tab-indented file), and after a review that went stale. Checks the page's
// CSP on the way: a control violation must be reported, and no other. The log holds every screen's text.

import { join } from "node:path";
import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { emptyLibrary } from "../fixtures/root.mjs";
import { sleep } from "../lib/page.mjs";
import { backLeaving, clickLeaving, openApp, openConflict, projectLinks, typeMergeResult } from "../lib/screens.mjs";
import { expectNoCspViolation, expectOnlyTheControlReported, expectTheControlViolation } from "./steps/csp.mjs";

export const mergeConflicts = {
  name: "merge-conflicts",
  inDefaultRun: true,
  fixtures: [emptyLibrary, conflictedProjects],
  drive,
};

const MERGE_VIEW_LAYOUT = `(()=>{const r=s=>{const e=document.querySelector(s);if(!e)return null;const b=e.getBoundingClientRect();return [Math.round(b.x),Math.round(b.y),Math.round(b.width),Math.round(b.height)]};return {merge:r('.merge'),a:r('.cm-merge-a'),b:r('.cm-merge-b'),gutterA:r('.cm-merge-a .cm-gutters'),changed:document.querySelectorAll('.cm-changedLine').length,revert:document.querySelectorAll('.cm-merge-revert button').length,tab:getComputedStyle(document.querySelector('.cm-merge-a .cm-content')).tabSize,textA:document.querySelector('.cm-merge-a .cm-content').innerText,textB:document.querySelector('.cm-merge-b .cm-content').innerText}})()`;
const PRESS_REVERT_ARROWS = `(()=>{const bs=[...document.querySelectorAll('.cm-merge-revert button')];bs.reverse().forEach(b=>b.dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true,button:0})));return bs.length})()`;
const MERGE_RESULT_TEXT = "document.querySelector('.cm-merge-a .cm-content').innerText";
const TEMPLATE_SIDE_OF_TABS = "a\n\tb LIB\n\t\tc\n";
const CHANGED_BEHIND_THE_PAGE = "changed behind the page\n";
const RESPONSE_HEADERS = `fetch(location.pathname).then(r=>[...r.headers].map(h=>h.join(': ')).join('\\n'))`;

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  await expectTheControlViolation(visit);
  visit.report.log(`HEADERS:\n${await visit.page.evaluate(RESPONSE_HEADERS)}`);
  await walkTheLibrary(visit);
  await walkTheProjects(visit);
  await resolveByTyping(visit);
  await resolveByRevertArrows(visit);
  await resolveAfterStaleReview(visit);
  await expectNoCspViolation(visit);
  expectOnlyTheControlReported(visit);
  expectNoConflictLeft(visit);
}

/** @param {import("../lib/visit.mjs").Visit} visit */
async function walkTheLibrary(visit) {
  await visit.show("library");
  await visit.shot("01-library");
  await clickLeaving(visit.page, "rust");
  await visit.show("template rust");
  await clickLeaving(visit.page, "Compose");
  await visit.show("compose");
}

/** @param {import("../lib/visit.mjs").Visit} visit */
async function walkTheProjects(visit) {
  await clickLeaving(visit.page, "Projects");
  await visit.show("projects");
  await visit.shot("02-projects");
  const links = await projectLinks(visit.page);
  await showProject(visit, links, "site");
  await clickLeaving(visit.page, "Projects");
  await showProject(visit, links, "game");
}

/**
 * Opens the project and shows its status, its local diff and its incoming changes, ending on its status.
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {string[]} links
 * @param {string} name
 */
async function showProject(visit, links, name) {
  await clickLeaving(visit.page, /** @type {string} */ (links.find((link) => link.endsWith(`/${name}`))));
  await visit.show(`${name} status`);
  await visit.shot(`03-${name}-status`);
  for (const view of ["Local diff", "Incoming changes"]) {
    await clickLeaving(visit.page, view);
    await visit.show(`${name}: ${view}`);
    await backLeaving(visit.page);
  }
}

/**
 * win.txt has CRLF line ends; the lines are typed with Enter between them.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function resolveByTyping(visit) {
  await openConflict(visit.page, "resolve win.txt");
  await visit.shot("04-merge-win");
  visit.report.log("merge view:", JSON.stringify(await visit.page.evaluate(MERGE_VIEW_LAYOUT)));
  await typeMergeResult(visit.page, ["one", "two RESOLVED", "three", ""]);
  await sleep(300);
  await visit.shot("05-merge-win-edited");
  await reviewAndConfirm(visit, "win.txt");
  await expectText(visit, "Resolved win.txt; 2 conflicts left.");
}

/**
 * The revert arrows act on `mousedown`; a script's click does nothing. Each takes the template's side of a chunk.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function resolveByRevertArrows(visit) {
  await openConflict(visit.page, "resolve tabs.txt");
  const arrows = await visit.page.evaluate(PRESS_REVERT_ARROWS);
  const reverted = await visit.page.becomes(
    `${MERGE_RESULT_TEXT}.startsWith(${JSON.stringify(TEMPLATE_SIDE_OF_TABS)})`,
  );
  visit.report.log("merge result after the arrows:", JSON.stringify(await visit.page.evaluate(MERGE_RESULT_TEXT)));
  visit.report.expect(reverted, `${arrows} revert arrows gave the template's side`);
  await visit.shot("06-merge-tabs-reverted");
  await reviewAndConfirm(visit, "tabs.txt");
  await expectText(visit, "Resolved tabs.txt; 1 conflict left.");
}

/**
 * The file changes on disk between the review and the confirmation: the server must refuse and write nothing.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function resolveAfterStaleReview(visit) {
  await openConflict(visit.page, "resolve CLAUDE.md");
  await typeMergeResult(visit.page, ["# Rules", "", "Be merged.", ""]);
  await sleep(200);
  await clickLeaving(visit.page, "Review the resolution");
  visit.root.write(join("game", "CLAUDE.md"), CHANGED_BEHIND_THE_PAGE);
  await clickLeaving(visit.page, "Confirm and resolve");
  await expectText(visit, "nothing was written");
  await visit.show("stale confirm (file changed after review)");
  await visit.shot("07-stale");
  visit.report.expect(
    visit.root.read(join("game", "CLAUDE.md")) === CHANGED_BEHIND_THE_PAGE,
    "the refused confirmation left the file as it was changed",
  );
  await clickLeaving(visit.page, "Review again");
  await confirmShownReview(visit, "CLAUDE.md");
  await expectText(visit, "Resolved CLAUDE.md; 0 conflicts left.");
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {string} file */
async function reviewAndConfirm(visit, file) {
  await clickLeaving(visit.page, "Review the resolution");
  await confirmShownReview(visit, file);
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {string} file */
async function confirmShownReview(visit, file) {
  await visit.show(`review ${file}`);
  await clickLeaving(visit.page, "Confirm and resolve");
  await visit.show(`after resolve ${file}`);
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {string} words */
async function expectText(visit, words) {
  visit.report.expect(await visit.page.shows(words), `the page says "${words}"`);
}

/**
 * The resolutions reached the project: `ctxm status` ends with 0 only when no file is conflicted.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
function expectNoConflictLeft(visit) {
  const status = visit.root.ctxm("game", ["status"]);
  visit.report.log(`\nctxm status of game:\n${status}`);
  visit.report.expect(!status.includes("conflicted"), "ctxm status lists no conflicted file in game");
}
