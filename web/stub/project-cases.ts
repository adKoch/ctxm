// The stub's registered projects: `/home/me/game` and `/home/me/old-poc` as the contract's examples show them, and a
// project of the stub's own with a hostile path holding the cases the examples lack: hostile file names and content,
// a denylisted conflicted file, and a modify/delete conflict of a script. The project with several templates and a
// draft: `draft-cases.ts`.

import type { DraftPreview } from "../src/lib/api/draft-types.ts";
import type {
  ConflictView,
  FileState,
  Incoming,
  LocalDiff,
  Mark,
  ProjectList,
  ProjectStatus,
  ReviewedFile,
  TemplateInstance,
} from "../src/lib/api/types.ts";
import { MULTI, multiInstanceProject, SEVERAL, severalTemplatesProject } from "./draft-cases.ts";
import type { ContractExamples } from "./examples.ts";
import { HOSTILE_CONTENT, label } from "./names.ts";
import { diffLines } from "./resolution.ts";

export const GAME = "/home/me/game";
export const OLD_POC = "/home/me/old-poc";
/** A registered path with a ZWSP, an NBSP and an RLO. */
export const HOSTILE_PROJECT = `/home/me/zero${String.fromCodePoint(0x200b)}width${String.fromCodePoint(0xa0)}pro${String.fromCodePoint(0x202e)}ject`;
/** A conflicted file whose name holds an RLO, in the hostile project. */
export const HOSTILE_FILE = `notes${String.fromCodePoint(0x202e)}dm.txt`;

export const COMMIT = "3f2c1a9e0b7d4c6f8a1e2b3c4d5e6f708192a3b4";
const SCRIPT = "#!/bin/sh\ncargo test --workspace\n";
const MARKED = `${HOSTILE_CONTENT}<<<<<<< ours\nmine\n||||||| original\nbase\n=======\ntheirs\n>>>>>>> theirs\n`;
/** A conflicted file with CRLF line endings and a lone CR in a line, from an LF template, in the hostile project. */
export const CRLF_FILE = "crlf.md";
/**
 * Its content on disk as the core marks it: each side keeps its CRLF lines, every marker line ends in `\n`
 * (wiki: core/formats/conflict-markers.md). Lines 2 to 6 are the conflict.
 */
export const CRLF_MARKED =
  "# Rules\r\n<<<<<<< ours\nmine\r\n=======\ntheirs\r\n>>>>>>> theirs\na lone\rcarriage return\r\n";
/** The template's side: LF line endings. */
export const LF_RENDERED = "# Rules\ntheirs\na lone\rcarriage return\n";

/** A managed file as the stub keeps it. */
export interface StubFile {
  /** Every template writing the file, in the lock's order. */
  templates: string[];
  /** The project's own layer writes it too. */
  own: boolean;
  state: FileState;
  reason: string | null;
  /** The file on disk; null when it is missing. */
  onDisk: string | null;
  /** The template's side of a conflict. */
  rendered: string;
  conflicted: boolean;
  /** The flag the file has on disk, or the one the lock records for a missing file. */
  executable: boolean;
  marks: Mark[];
}

export interface StubProject {
  presence: "present" | "missing";
  templates: string[];
  /** Structured instances when the project applies preset instances; omitted for plain templates. */
  instances?: TemplateInstance[];
  files: Map<string, StubFile>;
  localDiff?: LocalDiff;
  incoming?: Incoming;
  draft?: DraftPreview;
}

/** Every project the stub registers, by raw path. */
export function stubProjects(examples: ContractExamples): Map<string, StubProject> {
  const projects = new Map<string, StubProject>();
  const listed = examples.of("listProjects", "200", "two") as ProjectList;
  for (const project of listed.projects) {
    const templates = project.templates.map((template) => template.raw);
    projects.set(project.path.raw, { presence: project.presence, templates, files: new Map() });
  }
  const game = projects.get(GAME);
  if (game === undefined) {
    throw new Error(`the contract's listProjects example lost ${GAME}`);
  }
  projects.set(GAME, { ...game, ...gameFromExamples(examples) });
  projects.set(HOSTILE_PROJECT, hostileProject());
  projects.set(SEVERAL, severalTemplatesProject(examples));
  projects.set(MULTI, multiInstanceProject(examples));
  return projects;
}

