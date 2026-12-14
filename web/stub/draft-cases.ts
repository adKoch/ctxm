// The stub's project with several templates and the project's own layer (REQ-009, contract 0.6.0, and 0.7.0's
// `clashes`): its status, update and draft are the contract's `severalTemplates` and `addingNix` examples, under a path of the stub's own, plus the
// draft's cases the example lacks: a line of a linked template not in the draft's list, hostile content, a withheld
// file. Both plans read two versions of a template (`clash-cases.ts`).

import type { DraftPreview, PreviewedFile } from "../src/lib/api/draft-types.ts";
import type { Incoming, ProjectStatus, TemplateInstance } from "../src/lib/api/types.ts";
import { twoVersionsClashes } from "./clash-cases.ts";
import type { ContractExamples } from "./examples.ts";
import { HOSTILE_CONTENT, label } from "./names.ts";
import { COMMIT, type StubFile, type StubProject } from "./project-cases.ts";
import { diffLines } from "./resolution.ts";

/** A registered project with game-code and nix, own files and a draft. */
export const SEVERAL = "/home/me/shooter";
/** A registered project applying two preset instances of `agent` (`agent(claude)` and `agent(codex)`). */
export const MULTI = "/home/me/multi";
/** A file of the stub's draft: a linked template's heading, then the project's own hostile lines. */
export const DRAFT_HOSTILE_FILE = "rules.md";
/** The template `game-code` links to; it writes a line of the draft but is not one of its templates. */
export const LINKED_TEMPLATE = "claude-base";

export function severalTemplatesProject(examples: ContractExamples): StubProject {
  const status = examples.of("getProjectStatus", "200", "severalTemplates") as ProjectStatus;
  const incoming = examples.of("getIncoming", "200", "severalTemplates") as Incoming;
  const clashes = twoVersionsClashes(examples);
  return {
    presence: "present",
    templates: status.templates.map((template) => template.name.raw),
    files: new Map(status.files.map((file) => [file.path.raw, stubFile(file)])),
    incoming: { ...incoming, project: label(SEVERAL), clashes: clashes.incoming },
    draft: { ...draftOf(examples), clashes: clashes.draft },
  };
}

/** A multi-instance project fixture (`agent(claude)` and `agent(codex)`) for contract 0.8.0. */
export function multiInstanceProject(examples: ContractExamples): StubProject {
  const status = examples.of("getProjectStatus", "200", "presetInstances") as ProjectStatus;
  const instances: TemplateInstance[] = status.templates.map((applied) => ({
    template: applied.name,
    presets: applied.presets,
    label: applied.label,
  }));
  const labels = instances.map((instance) => instance.label);
  const incoming: Incoming = {
    project: label(MULTI),
    template: labels[0] ?? label("agent(claude)"),
    templates: labels,
    instances,
    source: "local",
    fromCommit: COMMIT,
    toCommit: COMMIT,
    upToDate: true,
    planId: "1".repeat(64),
    codeRunningChanges: 0,
    conflictedFiles: 0,
    files: [],
    lines: [],
    clashes: { state: "read", groups: [] },
  };
  return {
    presence: "present",
    // Registry registrations are keyed by bare template name (`listProjects`), while `instances` holds every applied
    // preset instance for `getProjectStatus`.
    templates: [...new Set(instances.map((instance) => instance.template.raw))],
    instances,
    files: new Map(status.files.map((file) => [file.path.raw, stubFile(file)])),
    incoming,
  };
}

function stubFile(file: ProjectStatus["files"][number]): StubFile {
  return {
    templates: file.templates.map((template) => template.raw),
    own: file.own,
    state: file.state,
    reason: file.reason,
    onDisk: "",
    rendered: "",
    conflicted: false,
    executable: false,
    marks: [],
  };
}

function draftOf(examples: ContractExamples): DraftPreview {
  const draft = examples.of("getDraftPreview", "200", "addingNix") as DraftPreview;
  return { ...draft, project: label(SEVERAL), files: [...draft.files, hostileFile(), withheldFile()] };
}

function hostileFile(): PreviewedFile {
  const text = `# Linked\n${HOSTILE_CONTENT}`;
  const ownLines = HOSTILE_CONTENT.split("\n").slice(0, -1).length;
  return {
    ...createdFile(DRAFT_HOSTILE_FILE),
    content: { encoding: "utf-8", text },
    lineSources: [
      { origin: "template", template: label(LINKED_TEMPLATE) },
      ...Array.from({ length: ownLines }, () => ({ origin: "own" as const })),
    ],
    diff: diffLines(DRAFT_HOSTILE_FILE, null, text),
  };
}

function withheldFile(): PreviewedFile {
  return { ...createdFile(".env"), withheld: true };
}

function createdFile(path: string): PreviewedFile {
  return {
    path: label(path),
    change: "create",
    mergeType: "replace",
    executable: false,
    conflicted: false,
    marks: [],
    warnings: [],
    withheld: false,
    managed: true,
    content: null,
    lineSources: [],
    diff: [],
  };
}
