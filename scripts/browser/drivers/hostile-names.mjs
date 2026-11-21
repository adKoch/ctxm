// Names and content holding RLO, ZWSP and NBSP, from a template to the merge view: the page must show them escaped
// (`\u{202e}`), never raw. On the way it previews a template and composes templates, by link and by copy, with
// names the library refuses. The worked example of a second driver: a second fixture, the same steps.

import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { hostileProject } from "../fixtures/hostile.mjs";
import { insertText } from "../lib/input.mjs";
import { sleep } from "../lib/page.mjs";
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

const RAW_RLO_OR_ZWSP = /[‮​]/;
const COMPOSITIONS = [
  { name: "combo-link", follow: true, sources: ["rust", "hostile"] },
  { name: "combo-copy", follow: false, sources: ["hostile", "rust"] },
  { name: ".git", follow: false, sources: ["rust"] },
  { name: "rust", follow: true, sources: ["hostile"] },
  { name: "a b/../c", follow: true, sources: ["rust"] },
];

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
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

async function previewTheTemplate(visit) {
  await clickLeaving(visit.page, "rust");
  await clickLeaving(visit.page, "Preview flattened");
  await visit.show("preview flattened rust");
  await visit.shot("01-preview");
}

/** Composes a template from the sources; `follow` turns every source's Follow toggle on (a link), off is a copy. */
async function compose(visit, { name, follow, sources }) {
  await clickLeaving(visit.page, "Compose");
  await visit.page.evaluate("document.querySelector('input[name=name]').focus()");
  await insertText(visit.page, name);
  for (const source of sources) {
    await clickLeaving(visit.page, `add ${source}`);
  }
  if (follow) {
    await visit.page.evaluate("[...document.querySelectorAll('input[type=checkbox]')].forEach(c=>c.click())");
  }
  await clickLeaving(visit.page, "Review");
  await visit.show(`compose ${JSON.stringify(name)} review`);
  await clickLeaving(visit.page, "Store the template");
  await sleep(400);
  await visit.show(`compose ${JSON.stringify(name)} result`);
}

async function openTheHostileProject(visit) {
  await clickLeaving(visit.page, "Projects");
  await visit.show("projects (hostile path)");
  await expectNoRawCharacter(visit, "the projects screen");
  const links = await projectLinks(visit.page);
  await visit.shot("02-projects-hostile");
  await clickLeaving(
    visit.page,
    links.find((link) => !link.endsWith("/game") && !link.endsWith("/site")),
  );
  await visit.show("hostile project status");
  await expectNoRawCharacter(visit, "the hostile project's status");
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
  await expectNoRawCharacter(visit, "the merge view");
  await typeMergeResult(visit.page, ["line", "fixed", ""]);
  await clickLeaving(visit.page, "Review the resolution");
  await visit.show("hostile review");
  await expectNoRawCharacter(visit, "the review");
  await clickLeaving(visit.page, "Confirm and resolve");
  await visit.show("hostile after resolve");
  await expectNoRawCharacter(visit, "the screen after the resolution");
}

async function expectNoRawCharacter(visit, where) {
  visit.report.expect(!RAW_RLO_OR_ZWSP.test(await visit.page.text()), `${where} shows no raw RLO or ZWSP`);
}
