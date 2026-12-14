// The stub's project operations, answered as the server answers them: the registry first, then the denylist, the
// lock and the conflicted flag; a resolution is written only when its plan identifier is the reviewed one.

import type { ConflictView, ProjectList, ProjectStatus, Resolved } from "../src/lib/api/types.ts";
import { unreadClashes } from "./clash-cases.ts";
import type { ContractExamples } from "./examples.ts";
import { isDenylisted, label, refusal, type StubResponse, shownOf } from "./names.ts";
import { COMMIT, type StubFile, type StubProject, stubProjects } from "./project-cases.ts";
import { firstMarker, markersLeft, type ResolutionBody, reviewOf, withExampleLines } from "./resolution.ts";

type Answer = (project: StubProject, file: StubFile) => StubResponse;

export class StubProjects {
  readonly #examples: ContractExamples;
  readonly #projects: Map<string, StubProject>;
  /** The refusal the next `resolveConflict` meets after its checks, as a failing write would give. */
  #nextWriteFailure: StubResponse | undefined;

  constructor(examples: ContractExamples) {
    this.#examples = examples;
    this.#projects = stubProjects(examples);
  }

  list(): ProjectList {
    const paths = [...this.#projects.keys()].sort();
    const projects = paths.map((path) => {
      const { templates, presence } = this.#projects.get(path) as StubProject;
      return { path: label(path), templates: templates.map(label), presence };
    });
    return { projects };
  }

  status(raw: string): StubResponse {
    return this.#present(raw, (project) => ({ status: 200, body: statusOf(raw, project) }));
  }

  localDiff(raw: string): StubResponse {
    const none = { project: label(raw), files: [], unreadable: [], cli: { code: 0, meaning: "success" } };
    return this.#present(raw, (project) => ({ status: 200, body: project.localDiff ?? none }));
  }

  incoming(raw: string): StubResponse {
    return this.#present(raw, (project) =>
      project.incoming === undefined
        ? refusal(422, "plan-refused", "the stub has no update for this project")
        : { status: 200, body: project.incoming },
    );
  }

  draftPreview(raw: string): StubResponse {
    return this.#present(raw, (project) =>
      project.draft === undefined
        ? refusal(
            409,
            "no-draft",
            `there is no draft in \`${shownOf(raw)}\`; start one with \`ctxm draft add <template>\``,
          )
        : { status: 200, body: project.draft },
    );
  }

  conflict(raw: string, path: string): StubResponse {
    return this.#present(raw, (project) => this.#denied(path) ?? this.#conflicted(project, path, viewOf(raw, path)));
  }

  planResolution(body: ResolutionBody): StubResponse {
    return this.#reviewed(body, (project, file) => ({ status: 200, body: this.#review(body, project, file) }));
  }

  resolve(body: ResolutionBody): StubResponse {
    return this.#reviewed(body, (project, file) => {
      if (body.planId !== this.#review(body, project, file).planId) {
        return { status: 409, body: this.#examples.of("resolveConflict", "409", "planChanged") };
      }
      const failure = this.#nextWriteFailure;
      this.#nextWriteFailure = undefined;
      return failure ?? write(body, project, file);
    });
  }

  /** Changes a file on disk, as the user's editor would between a review and its confirmation. */
  editOnDisk(project: string, path: string, text: string | null): void {
    const file = this.#projects.get(project)?.files.get(path);
    if (file === undefined) {
      throw new Error(`the stub has no file ${path} in ${project}`);
    }
    file.onDisk = text;
  }

  /** Makes the next `resolveConflict` that passes its checks fail with this refusal, writing nothing. */
  failNextWrite(response: StubResponse): void {
    this.#nextWriteFailure = response;
  }

  /** Makes the project's plans answer that their clashes could not be read, as after a library that failed. */
  loseClashes(project: string): void {
    const found = this.#projects.get(project);
    if (found?.incoming === undefined || found.draft === undefined) {
      throw new Error(`the stub has no update and draft for ${project}`);
    }
    const unread = unreadClashes(this.#examples);
    found.incoming = { ...found.incoming, clashes: unread.incoming };
    found.draft = { ...found.draft, clashes: unread.draft };
  }

  #present(raw: string, then: (project: StubProject) => StubResponse): StubResponse {
    const project = this.#projects.get(raw);
    if (project === undefined) {
      return refusal(404, "not-registered", `\`${shownOf(raw)}\` is not a registered project`);
    }
    if (project.presence === "missing") {
      return refusal(409, "missing", `the project folder \`${shownOf(raw)}\` is missing`);
    }
    return then(project);
  }

  /** A denylisted path's content is never sent or accepted. */
  #denied(path: string): StubResponse | undefined {
    return isDenylisted(path) ? { status: 403, body: this.#examples.of("getConflict", "403", "denied") } : undefined;
  }

  #conflicted(project: StubProject, path: string, then: Answer): StubResponse {
    const file = project.files.get(path);
    if (file === undefined) {
      return refusal(404, "not-listed", `\`${shownOf(path)}\` is not a file ctxm manages in this project`);
    }
    if (!file.conflicted) {
      return refusal(409, "not-conflicted", `\`${shownOf(path)}\` is not conflicted`);
    }
    return then(project, file);
  }

  #reviewed(body: ResolutionBody, then: Answer): StubResponse {
    return this.#present(body.project, (project) => {
      const denied = body.content === undefined ? undefined : this.#denied(body.file);
      return (
        denied ?? this.#conflicted(project, body.file, (_, file) => markersLeft(body, file) ?? then(project, file))
      );
    });
  }

  #review(body: ResolutionBody, project: StubProject, file: StubFile) {
    return withExampleLines(reviewOf(body, file, conflictedCount(project) - 1), body, this.#examples);
  }
}

