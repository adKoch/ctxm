// Content goes into the editor raw; control and invisible characters are made visible there, written as the CLI
// writes them (`\u{202e}`). The set is the core's `is_hidden` (crates/core/src/library/paths.rs): Cc and the listed
// Cf, Zl and Zp ranges. Tab and line breaks stay as they are, since the editor lays them out. Labels need none of
// this: their `shown` is escaped by the server already.

/** The core's hidden ranges (inclusive code points), as `is_hidden` lists them (Unicode 16). */
const HIDDEN_RANGES: ReadonlyArray<readonly [number, number]> = [
  [0x0, 0x1f], // Cc (C0)
  [0x7f, 0x9f], // Cc (DEL, C1)
  [0xad, 0xad],
  [0x600, 0x605],
  [0x61c, 0x61c],
  [0x6dd, 0x6dd],
  [0x70f, 0x70f],
  [0x890, 0x891],
  [0x8e2, 0x8e2],
  [0x180e, 0x180e],
  [0x200b, 0x200f],
  [0x2028, 0x202e],
  [0x2060, 0x2064],
  [0x2066, 0x206f],
  [0xfeff, 0xfeff],
  [0xfff9, 0xfffb],
  [0x110bd, 0x110bd],
  [0x110cd, 0x110cd],
  [0x13430, 0x1343f],
  [0x1bca0, 0x1bca3],
  [0x1d173, 0x1d17a],
  [0xe0001, 0xe0001],
  [0xe0020, 0xe007f],
];

/** The core's `is_hidden`. */
export function isHidden(code: number): boolean {
  return HIDDEN_RANGES.some(([from, to]) => code >= from && code <= to);
}

/** Kept as they are in the editor: tab, line feed, carriage return. */
const LAID_OUT = [0x9, 0xa, 0xd];

/** A `u` regular expression character class of the ranges, leaving out the given code points. */
function characterClass(ranges: ReadonlyArray<readonly [number, number]>, without: readonly number[]): string {
  const parts: string[] = [];
  for (const [from, to] of ranges) {
    let start = from;
    for (const skipped of [...without.filter((code) => code >= from && code <= to), to + 1]) {
      if (skipped > start) {
        const last = skipped - 1;
        parts.push(last === start ? escapeUnicode(start) : `${escapeUnicode(start)}-${escapeUnicode(last)}`);
      }
      start = skipped + 1;
    }
  }
  return `[${parts.join("")}]`;
}

/** One character the editor shows as `\u{X}` (CodeMirror's `addSpecialChars`). */
export const HIDDEN = new RegExp(characterClass(HIDDEN_RANGES, LAID_OUT), "u");

/** As Rust's `char::escape_unicode`: lowercase hex, no padding. */
export function escapeUnicode(code: number): string {
  return `\\u{${code.toString(16)}}`;
}

/**
 * Text the user typed, as the confirmation shows it back: hidden characters as `\u{X}`, so a pasted invisible
 * character is seen before the server is asked. Text from the server never needs this (Labels carry `shown`).
 */
export function typedText(text: string): string {
  return Array.from(text, (character) => {
    const code = character.codePointAt(0) ?? 0;
    return isHidden(code) ? escapeUnicode(code) : character;
  }).join("");
}

/** Bytes that are not UTF-8 are not put into the editor; the view says how many there are. */
export function base64Length(text: string): number {
  const padding = text.endsWith("==") ? 2 : text.endsWith("=") ? 1 : 0;
  return Math.max(0, (text.length / 4) * 3 - padding);
}
