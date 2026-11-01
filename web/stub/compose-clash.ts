// The core's refusal of a copied and a followed source that set one variable or one fragment and target (ADR-017).

import type { ComposeSource, FlatEntry, Flattened, Template } from "../src/lib/api/types.ts";
import { refusal, type StubResponse, shownOf } from "./names.ts";

/** What a clash needs to read of the stub's library. */
export interface TemplateReader {
  template(raw: string): Template | undefined;
  preview(raw: string): Flattened | undefined;
}

interface Clash {
  word: string;
  what: string;
}

/** The first clash of a copied with a followed source: a shared variable first, then a shared fragment and target. */
export function clash(library: TemplateReader, sources: ComposeSource[]): StubResponse | undefined {
  for (const copied of sources.filter((source) => !source.follow)) {
    for (const followed of sources.filter((source) => source.follow)) {
      const found = clashOf(library, copied.template, followed.template);
      if (found !== undefined) {
        const both = `copied source \`${shownOf(copied.template)}\` and followed source \`${shownOf(followed.template)}\``;
        return refusal(409, found.word, `${both} ${found.what}`);
      }
    }
  }
  return undefined;
}

function clashOf(library: TemplateReader, copied: string, followed: string): Clash | undefined {
  const [mine, theirs] = [library.template(copied), library.template(followed)];
  const named = new Set(theirs?.variables.map((variable) => variable.name.raw));
  const variable = mine?.variables.find((each) => named.has(each.name.raw));
  if (variable !== undefined) {
    return { word: "variable-clash", what: `both set the variable \`${variable.name.shown}\`` };
  }
  const used = new Set(library.preview(followed)?.entries.map(entryKey));
  const entry = library.preview(copied)?.entries.find((each) => used.has(entryKey(each)));
  const what = entry && `both use the fragment \`${entry.fragment.shown}\` for the target \`${entry.target.shown}\``;
  return what === undefined ? undefined : { word: "entry-clash", what };
}

function entryKey(entry: FlatEntry): string {
  return JSON.stringify([entry.fragment.raw, entry.target.raw]);
}
