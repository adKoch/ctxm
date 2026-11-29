// How the UI words a project's parts, a draft's lines and a clash's pins, as the CLI does where it names them
// (`ctxm status`, `ctxm draft show`): the project's own layer is "the project's own", never the lock's `.`; a line on
// disk already is "already in the file"; a file a dropped part leaves behind is "kept as it is; no longer managed"
// (wiki: cli/draft-command/README.md). A clash's pin is worded here too: a version, a commit, or the library as opened.

import type { ClashPin } from "../api/clash-types";
import type { LineSource, PreviewedFile } from "../api/draft-types";
import type { Content, Label } from "../api/types";
import { typedText } from "../visible";

export const OWN = "the project's own";
export const EXISTING = "already in the file";
export const NO_LONGER_MANAGED = "kept as it is; no longer managed";

/** What writes a line: a template's Label, or the words of the own layer or the file on disk. */
export type Writer = { kind: "template"; name: Label } | { kind: "own" | "existing"; words: string };

/** One line of a previewed file with where it comes from. */
export interface MarkedLine {
  number: number;
  /** The line's text without its line ending, hidden characters as `\u{X}`. */
  text: string;
  writer: Writer;
}

/** A file's writers in order: its templates, then the project's own when it writes the file too. */
export function writersOf(templates: Label[], own: boolean): Writer[] {
  const named: Writer[] = templates.map((name) => ({ kind: "template", name }));
  return own ? [...named, { kind: "own", words: OWN }] : named;
}

export function writerOf(source: LineSource): Writer {
  switch (source.origin) {
    case "template":
      return { kind: "template", name: source.template };
    case "own":
      return { kind: "own", words: OWN };
    case "existing":
      return { kind: "existing", words: EXISTING };
  }
}

/** A `keep` file ctxm no longer manages once the draft is applied, as the CLI's `kept_unmanaged` decides. */
export function isLeftBehind(file: PreviewedFile): boolean {
  return file.change === "keep" && !file.managed;
}

/**
 * The lines of a file's UTF-8 content, each with its source (the contract gives one per line); none for content that
 * is absent or not UTF-8.
 */
export function markedLines(content: Content | null, sources: LineSource[]): MarkedLine[] {
  if (content === null || content.encoding !== "utf-8") {
    return [];
  }
  return linesOf(content.text).flatMap((text, index) => {
    const source = sources[index];
    return source === undefined ? [] : [{ number: index + 1, text: typedText(text), writer: writerOf(source) }];
  });
}

/** Split after each line feed, a last line without one counted (the contract's `lineSources`); a CRLF's CR dropped. */
export function linesOf(text: string): string[] {
  const lines = text.split("\n");
  if (lines.at(-1) === "") {
    lines.pop();
  }
  return lines.map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line));
}

/**
 * `version 2.0`, `commit 3f2c1a9e0b7d` (a full id is long) or `the library as opened`; version and commit are plain
 * ASCII. Every kind is a case and there is no default, so a kind added to `ClashPin` fails the type check here.
 */
export function pinWords(pin: ClashPin): string {
  switch (pin.kind) {
    case "version":
      return `version ${pin.version}`;
    case "commit":
      return `commit ${pin.commit.slice(0, 12)}`;
    case "now":
      return "the library as opened";
  }
}
