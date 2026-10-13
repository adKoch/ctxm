// How the stub reviews a resolution, as the core's `plan_resolve_with_content` does: markers refused, the change in
// the apply's words, the code-running marks, a plan identifier over the inputs, and the diff `ctxm diff` would print.

import { createHash } from "node:crypto";
import type { Content, Marker, ResolutionReview } from "../src/lib/api/types.ts";
import { typedText } from "../src/lib/visible.ts";
import type { ContractExamples } from "./examples.ts";
import { label, refusal, type StubResponse, shownOf } from "./names.ts";

/** A `ResolutionRequest`, or a `ResolveRequest` when it carries `planId`. */
export interface ResolutionBody {
  project: string;
  file: string;
  content?: Content;
  planId?: string;
}

/** The conflicted file a resolution is reviewed against. */
export interface ReviewedSide {
  onDisk: string | null;
  executable: boolean;
  marks: ResolutionReview["marks"];
}

/** `markers-left` when the text the resolution leaves holds a marker; undefined when it holds none. */
export function markersLeft(body: ResolutionBody, file: ReviewedSide): StubResponse | undefined {
  const text = body.content?.text ?? file.onDisk;
  const marker = text === null ? null : firstMarker(text);
  if (marker === null) {
    return undefined;
  }
  return refusal(
    409,
    "markers-left",
    `\`${shownOf(body.file)}\` still holds the conflict marker \`${marker.text}\` on line ${marker.line}; fix the conflict and remove its markers, then run \`ctxm resolve\` again`,
  );
}

/** The review; `conflictsLeft` counts the others. */
export function reviewOf(body: ResolutionBody, file: ReviewedSide, conflictsLeft: number): ResolutionReview {
  const content = body.content?.text;
  const change =
    content === undefined || content === file.onDisk ? "unchanged" : file.onDisk === null ? "create" : "modify";
  const marks = content === undefined ? [] : file.marks;
  return {
    path: label(body.file),
    planId: planIdOf(body, file),
    change,
    executable: file.onDisk === null && change === "unchanged" ? false : file.executable,
    marks,
    codeRunningChanges: change !== "unchanged" && marks.length > 0 ? 1 : 0,
    lines: change === "unchanged" ? [] : diffLines(body.file, file.onDisk, content ?? ""),
    conflictsLeft,
  };
}

/** The contract's own review lines when the request is its example, so the example shows as it is. */
export function withExampleLines(review: ResolutionReview, body: ResolutionBody, examples: ContractExamples) {
  const request = examples.of("planResolution", "200", "withContent") as ResolutionReview;
  const asked = { project: "/home/me/game", file: request.path.raw, text: "# Rules\nUse tabs.\n" };
  const isExample = body.project === asked.project && body.file === asked.file && body.content?.text === asked.text;
  return isExample ? { ...review, lines: request.lines } : review;
}

function planIdOf(body: ResolutionBody, file: ReviewedSide): string {
  const inputs = ["ctxm stub resolve plan 1", body.project, body.file, file.onDisk, body.content?.text ?? null];
  return createHash("sha256").update(JSON.stringify(inputs)).digest("hex");
}

/** The core's `find_marker`, as far as the stub needs it: the first marker line, from 1. */
export function firstMarker(text: string): Marker | null {
  for (const [index, line] of text.split(/\r?\n/).entries()) {
    const marker =
      line === "<<<<<<< ours" ? line : ["||||||| original", ">>>>>>> theirs"].find((end) => line.endsWith(end));
    if (marker !== undefined) {
      return { line: index + 1, text: marker };
    }
  }
  return null;
}

/** A whole-file unified diff, its lines escaped as `ctxm diff` escapes them (every hidden character as `\u{X}`). */
export function diffLines(path: string, before: string | null, after: string): string[] {
  const old = before === null ? [] : linesOf(before);
  const next = linesOf(after);
  return [
    before === null ? "--- /dev/null" : `--- a/${shownOf(path)}`,
    `+++ b/${shownOf(path)}`,
    `@@ -${old.length === 0 ? 0 : 1},${old.length} +${next.length === 0 ? 0 : 1},${next.length} @@`,
    ...old.map((line) => `-${typedText(line)}`),
    ...next.map((line) => `+${typedText(line)}`),
  ];
}

function linesOf(text: string): string[] {
  const lines = text.split("\n");
  return lines.at(-1) === "" ? lines.slice(0, -1) : lines;
}
