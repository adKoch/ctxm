// An editor's text goes back to the server unchanged in its line endings: CRLF stays CRLF, a lone CR stays a CR.

import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { keepLineEndings, lineSeparatorOf, textOf } from "../src/lib/line-endings.ts";

function roundTrip(text: string): string {
  return textOf(EditorState.create({ doc: text, extensions: keepLineEndings(text) }));
}

describe("line endings in the editor", () => {
  it("picks the ending most lines use", () => {
    expect(lineSeparatorOf("a\r\nb\r\nc\n")).toBe("\r\n");
    expect(lineSeparatorOf("a\nb\nc\r\n")).toBe("\n");
    expect(lineSeparatorOf("no line break")).toBe("\n");
  });

  it.each([
    ["CRLF", "a\r\nb\r\n"],
    ["LF", "a\nb\n"],
    ["a lone CR in a CRLF file", "a\rb\r\nc\r\n"],
    ["a lone CR in an LF file", "a\rb\nc\n"],
    ["mixed endings", "a\r\nb\nc\r\n"],
    ["no final line break", "a\r\nb"],
  ])("gives back the text unchanged: %s", (_, text) => {
    expect(roundTrip(text)).toBe(text);
  });

  it("joins a line the user adds with the file's own ending", () => {
    const state = EditorState.create({ doc: "a\r\nb\r\n", extensions: keepLineEndings("a\r\nb\r\n") });
    const typed = state.update({ changes: { from: 1, insert: state.lineBreak } }).state;

    expect(textOf(typed)).toBe("a\r\n\r\nb\r\n");
  });
});
