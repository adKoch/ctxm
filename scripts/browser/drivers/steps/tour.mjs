// The screens the addresses, look and keyboard drivers visit: one of each kind, on the root the fixtures below
// make, the hostile project's among them. A new kind of screen, or a new address of one (a template's version), is
// one entry here, with a fixture that makes what it shows
// (wiki/pages/web-ui/checks/browser-drivers/screens-tour/extending.md).

import { join } from "node:path";
import { CLASH_PROJECTS, clashedProjects } from "../../fixtures/clashes.mjs";
import { conflictedProjects } from "../../fixtures/conflicts.mjs";
import { HOSTILE_PROJECT, hostileProject } from "../../fixtures/hostile.mjs";
import { emptyLibrary } from "../../fixtures/root.mjs";

/** What the tour needs on its root, in order. */
export const TOUR_FIXTURES = [emptyLibrary, conflictedProjects, hostileProject, clashedProjects];
export const HOSTILE_SCREEN = "hostile project";

/**
 * Names in the driver's log how many entries of the tour its walk read, and fails a walk that skipped one. The count
 * is compared with the length of the same list, so a tour that lost an entry still passes ("17 of 17").
 * @param {import("../../lib/report.mjs").Report} report
 * @param {number} read how many entries the driver's walk read
 * @param {import("../../lib/screens.mjs").Screen[]} tour
 */
export function expectWholeTourRead(report, read, tour) {
  report.expect(read === tour.length, `${read} of ${tour.length} entries of the tour read`);
}

/**
 * @param {import("../../fixtures/root.mjs").Root} root made by TOUR_FIXTURES
 * @returns {import("../../lib/screens.mjs").Screen[]} in the order of a visit
 */
export function tourOf(root) {
  /** @param {string} folder */
  const project = (folder) => `#/project/${encodeURIComponent(join(root.folder, folder))}`;
  return [
    { name: "library", address: "#/library", heading: "Library" },
    { name: "template page", address: "#/template/rust", heading: "Template rust" },
    { name: "template version", address: "#/template/rust/version/1.0", heading: "Template rust" },
    { name: "preview", address: "#/template/rust/preview", heading: "Preview of rust" },
    { name: "template editor", address: "#/template/rust/edit", heading: "Edit template rust" },
    { name: "new-template editor", address: "#/new-template", heading: "New template" },
    { name: "fragment", address: `#/fragment/${encodeURIComponent("rust/CLAUDE.md")}`, heading: "Fragment rust/" },
    { name: "compose screen", address: "#/compose", heading: "Compose a template" },
    { name: "projects list", address: "#/projects", heading: "Projects" },
    { name: "project", address: project("game"), heading: "Project " },
    { name: "local diff", address: `${project("site")}/local-diff`, heading: "Local diff of " },
    { name: "incoming changes", address: `${project("game")}/incoming`, heading: "Incoming changes for " },
    {
      name: "incoming changes with a clash",
      address: `${project(CLASH_PROJECTS.incoming)}/incoming`,
      heading: "Incoming changes for ",
    },
    {
      name: "incoming changes with clashes not read",
      address: `${project(CLASH_PROJECTS.unread)}/incoming`,
      heading: "Incoming changes for ",
    },
    { name: "draft with a clash", address: `${project(CLASH_PROJECTS.draft)}/draft`, heading: "Draft for " },
    { name: "merge view", address: `${project("game")}/conflict/CLAUDE.md`, heading: "Resolve CLAUDE.md in " },
    { name: HOSTILE_SCREEN, address: project(HOSTILE_PROJECT), heading: "Project " },
    { name: "not-found screen", address: "#/no-such-screen", heading: "Not found" },
  ];
}
