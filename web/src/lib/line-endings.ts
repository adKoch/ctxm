// An editor whose text goes back to the server as a file's content keeps the file's line endings, by the core's rule
// (`crates/core/src/line_ending.rs`, ADR-006: an apply changes only what it must): a line break is `\n` or `\r\n`, a
// lone `\r` is a character of its line; the file's style is that of its first line break (`\n` when it has none).
//
// The editor works on the text with every `\r\n` as `\n` and splits on `\n` only, so it shows each line on its own
// whatever its ending (the core writes conflict markers ending in `\n` also in a CRLF file), and its two sides align.
// Each line break that differs from the file's style is remembered at its position while its line stays untouched;
// every other line break, typed, pasted, dropped or taken from the template's side by the merge view's arrow, is
// written in the file's style. `fileTextOf` gives the file's text back.
// Why CodeMirror's own setting is not enough: without a `lineSeparator` it splits on `\r` too and joins with `\n`;
// with `\r\n` it splits inserted text (the arrow's, a paste) on `\r\n` only, leaving other breaks inside a line; and
// `doc.toString()` always joins with `\n`.
// An undo gives back the line breaks its change took from their lines (`invertedEffects` of the history), so a line
// edited and then restored by an undo keeps its own ending again.

import { invertedEffects } from "@codemirror/commands";
import { EditorState, type Extension, Facet, StateEffect, StateField, type Transaction } from "@codemirror/state";
import { EditorView } from "@codemirror/view";

export type LineBreak = "\r\n" | "\n";

/** The file's style: its first line break's, `\n` when it has none. */
export function lineBreakOf(text: string): LineBreak {
  const first = text.indexOf("\n");
  return first > 0 && text[first - 1] === "\r" ? "\r\n" : "\n";
}

/** What an editor needs to show `text` and give it back in the file's line endings. */
export interface EditableText {
  /** `text` with every `\r\n` as `\n`. */
  doc: string;
  extension: Extension;
}

export function editableText(text: string, style: LineBreak): EditableText {
  const lines = text.split("\n");
  const kept = new Map<number, LineBreak>();
  const docLines: string[] = [];
  let at = 0;
  for (const [index, piece] of lines.entries()) {
    const ending: LineBreak | undefined = index === lines.length - 1 ? undefined : piece.endsWith("\r") ? "\r\n" : "\n";
    const line = ending === "\r\n" ? piece.slice(0, -1) : piece;
    docLines.push(line);
    at += line.length;
    if (ending !== undefined && ending !== style) {
      kept.set(at, ending);
    }
    at += 1;
  }
  return { doc: docLines.join("\n"), extension: lineEndings(style, kept) };
}

/** The editor's text with the file's line endings: each untouched line's own, the file's style for the others. */
export function fileTextOf(state: EditorState): string {
  const style = state.facet(fileLineBreak);
  const kept = state.field(keptLineBreaks, false) ?? new Map<number, LineBreak>();
  const parts: string[] = [];
  for (let number = 1; number <= state.doc.lines; number += 1) {
    const line = state.doc.line(number);
    parts.push(line.text, number < state.doc.lines ? (kept.get(line.to) ?? style) : "");
  }
  return parts.join("");
}

/** Pasted or dropped text: its `\r\n` become line breaks of the editor, a lone `\r` stays a character. */
export function insertedText(text: string): string {
  return text.replaceAll("\r\n", "\n");
}

const fileLineBreak = Facet.define<LineBreak, LineBreak>({ combine: (styles) => styles[0] ?? "\n" });

/** The line breaks that differ from the file's style, by position (the line's end), while their line is untouched. */
const keptLineBreaks = StateField.define<ReadonlyMap<number, LineBreak>>({
  create: () => new Map(),
  update: (kept, transaction) => {
    const restored = transaction.effects.flatMap((effect) => (effect.is(restoreLineBreaks) ? effect.value : []));
    if (!transaction.docChanged && restored.length === 0) {
      return kept;
    }
    const next = transaction.docChanged ? untouched(kept, transaction) : new Map(kept);
    for (const [at, ending] of restored) {
      next.set(at, ending);
    }
    return next;
  },
});

/** Kept line breaks an undo or redo gives back, by position in the text after it. */
const restoreLineBreaks = StateEffect.define<ReadonlyArray<readonly [number, LineBreak]>>({
  map: (value, mapping) => value.map(([at, ending]) => [mapping.mapPos(at, 1), ending] as const),
});

/** Stored with each change in the history: the kept line breaks it drops, at their positions before it. */
const restoredByUndo = invertedEffects.of((transaction) => {
  const kept = transaction.startState.field(keptLineBreaks, false);
  if (!transaction.docChanged || kept === undefined) {
    return [];
  }
  const dropped = [...kept].filter(([at]) => touched(at, transaction));
  return dropped.length === 0 ? [] : [restoreLineBreaks.of(dropped)];
});

/** Whether the change touches the line ending at `at` (its text or its line break). */
function touched(at: number, transaction: Transaction): boolean {
  return transaction.changes.touchesRange(transaction.startState.doc.lineAt(at).from, at) !== false;
}

function untouched(kept: ReadonlyMap<number, LineBreak>, transaction: Transaction): Map<number, LineBreak> {
  const next = new Map<number, LineBreak>();
  for (const [at, ending] of kept) {
    if (!touched(at, transaction)) {
      next.set(transaction.changes.mapPos(at, 1), ending);
    }
  }
  return next;
}

function lineEndings(style: LineBreak, kept: ReadonlyMap<number, LineBreak>): Extension {
  return [
    EditorState.lineSeparator.of("\n"),
    fileLineBreak.of(style),
    keptLineBreaks.init(() => kept),
    restoredByUndo,
    EditorView.clipboardInputFilter.of(insertedText),
  ];
}