function viewOf(raw: string, path: string): Answer {
  return (_, file) => {
    const view: ConflictView = {
      project: label(raw),
      path: label(path),
      current: file.onDisk === null ? null : { encoding: "utf-8", text: file.onDisk },
      rendered: { encoding: "utf-8", text: file.rendered },
      executable: file.executable,
      marks: file.marks,
      firstMarker: file.onDisk === null ? null : firstMarker(file.onDisk),
    };
    return { status: 200, body: view };
  };
}

/** Writes the resolution: the content when given, and the flag cleared. */
function write(body: ResolutionBody, project: StubProject, file: StubFile): StubResponse {
  if (body.content !== undefined) {
    file.onDisk = body.content.text;
  }
  file.conflicted = false;
  file.state = file.onDisk === null ? "missing" : file.onDisk === file.rendered ? "unchanged" : "modified";
  const left = conflictedCount(project);
  const resolved: Resolved = { path: label(body.file), conflictsLeft: left, cli: exitOf(left) };
  return { status: 200, body: resolved };
}

function statusOf(raw: string, project: StubProject): ProjectStatus {
  const files = [...project.files.entries()]
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([path, file]) => ({
      path: label(path),
      state: file.conflicted ? ("conflicted" as const) : file.state,
      template: label(file.templates[0] ?? "."),
      templates: file.templates.map(label),
      own: file.own,
      reason: file.reason,
    }));
  const instances =
    project.instances ?? project.templates.map((name) => ({ template: label(name), presets: [], label: label(name) }));
  const templates = instances.map((instance) => ({
    name: instance.template,
    presets: instance.presets,
    label: instance.label,
    source: "local",
    commit: COMMIT,
  }));
  const left = conflictedCount(project);
  return { project: label(raw), templates, files, conflictedFiles: left, cli: exitOf(left) };
}

function conflictedCount(project: StubProject): number {
  return [...project.files.values()].filter((file) => file.conflicted).length;
}

function exitOf(conflictsLeft: number): ProjectStatus["cli"] {
  return conflictsLeft > 0 ? { code: 2, meaning: "conflicts-left" } : { code: 0, meaning: "success" };
}
