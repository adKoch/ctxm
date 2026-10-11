---
id: ADR-006
title: Format handlers understand common file types; 0.1 has Markdown, TOML, plain text and whole file
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
superseded_in_part_by: ADR-011 (Markdown section-merge naming; no replace marker)
---
## Context
The owner wants "to understand common filetypes and have smart operations for e.g. appending", mostly on Markdown but
also TOML, properties and INI.

## Decision
1. A **format handler** defines a file type's unit of merge and its smart operations. The type comes from the
   extension and can be overridden per fragment.
2. Handlers **preserve formatting and comments** (round-trip): an apply changes only what it must.
3. Release 0.1:
   - **Markdown:** heading sections. A smart append adds into a matching heading instead of duplicating it;
     `section-merge` appends or replaces per section.
   - **TOML:** table → key; adds missing keys, overrides per key, keeps comments (`toml_edit`).
   - **Plain text:** line or block append/prepend, optionally skipping duplicate lines.
   - **Whole file** (binary or unknown): `replace` or `skip-if-exists` only.
4. Later: INI and properties (section/key), JSON and YAML (deep merge; arrays by union, append or replace).
5. Every handler change comes with golden vectors in `tests/vectors/<format>/`.

## Consequences
- The handler interface is the core's main extension point; formats change, so handlers stay pluggable.

## Owner's words
- "I think we want to understand common filetypes and have smart operations for e.g. appending" (2026-10-10)
- "Any files. I think it would mostly be operating on .md files, but it could also be something like .toml configs
  or .properties or .ini." (2026-10-10); MVP handlers: "agreed" (2026-10-11)
