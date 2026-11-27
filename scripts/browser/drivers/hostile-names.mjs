// Names and content holding RLO, ZWSP and NBSP, from a template to the merge view: the page must show them escaped
// (`\u{202e}`), never raw. On the way it previews a template and composes templates, by link and by copy, and with
// names the library refuses. The worked example of a second driver: a second fixture, the same steps.

import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { HOSTILE_PROJECT, hostileProject } from "../fixtures/hostile.mjs";
import { setField } from "../lib/input.mjs";
import {
  backLeaving,
  clickLeaving,
  mergeResultLines,
  openApp,
  openConflict,
  projectLinks,
  typeMergeResult,
} from "../lib/screens.mjs";
import { expectNoCspViolation, expectNothingReported } from "./steps/csp.mjs";

export const hostileNames = {
  name: "hostile-names",
  inDefaultRun: true,
  fixtures: [conflictedProjects, hostileProject],
  drive,
};

// Escape sequences, never the characters themselves: an editor or a formatter cannot drop what it cannot see.
const RAW_RLO_OR_ZWSP = /[\u202E\u200B]/;
/** What the fixture plants; `raw` marks the ones the page must never show as they are. */
const HOSTILE_CHARACTERS = [
  { name: "RLO", codePoint: 0x202e, raw: true },
  { name: "ZWSP", codePoint: 0x200b, raw: true },
  { name: "NBSP", codePoint: 0xa0, raw: false },
];
/** The hostile project's folder as the UI must show it; written here, not derived, so a fixture that planted
 * nothing makes it fail. */
const SHOWN_PROJECT = String.raw`ho\u{202e}st\u{200b}d\u{a0}ir`;
/** The hostile file's content as the merge view and the review must show it, written here like SHOWN_PROJECT. */
const SHOWN_CONTENT = [String.raw`base\u{202e}base`, String.raw`local\u{200b}`];
/** @type {{ name: string, follow: boolean, sources: string[], refusal?: string }[]} */
const COMPOSITIONS = [
  { name: "combo-link", follow: true, sources: ["rust", "hostile"] },
  { name: "combo-copy", follow: false, sources: ["hostile", "rust"] },
  { name: ".git", follow: false, sources: ["rust"], refusal: "invalid-name" },
  { name: "rust", follow: true, sources: ["hostile"], refusal: "template-exists" },
  { name: "a b/../c", follow: true, sources: ["rust"], refusal: "invalid-name" },
];

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  expectTheFixtureHostile(visit);
  await openApp(visit.page, visit.address);
  await previewTheTemplate(visit);
  for (const composition of COMPOSITIONS) {
    await compose(visit, composition);
  }
  await clickLeaving(visit.page, "Library");
  await visit.show("library after composing");
  await openTheHostileProject(visit);
  await resolveTheHostileFile(visit);
  await expectNoCspViolation(visit);
  expectNothingReported(visit);
}

/** The control, one verdict per character: the fixture's name holds it, and the raw-character test sees it. */
function expectTheFixtureHostile({ report }) {
  for (const { name, codePoint, raw } of HOSTILE_CHARACTERS) {
    const character = String.fromCodePoint(codePoint);
    const seen = !raw || RAW_RLO_OR_ZWSP.test(character);
    const what = raw ? `${name}, and the raw-character test sees it` : name;
    report.expect(HOSTILE_PROJECT.includes(character) && seen, `the fixture's project name holds ${what}`);
  }
}

async function previewTheTemplate(visit) {
  await clickLeaving(visit.page, "rust");
  await clickLeaving(visit.page, "Preview flattened");
  await visit.show("preview flattened rust");
  await visit.shot("01-preview");
}

/**
 * Composes a template from the sources; `follow` turns every source's Follow toggle on (a link), off is a copy.
 * @param {import("../lib/visit.mjs").Visit} visit @param {(typeof COMPOSITIONS)[number]} composition
 */
async function compose(visit, { name, follow, sources, refusal }) {
  await clickLeaving(visit.page, "Compose");
  await setField(visit.page, "input[name=name]", name);
  const field = await visit.page.evaluate("document.querySelector('input[name=name]').value");
  visit.report.expect(field === name, `the name field holds exactly ${JSON.stringify(name)}`);
  for (const source of sources) {
    await clickLeaving(visit.page, `add ${source}`);
  }
  if (follow) {
    await visit.page.evaluate("[...document.querySelectorAll('input[type=checkbox]')].forEach(c=>c.click())");
  }
  await clickLeaving(visit.page, "Review");
  await visit.show(`compose ${JSON.stringify(name)} review`);
  const before = libraryState(visit.root);
  await clickLeaving(visit.page, "Store the template");
  await expectStoredOrRefused(visit, { name, refusal, before });
  await visit.show(`compose ${JSON.stringify(name)} result`);
}

async function expectStoredOrRefused(visit, { name, refusal, before }) {
  const said = refusal ?? `Stored template ${name} `;
  visit.report.expect(await visit.page.shows(said), `composing ${JSON.stringify(name)}: the page says "${said}"`);
  if (refusal) {
    visit.report.expect(libraryState(visit.root) === before, `the refused ${JSON.stringify(name)} stored nothing`);
  }
}

/** The library's commit and its uncommitted changes: a refused composition changes neither. */
function libraryState(root) {
  return root.git("rev-parse", "HEAD") + root.git("status", "--porcelain");
}

async function openTheHostileProject(visit) {
  await clickLeaving(visit.page, "Projects");
  await visit.show("projects (hostile path)");
  await expectShownEscaped(visit, "the projects screen");
  const links = await projectLinks(visit.page);
  await visit.shot("02-projects-hostile");
  await clickLeaving(
    visit.page,
    links.find((link) => !link.endsWith("/game") && !link.endsWith("/site")),
  );
  await visit.show("hostile project status");
  await expectShownEscaped(visit, "the hostile project's status");
  for (const view of ["Local diff", "Incoming changes"]) {
    await clickLeaving(visit.page, view);
    await visit.show(`hostile: ${view}`);
    await backLeaving(visit.page);
  }
}

async function resolveTheHostileFile(visit) {
  const label = await visit.page.evaluate(
    "[...document.querySelectorAll('button')].map(b=>b.getAttribute('aria-label')||'').find(l=>l.startsWith('resolve '))",
  );
  visit.report.log("resolve button label:", JSON.stringify(label));
  await openConflict(visit.page, label);
  await visit.shot("03-hostile-merge");
  visit.report.log("merge result lines:", JSON.stringify(await mergeResultLines(visit.page)));
  await expectShownEscaped(visit, "the merge view", SHOWN_CONTENT);
  await typeMergeResult(visit.page, ["line", "fixed", ""]);
  await clickLeaving(visit.page, "Review the resolution");
  await visit.show("hostile review");
  await expectShownEscaped(visit, "the review", SHOWN_CONTENT);
  await clickLeaving(visit.page, "Confirm and resolve");
  await visit.show("hostile after resolve");
  await expectShownEscaped(visit, "the screen after the resolution");
}

/** The escaped name must be there first, so a screen the hostile text never reached cannot pass. */
async function expectShownEscaped(visit, where, content = []) {
  visit.report.expect(await visit.page.shows(SHOWN_PROJECT), `${where} shows the project's name escaped`);
  for (const text of content) {
    visit.report.expect(await visit.page.shows(text), `${where} shows the file's content escaped: ${text}`);
  }
  visit.report.expect(!RAW_RLO_OR_ZWSP.test(await visit.page.text()), `${where} shows no raw RLO or ZWSP`);
}
