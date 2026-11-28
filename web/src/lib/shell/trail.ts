// Where a screen sits in the frame (REQ-002 §2.1): the sidebar section it belongs to and the breadcrumb's way to it
// (Projects › game › CLAUDE.md). Names come from the server's Labels, their `shown` form only; a crumb never takes a
// name from the address. A project is named by the last part of its shown path, the whole path in its title.

import type { Label } from "../api/types";
import type { Screen } from "../navigation";
import type { Route } from "../routes";
import type { Missing } from "../routes-lookup";

/** The sidebar's sections, in its order. */
export type Section = "library" | "projects" | "compose";

export const SECTIONS: ReadonlyArray<{ section: Section; word: string; screen: Screen }> = [
  { section: "library", word: "Library", screen: { kind: "library" } },
  { section: "projects", word: "Projects", screen: { kind: "projects" } },
  { section: "compose", word: "Compose", screen: { kind: "compose" } },
];

/** One part of the breadcrumb: a fixed word, or a name in its shown form (`title`: the whole name, when shortened). */
export interface Crumb {
  text: string;
  /** A name from the server (shown form), displayed as names are; a fixed word otherwise. */
  name: boolean;
  title?: string;
  /** The screen it opens; none for a part that names no screen ("Not found"). */
  screen?: Screen;
}

/** The section of a screen, of a route being looked up, or of what an address names that is missing. */
export function sectionOf(at: Screen | Route | Missing | null): Section | null {
  // One case per kind, over 20 lines: split up, the kinds of one section would be apart.
  switch (at?.kind) {
    case "library":
    case "template":
    case "preview":
    case "new-template":
    case "edit-template":
    case "fragment":
    case "missing-template":
    case "missing-fragment":
      return "library";
    case "compose":
      return "compose";
    case "projects":
    case "project":
    case "local-diff":
    case "incoming":
    case "draft":
    case "conflict":
    case "missing-project":
    case "missing-file":
      return "projects";
    default:
      return null;
  }
}

function word(text: string, screen?: Screen): Crumb {
  return { text, name: false, screen };
}

function named(label: Label, screen: Screen): Crumb {
  return { text: label.shown, name: true, screen };
}

/** The last part of a shown path (`/home/me/game` → `game`); the whole path when it has no such part. */
export function lastPart(shown: string): string {
  const parts = shown.split("/").filter((part) => part !== "");
  return parts.at(-1) ?? shown;
}

function projectCrumb(project: Label): Crumb {
  const text = lastPart(project.shown);
  return {
    text,
    name: true,
    title: text === project.shown ? undefined : project.shown,
    screen: { kind: "project", project },
  };
}

/** The breadcrumb of a screen: every part from its section down to it, the last one the screen itself. */
export function trailOf(screen: Screen): Crumb[] {
  const library = word("Library", { kind: "library" });
  const projects = word("Projects", { kind: "projects" });
  // One case per screen, over 20 lines: each screen's way reads best in one place.
  switch (screen.kind) {
    case "library":
      return [library];
    case "compose":
      return [word("Compose", screen)];
    case "projects":
      return [projects];
    case "template":
      return [library, named(screen.name, screen)];
    case "preview":
      return [library, named(screen.name, { kind: "template", name: screen.name }), word("Preview", screen)];
    case "new-template":
      return [library, word("New template", screen)];
    case "edit-template":
      return [library, named(screen.name, { kind: "template", name: screen.name }), word("Edit", screen)];
    case "fragment":
      return [library, named(screen.path, screen)];
    case "project":
      return [projects, projectCrumb(screen.project)];
    case "local-diff":
      return [projects, projectCrumb(screen.project), word("Local diff", screen)];
    case "incoming":
      return [projects, projectCrumb(screen.project), word("Incoming changes", screen)];
    case "draft":
      return [projects, projectCrumb(screen.project), word("Draft", screen)];
    case "conflict":
      return [projects, projectCrumb(screen.project), named(screen.file, screen)];
  }
}

/** The breadcrumb while no screen is shown: the section's part, then `last` ("Not found") when given. */
export function sectionTrail(section: Section | null, last?: string): Crumb[] {
  const found = SECTIONS.find((candidate) => candidate.section === section);
  const first = found === undefined ? [] : [word(found.word, found.screen)];
  return last === undefined ? first : [...first, word(last)];
}
