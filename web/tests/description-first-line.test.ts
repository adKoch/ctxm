// The line of a description the library list shows (REQ-003 §2.3), taken from the Label as the server escapes it.

import { describe, expect, it } from "vitest";
import { firstLine } from "../src/lib/description/first-line.ts";
import { label } from "../stub/contract.ts";

function firstOf(raw: string) {
  return firstLine(label(raw));
}

describe("a description's first line", () => {
  it("is the whole text of a one-line description", () => {
    expect(firstOf("Rust projects")).toEqual(label("Rust projects"));
  });

  it("ends at the first line feed or CR LF", () => {
    expect(firstOf("# Rust\nRules for Rust projects.")).toEqual(label("# Rust"));
    expect(firstOf("# Rust\r\nRules.")).toEqual(label("# Rust"));
  });

  it("skips blank lines and outer spaces", () => {
    expect(firstOf("\n   \r\n  Rules for art  \nmore")).toEqual(label("Rules for art"));
  });

  it("is none for a description of blank lines", () => {
    expect(firstOf(" \n\n  ")).toBeNull();
  });

  it("does not break at a backslash followed by n in the text", () => {
    expect(firstOf("C:\\new folder\nsecond")).toEqual(label("C:\\new folder"));
  });

  it("keeps hidden characters and a lone CR escaped as the server shows them", () => {
    const raw = `an RLO ${String.fromCodePoint(0x202e)} and a\rCR\nsecond`;
    const line = firstOf(raw);

    expect(line?.shown).toBe("an RLO \\u{202e} and a\\rCR");
    expect(line?.shown).not.toContain(String.fromCodePoint(0x202e));
  });
});
