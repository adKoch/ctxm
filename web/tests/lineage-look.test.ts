// The three kinds of ancestor are told apart by word and by colour in both themes (REQ-006 §2a.1). Their colours are
// badge tones, whose text and background pairs `ui-contrast.test.ts` checks for WCAG AA in both themes.

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { KIND_LOOKS } from "../src/lib/lineage/kinds.ts";
import { TONES } from "../src/lib/ui/status.ts";

const TOKENS_CSS = join(dirname(fileURLToPath(import.meta.url)), "../src/lib/ui/tokens.css");
const looks = Object.values(KIND_LOOKS);

/** The light theme's `:root` block and the dark one's, as text. */
function themeBlocks(): [string, string][] {
  const css = readFileSync(TOKENS_CSS, "utf8");
  const light = css.match(/^:root \{([^}]*)\}/m)?.[1];
  const dark = css.match(/@media \(prefers-color-scheme: dark\) \{\s*:root \{([^}]*)\}/)?.[1];
  if (light === undefined || dark === undefined) {
    throw new Error(`no light or dark theme in ${TOKENS_CSS}`);
  }
  return [
    ["light", light],
    ["dark", dark],
  ];
}

function tokenValue(block: string, token: string): string {
  const value = block.match(new RegExp(`--${token}:\\s*([^;]+);`))?.[1];
  if (value === undefined) {
    throw new Error(`no --${token}`);
  }
  return value.trim().toLowerCase();
}

it("gives each kind its own word", () => {
  expect(new Set(looks.map((look) => look.word)).size).toBe(looks.length);
});

it("uses only tones the contrast test checks", () => {
  for (const look of looks) {
    expect(TONES).toContain(look.tone);
  }
});

describe.each(themeBlocks())("the %s theme", (_name, block) => {
  it("gives each kind colours of its own", () => {
    const colours = looks.map(
      ({ tone }) => `${tokenValue(block, `badge-${tone}-bg`)} ${tokenValue(block, `badge-${tone}-text`)}`,
    );
    expect(new Set(colours).size).toBe(looks.length);
  });
});
