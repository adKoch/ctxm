// The line of a description the library list shows (REQ-003 §2.3): its first line with text, as a Label, so the
// server's `shown` form, with its escapes of hidden characters, is still what is displayed (ADR-014 section 4).
// In `shown` a line feed is the two characters `\n` (a CR LF is `\r\n`) and a backslash of the text is `\\`, so the
// line breaks are found by reading each escape as one unit; `raw` has the same lines, split at `\n` and `\r\n`.

import type { Label } from "../api/types";

/** The first line that holds more than spaces, without its outer spaces; null when there is none. */
export function firstLine(description: Label): Label | null {
  const index = linesOf(description.shown).findIndex((line) => withoutOuterSpaces(line) !== "");
  if (index < 0) {
    return null;
  }
  return {
    raw: withoutOuterSpaces(description.raw.split(/\r\n|\n/)[index] ?? ""),
    shown: withoutOuterSpaces(linesOf(description.shown)[index] ?? ""),
  };
}

/** The lines of a `shown` text: split at each escaped line feed, and at an escaped CR LF as one break. */
function linesOf(shown: string): string[] {
  const lines: string[] = [];
  let line = "";
  let at = 0;
  while (at < shown.length) {
    const lineBreak = ["\\r\\n", "\\n"].find((written) => shown.startsWith(written, at));
    if (lineBreak !== undefined) {
      lines.push(line);
      line = "";
      at += lineBreak.length;
    } else {
      const unit = shown[at] === "\\" ? shown.slice(at, at + 2) : (shown[at] ?? "");
      line += unit;
      at += unit.length;
    }
  }
  lines.push(line);
  return lines;
}

/** Only the space itself: in `shown` every other blank character is an escape, and so it stays. */
function withoutOuterSpaces(text: string): string {
  return text.replace(/^ +| +$/g, "");
}
