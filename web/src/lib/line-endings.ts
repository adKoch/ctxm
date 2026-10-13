// An editor whose text goes back to the server as a file's content must keep the file's line endings, as the core
// does (ADR-006: an apply changes only what it must). CodeMirror without a `lineSeparator` splits on `\r\n`, `\r` and
// `\n` and joins with `\n`, which would turn a CRLF file into LF and a lone `\r` into a line break. With one
// separator set, it splits on that one only and keeps every other `\r` or `\n` as a character of its line, and a line
// break the user types is the file's own. Read the text back with `textOf`: `doc.toString()` always joins with `\n`.

import { EditorState, type Extension } from "@codemirror/state";

/** The editor's text joined with its own line separator: the file's text with only the user's edits. */
export function textOf(state: EditorState): string {
  return state.sliceDoc();
}

export type LineSeparator = "\r\n" | "\n";

/** The line ending most of the text's lines use; `\n` when it has none or as many of each. */
export function lineSeparatorOf(text: string): LineSeparator {
  const crlf = text.split("\r\n").length - 1;
  const lf = text.split("\n").length - 1 - crlf;
  return crlf > lf ? "\r\n" : "\n";
}

/** The editor extension that keeps `text`'s line endings. */
export function keepLineEndings(text: string): Extension {
  return EditorState.lineSeparator.of(lineSeparatorOf(text));
}
