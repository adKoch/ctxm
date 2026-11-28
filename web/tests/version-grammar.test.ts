// The contract's `Version` pattern against the strings the core's `Version::parse` is run over
// (`crates/server/tests/contract/version_grammar.rs`): one list, the same verdicts.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { ContractExamples } from "../stub/examples.ts";

interface Case {
  text: string;
  valid: boolean;
}

const here = dirname(fileURLToPath(import.meta.url));
const list = JSON.parse(readFileSync(resolve(here, "../../tests/shared/version-grammar.json"), "utf8"));

describe("the contract's Version pattern", () => {
  // catches: the pattern drifting from the core's grammar, so the stub (which runs the pattern) answers other than the server.
  it("judges the strings the core's grammar is run over as the list says", () => {
    const pattern = new ContractExamples().pattern("Version");
    for (const { text, valid } of list.cases as Case[]) {
      expect([text, pattern.test(text)]).toEqual([text, valid]);
    }
  });
});