/** The game project's files, diff and update, from the examples of the project operations. */
function gameFromExamples(examples: ContractExamples): Pick<StubProject, "files" | "localDiff" | "incoming"> {
  const status = examples.of("getProjectStatus", "200", "conflicted") as ProjectStatus;
  const view = examples.of("getConflict", "200", "markers") as ConflictView;
  const files = new Map<string, StubFile>();
  for (const file of status.files) {
    const templates = file.templates.map((template) => template.raw);
    const base = { ...plainFile(), templates, own: file.own, state: file.state, reason: file.reason };
    const conflicted = file.state === "conflicted";
    const sides = { onDisk: view.current?.text ?? null, rendered: view.rendered.text, executable: view.executable };
    files.set(file.path.raw, conflicted ? { ...base, ...sides, conflicted, marks: view.marks } : base);
  }
  return {
    files,
    localDiff: examples.of("getLocalDiff", "200", "edited") as LocalDiff,
    incoming: examples.of("getIncoming", "200", "newCommit") as Incoming,
  };
}

function hostileProject(): StubProject {
  const conflicted = { ...plainFile(), state: "conflicted" as const, conflicted: true };
  const files = new Map<string, StubFile>([
    [".env", { ...conflicted, onDisk: "TOKEN=secret\n<<<<<<< ours\n", rendered: "TOKEN=x\n" }],
    ["check.sh", { ...conflicted, onDisk: null, rendered: SCRIPT, executable: true, marks: ["executable", "script"] }],
    [HOSTILE_FILE, { ...conflicted, onDisk: MARKED, rendered: HOSTILE_CONTENT }],
    [CRLF_FILE, { ...conflicted, onDisk: CRLF_MARKED, rendered: LF_RENDERED }],
  ]);
  return { presence: "present", templates: ["rust"], files, localDiff: hostileDiff(), incoming: hostileIncoming() };
}

function hostileDiff(): LocalDiff {
  return {
    project: label(HOSTILE_PROJECT),
    files: [
      { path: label(".env"), state: "conflicted", withheld: true, lines: [] },
      {
        path: label(HOSTILE_FILE),
        state: "conflicted",
        withheld: false,
        lines: diffLines(HOSTILE_FILE, HOSTILE_CONTENT, MARKED),
      },
    ],
    unreadable: [],
    cli: { code: 0, meaning: "success" },
  };
}

/** Nothing new in the library: the files still marked conflicted are listed. */
function hostileIncoming(): Incoming {
  return {
    project: label(HOSTILE_PROJECT),
    template: label("rust"),
    templates: [label("rust")],
    instances: [{ template: label("rust"), presets: [], label: label("rust") }],
    source: "local",
    fromCommit: COMMIT,
    toCommit: COMMIT,
    upToDate: true,
    planId: "0".repeat(64),
    codeRunningChanges: 0,
    conflictedFiles: 4,
    files: [
      { ...stillConflicted(".env"), withheld: true },
      stillConflicted("check.sh"),
      stillConflicted(HOSTILE_FILE),
      stillConflicted(CRLF_FILE),
    ],
    lines: [],
    clashes: { state: "read", groups: [] },
  };
}

function plainFile(): StubFile {
  return {
    templates: ["rust"],
    own: false,
    state: "unchanged",
    reason: null,
    onDisk: "",
    rendered: "",
    conflicted: false,
    executable: false,
    marks: [],
  };
}

function stillConflicted(path: string): ReviewedFile {
  return {
    path: label(path),
    change: "unchanged",
    mergeType: "replace",
    executable: false,
    conflicted: true,
    marks: [],
    warnings: [],
    withheld: false,
  };
}
