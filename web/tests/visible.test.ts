// The hidden characters the editor escapes: the core's `is_hidden`, written as Rust's `escape_unicode`.

import { describe, expect, it } from "vitest";
import { base64Length, escapeUnicode, HIDDEN, isHidden, typedText } from "../src/lib/visible.ts";

const at = (code: number) => String.fromCodePoint(code);

describe("hidden characters", () => {
  it("covers controls, bidi overrides, zero-width and line separators", () => {
    for (const code of [0x0, 0x1b, 0x7f, 0x85, 0xad, 0x200b, 0x200e, 0x2028, 0x2029, 0x202e, 0x2066, 0xfeff, 0xe0041]) {
      expect(HIDDEN.test(at(code)), code.toString(16)).toBe(true);
    }
  });

  it("leaves tab and line breaks to the editor, and spaces as they are", () => {
    for (const code of [0x9, 0xa, 0xd, 0x20, 0xa0, 0x3000, 0x3164, 0xfe0f, 0x41]) {
      expect(HIDDEN.test(at(code)), code.toString(16)).toBe(false);
    }
    expect(isHidden(0x9)).toBe(true);
  });

  it("writes them as the CLI does", () => {
    expect(escapeUnicode(0x202e)).toBe("\\u{202e}");
    expect(escapeUnicode(0)).toBe("\\u{0}");
    expect(typedText(`a${at(0x202e)}b${at(0x200b)}c d`)).toBe("a\\u{202e}b\\u{200b}c d");
  });

  it("counts base64 bytes", () => {
    expect(base64Length("AAEC")).toBe(3);
    expect(base64Length("AAE=")).toBe(2);
    expect(base64Length("AA==")).toBe(1);
  });
});
