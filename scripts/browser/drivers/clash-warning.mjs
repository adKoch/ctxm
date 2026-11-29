// The clash warning on the real server (REQ-010 d and its amendment 1): the incoming changes and the draft of projects
// whose templates link two versions of `coding` show the card in words, with the release that removes the clash or
// that none does; a library that cannot be read for clashes says so, never "nothing clashes". Each project's folder
// holds the hostile name, shown escaped on each screen.

import { join } from "node:path";
import { CLASH_PROJECTS, clashedProjects } from "../fixtures/clashes.mjs";
import { emptyLibrary } from "../fixtures/root.mjs";
import { openApp, openScreen } from "../lib/screens.mjs";
import { expectNoCspViolation, expectNothingReported } from "./steps/csp.mjs";
import { expectShownEscaped } from "./steps/hostile.mjs";

export const clashWarning = {
  name: "clash-warning",
  inDefaultRun: true,
  fixtures: [emptyLibrary, clashedProjects],
  drive,
};

const CARD = "document.querySelector('main section[aria-label=\"clash warning\"]')";
const UNREAD = "[...document.querySelectorAll('main [role=status]')].find(s=>s.innerText.includes('clashes not read'))";
const REPLACED = "coding: version 2.0 is replaced by version 3.0, which is linked later";
const ENTRY = "coding/c.md → C.md";

/**
 * @typedef {object} ClashCase
 * @property {string} name the screen, for the verdicts
 * @property {string} project its folder under the root
 * @property {"incoming" | "draft"} part
 * @property {string} heading how its title starts
 * @property {"card" | "unread"} shows the card, or the note that the clashes were not read
 * @property {string[]} words what it must say
 */

/** @type {ClashCase[]} */
const CASES = [
  {
    name: "incoming changes",
    project: CLASH_PROJECTS.incoming,
    part: "incoming",
    heading: "Incoming changes for ",
    shows: "card",
    words: [REPLACED, ENTRY, "No newer release removes this clash."],
  },
  {
    name: "draft",
    project: CLASH_PROJECTS.draft,
    part: "draft",
    heading: "Draft for ",
    shows: "card",
    words: [REPLACED, ENTRY, "Moving to lua@1.1 removes it; that release links coding@3.0."],
  },
  {
    name: "incoming changes of a library that lost a release",
    project: CLASH_PROJECTS.unread,
    part: "incoming",
    heading: "Incoming changes for ",
    shows: "unread",
    words: ["The library could not be read to check", "This does not mean nothing clashes."],
  },
];

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  for (const clash of CASES) {
    await expectTheWarning(visit, clash);
  }
  await expectNoCspViolation(visit);
  expectNothingReported(visit);
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {ClashCase} clash */
async function expectTheWarning(visit, clash) {
  const address = `#/project/${encodeURIComponent(join(visit.root.folder, clash.project))}/${clash.part}`;
  await openScreen(visit.page, { name: clash.name, address, heading: clash.heading });
  await visit.show(`clash: ${clash.name}`);
  await visit.shot(`clash-${clash.part}-${clash.shows}`);
  await expectShownEscaped(visit, `the ${clash.name}`);
  const [shown, other] = clash.shows === "card" ? [CARD, UNREAD] : [UNREAD, CARD];
  const said = await visit.page.evaluate(`(${shown})?.innerText??null`);
  const missing = clash.words.filter((words) => !(said ?? "").includes(words));
  visit.report.expect(
    said !== null && missing.length === 0,
    `the ${clash.name} shows the ${clash.shows === "card" ? "clash warning" : "unread note"} in words${
      missing.length > 0 ? `; missing: ${missing.join(" | ")}; said: ${said}` : ""
    }`,
  );
  visit.report.expect(!(await visit.page.evaluate(`!!(${other})`)), `the ${clash.name} shows nothing else of clashes`);
}
