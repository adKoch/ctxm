// Every screen's address, in the fragment (`#/project/<path>/local-diff`, `/incoming`, `/draft`): the server serves the page only at `/`,
// so a reload of any screen asks it for the same page (REQ-002 §2.1). An address holds raw names only, each one
// segment (`encodeURIComponent`, so a `/` in a name is `%2F`); the Labels a screen shows are the server's, looked up
// again when an address is opened (`screenOf`, `routes-lookup.ts`), never taken from the address. The token is never
// part of one.

import type { Label } from "./api/types";
import type { Screen } from "./navigation";

/** What an address names, by raw strings, before the server is asked for it. */
export type Route =
  | { kind: "library" }
  | { kind: "compose" }
  | { kind: "projects" }
  /** `version`: an earlier version, read-only; none for the latest. */
  | { kind: "template"; name: string; version?: string }
  | { kind: "preview"; name: string }
  | { kind: "new-template" }
  | { kind: "edit-template"; name: string }
  | { kind: "fragment"; path: string }
  | { kind: "project"; project: string }
  | { kind: "local-diff"; project: string }
  | { kind: "incoming"; project: string }
  | { kind: "draft"; project: string }
  | { kind: "conflict"; project: string; file: string };

/** The address (a fragment, `#/…`) of a screen. */
export function addressOf(screen: Screen | Route): string {
  switch (screen.kind) {
    case "library":
    case "compose":
    case "projects":
    case "new-template":
      return `#/${screen.kind}`;
    case "template":
      return templateAddress(screen);
    case "preview":
      return `#/template/${segment(screen.name)}/preview`;
    case "edit-template":
      return `#/template/${segment(screen.name)}/edit`;
    case "fragment":
      return `#/fragment/${segment(screen.path)}`;
    case "project":
      return `#/project/${segment(screen.project)}`;
    case "local-diff":
    case "incoming":
    case "draft":
      return `#/project/${segment(screen.project)}/${screen.kind}`;
    case "conflict":
      return `#/project/${segment(screen.project)}/conflict/${segment(screen.file)}`;
  }
}

/** The latest version has the template's own address; an earlier one adds `/version/<version>`. */
function templateAddress(screen: { name: string | Label; version?: string }): string {
  const own = `#/template/${segment(screen.name)}`;
  return screen.version === undefined ? own : `${own}/version/${segment(screen.version)}`;
}

function segment(name: string | Label): string {
  return encodeURIComponent(typeof name === "string" ? name : name.raw);
}

/** What an address (`location.hash`) names; `null` when it names no screen. No address is the library. */
export function routeAt(address: string): Route | null {
  if (address === "" || address === "#" || address === "#/") {
    return { kind: "library" };
  }
  const parts = address.startsWith("#/") ? segmentsOf(address.slice(2)) : null;
  return parts === null || parts.length > 4 ? null : routeOfSegments(parts);
}

/** The decoded segments; `null` for an empty one or a `%` that starts no UTF-8 sequence (no name of ours). */
function segmentsOf(path: string): string[] | null {
  try {
    const parts = path.split("/").map(decodeURIComponent);
    return parts.includes("") ? null : parts;
  } catch {
    return null;
  }
}

function routeOfSegments([kind, name, rest, file]: string[]): Route | null {
  if (name === undefined) {
    return isPlainKind(kind) ? { kind } : null;
  }
  if (kind === "template") {
    return templateRoute(name, rest, file);
  }
  if (kind === "project") {
    return projectRoute(name, rest, file);
  }
  return kind === "fragment" && rest === undefined ? { kind: "fragment", path: name } : null;
}

/** A screen whose address holds no name. */
function isPlainKind(kind: string | undefined): kind is "library" | "compose" | "projects" | "new-template" {
  return kind === "library" || kind === "compose" || kind === "projects" || kind === "new-template";
}

function templateRoute(name: string, rest: string | undefined, version: string | undefined): Route | null {
  if (rest === "version") {
    return version === undefined ? null : { kind: "template", name, version };
  }
  if (version !== undefined) {
    return null;
  }
  if (rest === undefined) {
    return { kind: "template", name };
  }
  if (rest === "edit") {
    return { kind: "edit-template", name };
  }
  return rest === "preview" ? { kind: "preview", name } : null;
}

function projectRoute(project: string, rest: string | undefined, file: string | undefined): Route | null {
  if (rest === undefined) {
    return { kind: "project", project };
  }
  if (rest === "conflict") {
    return file === undefined ? null : { kind: "conflict", project, file };
  }
  return file === undefined && isProjectPart(rest) ? { kind: rest, project } : null;
}

/** A project's screen whose address adds one fixed word to the project's. */
function isProjectPart(rest: string): rest is "local-diff" | "incoming" | "draft" {
  return rest === "local-diff" || rest === "incoming" || rest === "draft";
}
