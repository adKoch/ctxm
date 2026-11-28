// The look's colours read well in both themes: every text and background pair the UI uses meets WCAG AA (4.5:1 for
// text, 3:1 for a focus ring and borders that carry meaning), and each file state's badge has its own colours.

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { STATE_TONES, TONES } from "../src/lib/ui/status.ts";

const TOKENS_CSS = join(dirname(fileURLToPath(import.meta.url)), "../src/lib/ui/tokens.css");
const AA_TEXT = 4.5;
const AA_NON_TEXT = 3;

type Theme = Map<string, string>;

/** Text on background, by token names without `--`. */
const TEXT_PAIRS: [string, string][] = [
  ["color-text", "color-bg"],
  ["color-text", "color-surface"],
  ["color-text-muted", "color-bg"],
  ["color-text-muted", "color-surface"],
  ["color-link", "color-bg"],
  ["color-link", "color-surface"],
  ["color-on-primary", "color-primary"],
  ["color-on-primary", "color-primary-hover"],
  ["color-on-danger", "color-danger"],
  ["color-on-danger", "color-danger-hover"],
  ["color-on-button", "color-button"],
  ["color-on-button", "color-button-hover"],
  ["color-code-text", "color-code-bg"],
  ["color-problem", "color-bg"],
  ["color-problem", "color-surface"],
  ["color-hidden-char", "color-bg"],
  ["color-hidden-char", "color-code-bg"],
  ["color-hunk", "color-code-bg"],
  ["badge-accent-text", "color-bg"],
  ["color-error-text", "color-error-bg"],
  ["color-done-text", "color-done-bg"],
  ["color-code-text", "color-diff-added-bg"],
  ["color-code-text", "color-diff-removed-bg"],
  ...TONES.map((tone): [string, string] => [`badge-${tone}-text`, `badge-${tone}-bg`]),
];

/** Non-text marks: the focus ring, the warning bar (on the page and on a warning note), a field's border, the graph's lines. */
const NON_TEXT_PAIRS: [string, string][] = [
  ["color-focus", "color-bg"],
  ["color-warning-border", "color-bg"],
  ["color-warning-border", "badge-warning-bg"],
  ["color-border-strong", "color-bg"],
  ["color-text-muted", "color-bg"],
  ["badge-accent-text", "color-bg"],
];

const themes = readThemes(readFileSync(TOKENS_CSS, "utf8"));

describe.each([...themes])("the %s theme", (_name, theme) => {
  it.each(TEXT_PAIRS)("shows %s on %s at AA contrast for text", (text, background) => {
    expect(contrast(color(theme, text), color(theme, background))).toBeGreaterThanOrEqual(AA_TEXT);
  });

  it.each(NON_TEXT_PAIRS)("shows %s on %s at AA contrast for non-text marks", (mark, background) => {
    expect(contrast(color(theme, mark), color(theme, background))).toBeGreaterThanOrEqual(AA_NON_TEXT);
  });

  it("gives each file state's badge colours of its own", () => {
    const looks = Object.values(STATE_TONES).map(
      (tone) => `${color(theme, `badge-${tone}-bg`)} ${color(theme, `badge-${tone}-text`)}`,
    );
    expect(new Set(looks).size).toBe(looks.length);
  });
});

it("has a light theme and a dark one that follows the system setting", () => {
  expect([...themes.keys()]).toEqual(["light", "dark"]);
});

/** The light theme is the first `:root` block; the dark one the `:root` inside `prefers-color-scheme: dark`. */
function readThemes(css: string): Map<string, Theme> {
  const dark = css.match(/@media \(prefers-color-scheme: dark\) \{\s*:root \{([^}]*)\}/);
  const light = css.match(/^:root \{([^}]*)\}/m);
  if (light?.[1] === undefined || dark?.[1] === undefined) {
    throw new Error(`no light or dark :root block in ${TOKENS_CSS}`);
  }
  const lightTokens = declarations(light[1]);
  return new Map([
    ["light", lightTokens],
    ["dark", new Map([...lightTokens, ...declarations(dark[1])])],
  ]);
}

function declarations(block: string): Theme {
  return new Map([...block.matchAll(/--([a-z0-9-]+):\s*([^;]+);/g)].map(([, name = "", value = ""]) => [name, value]));
}

function color(theme: Theme, token: string): string {
  const value = theme.get(token);
  if (value === undefined || !/^#[0-9a-f]{6}$/i.test(value)) {
    throw new Error(`--${token} is not a 6-digit hex colour: ${value}`);
  }
  return value;
}

/** WCAG 2.x contrast ratio of two sRGB colours. */
function contrast(first: string, second: string): number {
  const [lighter, darker] = [luminance(first), luminance(second)].sort((a, b) => b - a) as [number, number];
  return (lighter + 0.05) / (darker + 0.05);
}

function luminance(hex: string): number {
  const [red, green, blue] = [1, 3, 5].map((start) => linear(Number.parseInt(hex.slice(start, start + 2), 16) / 255));
  return 0.2126 * (red ?? 0) + 0.7152 * (green ?? 0) + 0.0722 * (blue ?? 0);
}

function linear(channel: number): number {
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
}
