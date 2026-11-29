// A template's versions (REQ-010 §2.7; .claude/rules/web-ui.md rules 7 and 11): ArrowDown on the version selector
// opens each release at its own address and the selector keeps the focus; a reload, back and forward come to the
// version with the selector and the page showing it; after Stay on the leave question the selector shows the version
// the page still shows. On the hostile template, whose target's NBSP shows escaped on every version.

import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { hostileProject } from "../fixtures/hostile.mjs";
import { focus, insertText, press } from "../lib/input.mjs";
import { openApp, openScreen, SCREEN_TEXT, shownScreen } from "../lib/screens.mjs";
import { expectNoCspViolation } from "./steps/csp.mjs";
import { RAW_RLO_OR_ZWSP } from "./steps/hostile.mjs";

export const templateVersions = {
  name: "template-versions",
  inDefaultRun: true,
  fixtures: [conflictedProjects, hostileProject],
  drive,
};

const LATEST = { name: "hostile template", address: "#/template/hostile", heading: "Template hostile" };
/** The fixture releases `hostile` at 1.0, then 1.1: the selector lists 1.1 first. */
const RELEASES = ["1.1", "1.0"];
/** The template's target as the page must show it, written here so a fixture that planted nothing fails. */
const SHOWN_TARGET = String.raw`ev\u{a0}il.txt`;
const READ_ONLY = "Released version, read-only";
const TYPED = "typed by the driver";
/** The field labelled Version, found by its label's words as a user finds it. */
const FIELD = `[...document.querySelectorAll('main label')].find(l=>l.querySelector('span')?.textContent==='Version')?.querySelector('select')`;
const SHOWN = `(()=>{const f=${FIELD};return {address:location.hash,chosen:f?.selectedOptions[0]?.textContent??'(no selector)',said:[...document.querySelectorAll('main [role=status]')].map(s=>s.innerText).join(' '),text:${SCREEN_TEXT}}})()`;
const FOCUSED = `(()=>{const f=${FIELD};return !!f&&document.activeElement===f})()`;
const ASKED = "!!document.querySelector('dialog[open]')";
const EDITOR_TEXT = "document.querySelector('main .cm-content')?.innerText??''";

/** @param {string} version @returns {string} the address of the template at a release */
const at = (version) => `${LATEST.address}/version/${version}`;

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  await openScreen(visit.page, LATEST);
  await expectAt(visit, "the template's address", { address: LATEST.address, chosen: "Latest" });
  await visit.page.evaluate(`(${FIELD}).focus()`);
  for (const version of RELEASES) {
    await expectArrowDownOpens(visit, version);
  }
  await visit.page.reload();
  await expectAt(visit, "a reload", { address: at("1.0"), chosen: "1.0" });
  await visit.page.back();
  await expectAt(visit, "back", { address: at("1.1"), chosen: "1.1" });
  await visit.page.back();
  await expectAt(visit, "back again", { address: LATEST.address, chosen: "Latest" });
  await visit.page.forward();
  await expectAt(visit, "forward", { address: at("1.1"), chosen: "1.1" });
  await expectStayKeepsTheLatest(visit);
  await expectNoCspViolation(visit);
}

/**
 * ArrowDown on the focused selector, as a keyboard user changes it, never a focus given again before the key.
 * @param {import("../lib/visit.mjs").Visit} visit @param {string} version the one below the chosen
 */
async function expectArrowDownOpens(visit, version) {
  await press(visit.page, "ArrowDown");
  await expectAt(visit, `ArrowDown on the selector`, { address: at(version), chosen: version });
  visit.report.expect(await visit.page.becomes(FOCUSED), `the selector keeps the focus after opening ${version}`);
}

/**
 * Once the screen has settled: the address, the selector's chosen words and the page's own words agree, and the
 * hostile target shows escaped.
 * @param {import("../lib/visit.mjs").Visit} visit @param {string} how
 * @param {{ address: string, chosen: string }} expected
 */
async function expectAt({ page, report }, how, { address, chosen }) {
  await page.becomes(`location.hash===${JSON.stringify(address)}`);
  await shownScreen(page);
  const shown = await page.evaluate(SHOWN);
  const pageSays = chosen === "Latest" ? !shown.said.includes(READ_ONLY) : shown.said.includes(`Version ${chosen}`);
  report.expect(
    shown.address === address && shown.chosen === chosen && pageSays,
    `${how} comes to ${address}, the selector and the page on ${chosen}; came to ${shown.address}, the selector on ${shown.chosen}`,
  );
  report.expect(
    shown.text.includes(SHOWN_TARGET) && !RAW_RLO_OR_ZWSP.test(shown.text),
    `${how}: the template's target shows escaped (${SHOWN_TARGET}) and no raw RLO or ZWSP`,
  );
}

/**
 * An edited description, a version chosen from the keyboard, then Stay: the page stays on the latest with the edit,
 * and so must the selector.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function expectStayKeepsTheLatest(visit) {
  const { page, report } = visit;
  await openScreen(page, LATEST);
  await page.click("Edit");
  await focus(page, "main .cm-content");
  await insertText(page, TYPED);
  await page.evaluate(`(${FIELD}).focus()`);
  await press(page, "ArrowDown");
  report.expect(await page.becomes(ASKED), "choosing a version with the description edited asks before leaving");
  await page.click("Stay", "document.querySelector('dialog[open]')");
  await page.becomes(`!${ASKED}`);
  const shown = await page.evaluate(SHOWN);
  report.expect(
    shown.address === LATEST.address && shown.chosen === "Latest",
    `after Stay the address and the selector show the latest; the selector shows ${shown.chosen} at ${shown.address}`,
  );
  report.expect((await page.evaluate(EDITOR_TEXT)).includes(TYPED), "after Stay the edit is kept");
}
