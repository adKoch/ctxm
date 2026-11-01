// The templates the stub makes up: one for every listed name the examples do not define, and the Markdown samples.

import type { MergeType, Template, TemplateItem, TemplateSummary } from "../src/lib/api/types.ts";
import { HOSTILE_MARKDOWN, MARKDOWN_FILE } from "./examples.ts";
import { label } from "./names.ts";

/** Fragments the contract's examples name outside any example template. */
export const EXAMPLE_FRAGMENTS = ["claude/CLAUDE.md", "skills/review/SKILL.md"];
/** The stub's template of the Markdown samples, so Preview can be seen on the dev server (TSK-071). */
export const MARKDOWN_TEMPLATE = "markdown";
/** What its fragments hold; every other file fragment holds `HOSTILE_CONTENT`. */
export const MARKDOWN_FRAGMENTS: Record<string, string> = {
  "markdown/RULES.md": MARKDOWN_FILE,
  "markdown/HOSTILE.md": HOSTILE_MARKDOWN,
};

export function summaryOf(template: Template, madeByCopy: boolean): TemplateSummary {
  return { name: template.name, description: template.description, madeByCopy, problem: null };
}

/** A listed name's template: its own fragments and the contract's two examples. */
export function madeUp(summary: TemplateSummary): Template {
  const raw = summary.name.raw;
  const items = [
    fragmentItem(`${raw}/CLAUDE.md`, "CLAUDE.md", "markdown-merge"),
    fragmentItem(`${raw}/.env`, ".env", null),
    fragmentItem("hooks/check.sh", ".claude/hooks/check.sh", "replace"),
    fragmentItem("skills/review", ".claude/skills/review", "replace"),
  ];
  return { name: summary.name, commit: "", description: summary.description, forkedFrom: [], variables: [], items };
}

export function markdownSamples(): Template {
  const description = label("The Markdown preview's samples: a file with every block, and a hostile one.");
  const items = [
    fragmentItem("markdown/RULES.md", "RULES.md", "markdown-merge"),
    fragmentItem("markdown/HOSTILE.md", "docs/HOSTILE.md", "replace"),
  ];
  return { name: label(MARKDOWN_TEMPLATE), commit: "", description, forkedFrom: [], variables: [], items };
}

function fragmentItem(path: string, target: string, mergeType: MergeType | null): TemplateItem {
  return { kind: "fragment", fragment: label(path), target: label(target), mergeType, render: false };
}
