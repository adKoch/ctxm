---
id: ADR-011
title: Named, format-specific merge types replace generic strategies and the in-content replace marker
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
supersedes_in_part: ADR-003 (decision 4, strategies), ADR-006 (the Markdown "marked to replace" behaviour)
---
## Context
Milestone 1 built generic strategies (`append`, `prepend`, `replace`, `skip-if-exists`, `section-merge`,
`key-merge`) plus two behaviours that had no strategy name: duplicate-line skipping (a text-handler constructor) and
TOML override (a TOML-handler constructor). Replacing one Markdown section needed an in-content marker,
`<!-- ctxm:replace -->`, chosen by the TSK-003 worker and left open with the owner.

## Decision
1. The term is **merge type** (retired: *strategy*). A merge type is chosen per fragment in `template.toml` and names
   one well-defined way to combine a fragment with an existing file.
2. Merge types are **format-specific and named after what they do**. Initial catalogue:

   | Format | Merge types |
   |---|---|
   | any | `replace`, `skip-if-exists` |
   | plain text | `append`, `prepend`, `append-unique` (adds only lines the file lacks) |
   | Markdown | `markdown-merge` (fragment text joins the matching sections; new sections land under their parent), `markdown-replace` (each fragment section replaces the matching file section with its subsections; new sections are added) |
   | TOML | `toml-merge` (adds missing keys; the file's values win), `toml-override` (the fragment's values win) |

   A handler declares the merge types it supports; any other is an error before anything is written.
3. **Defaults** when the target exists and none is set: Markdown → `markdown-merge`, TOML → `toml-merge`, anything
   else → skip and warn (ADR-003, unchanged).
4. **No in-content markers.** `<!-- ctxm:replace -->` is removed; a marker line is ordinary text. To append to some
   sections and replace others, a template applies two fragments to the same target in order (ADR-003: fragments
   apply in template order).
5. New problems get new merge types (e.g. later: `ini-merge`, `json-merge`), each with golden vectors, rather than
   flags or markers.

## Consequences
- Code: `Strategy` becomes the merge-type catalogue; the text and TOML constructors become merge types (TSK-005).
- Glossary: `strategy`, `section-merge`, `key-merge` and the replace marker become retired names.

## Owner's words
- "We should have different merge types that try to fit our problems with such situation being markdown merge,
  markdown replace etc" (2026-10-11)
