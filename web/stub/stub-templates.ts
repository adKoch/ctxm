// The templates the stub makes up: one for every listed name the examples do not define, and the Markdown samples.

import type {
  ForkedAncestor,
  Label,
  Lineage,
  MergeType,
  Template,
  TemplateItem,
  TemplateSummary,
} from "../src/lib/api/types.ts";
import { HOSTILE_MARKDOWN, MARKDOWN_FILE } from "./examples.ts";
import { noLineage } from "./lineage.ts";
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
  const { name, description, lineage } = template;
  return { name, description, madeByCopy, problem: null, lineage };
}

/** A listed name with nothing to say about it: no description, links or sources. */
export function plainSummary(raw: string): TemplateSummary {
  return { name: label(raw), description: null, madeByCopy: false, problem: null, lineage: noLineage() };
}

/** A template stored while the stub runs, before it is read: its commit and lineage are set on reading. */
export function storedTemplate(name: string, parts: Pick<Template, "description" | "forkedFrom" | "items">): Template {
  return {
    name: label(name),
    commit: "",
    format: 1,
    variables: [],
    presets: [],
    lineage: noLineage(),
    version: null,
    ...parts,
  };
}

/** A listed name's template: its own fragments and the contract's two examples, copied from the sources it lists. */
export function madeUp(summary: TemplateSummary): Template {
  const raw = summary.name.raw;
  const items = [
    fragmentItem(`${raw}/CLAUDE.md`, "CLAUDE.md", "markdown-merge"),
    fragmentItem(`${raw}/.env`, ".env", null),
    fragmentItem("hooks/check.sh", ".claude/hooks/check.sh", "replace"),
    fragmentItem("skills/review", ".claude/skills/review", "replace"),
  ];
  const lineage = summary.lineage ?? noLineage();
  const forkedFrom = forkedFromOf(lineage);
  return {
    name: summary.name,
    commit: "",
    format: 1,
    description: summary.description,
    forkedFrom,
    variables: [],
    presets: [],
    items,
    lineage,
    version: null,
  };
}

/** The `forked-from` entries a lineage was read from: `<template>@<commit>`, or the name alone. */
function forkedFromOf(lineage: Lineage): Label[] {
  return lineage.ancestors.flatMap((ancestor) => (ancestor.kind === "forked" ? [label(forkedEntry(ancestor))] : []));
}

function forkedEntry({ template, commit }: ForkedAncestor): string {
  return commit === null ? template.raw : `${template.raw}@${commit.raw}`;
}

export function markdownSamples(): Template {
  const description = label("The Markdown preview's samples: a file with every block, and a hostile one.");
  const items = [
    fragmentItem("markdown/RULES.md", "RULES.md", "markdown-merge"),
    fragmentItem("markdown/HOSTILE.md", "docs/HOSTILE.md", "replace"),
  ];
  return {
    name: label(MARKDOWN_TEMPLATE),
    commit: "",
    format: 1,
    description,
    forkedFrom: [],
    variables: [],
    presets: [],
    items,
    lineage: noLineage(),
    version: null,
  };
}

function fragmentItem(path: string, target: string, mergeType: MergeType | null): TemplateItem {
  return { kind: "fragment", fragment: label(path), target: label(target), mergeType, render: false };
}
