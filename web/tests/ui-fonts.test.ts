// The page's fonts (src/lib/ui/fonts/fonts.css): Geist and Geist Mono come from the bundle, never from outside the
// page, and the system fonts stay behind them for a file that does not load (ADR-018).

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const UI = join(dirname(fileURLToPath(import.meta.url)), "../src/lib/ui");
const fontsCss = readFileSync(join(UI, "fonts/fonts.css"), "utf8");
const tokensCss = readFileSync(join(UI, "tokens.css"), "utf8");

const faces = [...fontsCss.matchAll(/@font-face\s*\{([^}]*)\}/g)].map((match) => match[1] ?? "");

function property(block: string, name: string): string {
  return new RegExp(`${name}:\\s*([^;]+);`).exec(block)?.[1]?.trim() ?? "";
}

describe("the font faces", () => {
  it("declare Geist and Geist Mono", () => {
    expect(faces.map((face) => property(face, "font-family"))).toEqual(['"Geist"', '"Geist Mono"']);
  });

  it.each(faces)("load a Latin woff2 file from the bundle, swapping in when ready: %#", (face) => {
    const urls = [...property(face, "src").matchAll(/url\("([^"]+)"\)/g)].map((match) => match[1] ?? "");
    expect(urls).toHaveLength(1);
    expect(urls[0]).toMatch(/^@fontsource-variable\/[a-z-]+\/files\/[a-z-]+-latin-wght-normal\.woff2$/);
    expect(property(face, "font-display")).toBe("swap");
    expect(property(face, "unicode-range")).toMatch(/^U\+0000-00FF,/);
  });

  it("name nothing outside the page", () => {
    expect(fontsCss).not.toMatch(/https?:|\/\/|@import/);
  });
});

describe("the font stacks", () => {
  it.each([
    ["font-sans", '"Geist", ', "sans-serif"],
    ["font-mono", '"Geist Mono", ', "monospace"],
  ])("--%s starts with its bundled font and ends with the system ones", (token, first, generic) => {
    const stack = property(tokensCss, `--${token}`);
    expect(stack.startsWith(first)).toBe(true);
    expect(stack.split(",").length).toBeGreaterThan(3);
    expect(stack.endsWith(generic)).toBe(true);
  });
});
