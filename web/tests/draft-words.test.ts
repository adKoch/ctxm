// The draft's words and lines: a file's writers as the CLI names them, the contract's line split, a clash's pins
// in words, and the one test of a file left behind.

import { describe, expect, it } from "vitest";
import type { PreviewedFile } from "../src/lib/api/draft-types.ts";
import { isLeftBehind, linesOf, markedLines, pinWords, writersOf } from "../src/lib/draft/words.ts";
import { label } from "../stub/contract.ts";

function previewed(change: PreviewedFile["change"], managed: boolean): PreviewedFile {
  return {
    path: label("docs.md"),
    change,
    mergeType: "replace",
    executable: false,
    conflicted: false,
    marks: [],
    warnings: [],
    withheld: false,
    managed,
    content: null,
    lineSources: [],
    diff: [],
  };
}

describe("a file's writers", () => {
  it("are its templates in order, then the project's own in words", () => {
    const writers = writersOf([label("game-code"), label("nix")], true);

    expect(writers.map((writer) => (writer.kind === "template" ? writer.name.shown : writer.words))).toEqual([
      "game-code",
      "nix",
      "the project's own",
    ]);
  });
});

describe("a previewed file's lines", () => {
  it("split after each line feed, a last line without one counted and a CRLF's CR dropped", () => {
    expect(linesOf("a\r\nb\rc\nlast")).toEqual(["a", "b\rc", "last"]);
    expect(linesOf("a\n")).toEqual(["a"]);
  });

  it("each keep their source, with a lone CR shown escaped", () => {
    const lines = markedLines({ encoding: "utf-8", text: "x\ry\nown\n" }, [{ origin: "existing" }, { origin: "own" }]);

    expect(lines.map((line) => [line.number, line.text, line.writer.kind])).toEqual([
      [1, "x\\u{d}y", "existing"],
      [2, "own", "own"],
    ]);
  });

  it("are none for content that is not UTF-8", () => {
    expect(markedLines({ encoding: "base64", text: "AAE=" }, [{ origin: "own" }])).toEqual([]);
  });
});

describe("a file left behind", () => {
  it("is a kept file ctxm no longer manages, never a managed or dropped one", () => {
    expect(isLeftBehind(previewed("keep", false))).toBe(true);
    expect(isLeftBehind(previewed("keep", true))).toBe(false);
    expect(isLeftBehind(previewed("drop", false))).toBe(false);
  });
});

describe("a clash's pin", () => {
  // catches: a pin worded as another kind, a commit given in full, or a pin to the library as opened without words.
  it("is worded by its kind: a version, a commit's first 12 digits, or the library as opened", () => {
    const commit = "3f2c1a9e0b7d4c6f8a1e2b3c4d5e6f708192a3b4";

    expect([
      pinWords({ kind: "version", version: "2.0", commit: null }),
      pinWords({ kind: "commit", version: null, commit }),
      pinWords({ kind: "now", version: null, commit: null }),
    ]).toEqual(["version 2.0", "commit 3f2c1a9e0b7d", "the library as opened"]);
  });
});
