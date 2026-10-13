// An editor's text goes back to the server in the file's line endings: untouched lines keep their own, every line
// break typed, pasted or taken from the template's side is the file's style, and a lone CR stays a character.

import { history, redo, undo } from "@codemirror/commands";
import { EditorState, type Transaction } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { editableText, fileTextOf, insertedText, lineBreakOf } from "../src/lib/line-endings.ts";

/** A core-marked conflict in a CRLF file: the marker lines end in `\n`. */
const MARKED = "one\r\n<<<<<<< ours\nmine\r\n=======\ntheirs\r\n>>>>>>> theirs\nthree\r\n";

function stateOf(text: string): EditorState {
  const editable = editableText(text, lineBreakOf(text));
  return EditorState.create({ doc: editable.doc, extensions: editable.extension });
}

/** Replaces lines `first` to `last` (whole lines, without the last one's line break) with `insert`. */
function replaceLines(state: EditorState, first: number, last: number, insert: string): EditorState {
  const changes = { from: state.doc.line(first).from, to: state.doc.line(last).to, insert };
  return state.update({ changes }).state;
}

describe("the file's style", () => {
  it("is that of the first line break, LF when there is none", () => {
    expect(lineBreakOf("a\r\nb\nc\n")).toBe("\r\n");
    expect(lineBreakOf("a\nb\r\nc\r\n")).toBe("\n");
    expect(lineBreakOf("a\rb")).toBe("\n");
  });
});

describe("the editor's view of a file", () => {
  it("shows every CRLF or LF line on its own and a lone CR inside its line", () => {
    const state = stateOf(MARKED + "a lone\rcarriage return\r\n");

    expect(state.doc.lines).toBe(9);
    expect(state.doc.line(2).text).toBe("<<<<<<< ours");
    expect(state.doc.line(8).text).toBe("a lone\rcarriage return");
  });

  it.each([
    ["CRLF", "a\r\nb\r\n"],
    ["LF", "a\nb\n"],
    ["a lone CR", "a\rb\r\nc\r\n"],
    ["mixed endings", "a\r\nb\nc\r\n"],
    ["no final line break", "a\r\nb"],
    ["a core-marked conflict", MARKED],
  ])("gives back an untouched file unchanged: %s", (_, text) => {
    expect(fileTextOf(stateOf(text))).toBe(text);
  });
});

describe("edits in a CRLF file", () => {
  it("removing the markers leaves CRLF lines only", () => {
    const edited = replaceLines(stateOf(MARKED), 2, 6, "mine");

    expect(fileTextOf(edited)).toBe("one\r\nmine\r\nthree\r\n");
  });

  it("a chunk taken from an LF template side is written in CRLF", () => {
    const state = stateOf("one\r\nmine\r\nthree\r\n");
    // As the merge view's arrow does: the template side's lines and its own line break.
    const taken = state.update({
      changes: { from: state.doc.line(2).from, to: state.doc.line(3).from, insert: "TWO\nTWO2\n" },
    }).state;

    expect(taken.doc.lines).toBe(5);
    expect(fileTextOf(taken)).toBe("one\r\nTWO\r\nTWO2\r\nthree\r\n");
  });

  it("pasted or dropped LF or CRLF text is written in CRLF", () => {
    const state = stateOf("one\r\nthree\r\n");
    const filters = state.facet(EditorView.clipboardInputFilter);
    const pasted = filters.reduce((text, filter) => filter(text, state), "a\r\nb\nc\rd\n");
    const inserted = state.update({ changes: { from: state.doc.line(2).from, insert: pasted } }).state;

    expect(fileTextOf(inserted)).toBe("one\r\na\r\nb\r\nc\rd\r\nthree\r\n");
  });

  it("a typed line break is CRLF", () => {
    const state = stateOf("a\r\nb\r\n");
    const typed = state.update({ changes: { from: 1, insert: state.lineBreak } }).state;

    expect(fileTextOf(typed)).toBe("a\r\n\r\nb\r\n");
  });

  it("an edited line of another ending takes the file's style, an untouched one keeps its own", () => {
    const state = stateOf("a\r\nb\nc\nd\r\n");
    const edited = replaceLines(state, 2, 2, "B");

    expect(fileTextOf(edited)).toBe("a\r\nB\r\nc\nd\r\n");
  });

  it("joining a line to the next takes the file's style", () => {
    const state = stateOf("a\r\n<<<<<<< ours\nb\r\n");
    // From the end of "a" to the end of the marker line: the marker's LF break is the one left.
    const joined = state.update({ changes: { from: state.doc.line(1).to, to: state.doc.line(2).to } }).state;

    expect(fileTextOf(joined)).toBe("a\r\nb\r\n");
  });
});

describe("undo", () => {
  it("gives back the endings of every line a series of edits touched, and a redo takes them again", () => {
    const editable = editableText(MARKED, "\r\n");
    const editor = {
      state: EditorState.create({ doc: editable.doc, extensions: [editable.extension, history()] }),
      dispatch: (transaction: Transaction) => {
        editor.state = transaction.state;
      },
    };
    for (const marker of [2, 4, 6]) {
      editor.dispatch(editor.state.update({ changes: { from: editor.state.doc.line(marker).to, insert: "!" } }));
    }
    const edited = fileTextOf(editor.state);

    while (undo(editor)) {}
    expect(fileTextOf(editor.state)).toBe(MARKED);
    while (redo(editor)) {}
    expect(fileTextOf(editor.state)).toBe(edited);
    expect(edited).toBe("one\r\n<<<<<<< ours!\r\nmine\r\n=======!\r\ntheirs\r\n>>>>>>> theirs!\r\nthree\r\n");
  });
});

describe("inserted text", () => {
  it("keeps a lone CR as a character", () => {
    expect(insertedText("a\r\nb\rc")).toBe("a\nb\rc");
  });
});
