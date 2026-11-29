// The stub's `shownOf` against the text the core's `escaped` is run over
// (`crates/core/src/library/tests/escaped_vector.rs`): one file, the same printed text.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { shownOf } from "../stub/names.ts";

const here = dirname(fileURLToPath(import.meta.url));
const file = readFileSync(resolve(here, "../../tests/shared/escaped-vector.tsv"), "utf8");

/** A case as the file has it: the code points in hex, a tab, the printed text. */
function casesOf(text: string): { codePoints: string; printed: string; raw: string }[] {
  const lines = text.split("\n").filter((line) => line !== "" && !line.startsWith("#"));
  return lines.map((line) => {
    const [codePoints = "", printed = ""] = line.split("\t");
    const raw = codePoints
      .split(" ")
      .map((hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
      .join("");
    return { codePoints, printed, raw };
  });
}

describe("the stub's shownOf", () => {
  // catches: the stub printing a hostile character (NUL, a combining mark, an unassigned code point, an RLO)
  // otherwise than the core's escaped, so a label's shown text differs from the server's.
  it("prints the shared vector as the core's escaped does", () => {
    for (const { codePoints, printed, raw } of casesOf(file)) {
      expect([codePoints, shownOf(raw)]).toEqual([codePoints, printed]);
    }
  });
});
