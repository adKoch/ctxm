---
id: ADR-007
title: MiniJinja for variables, opt-in per fragment, render first then merge
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
The owner asked for "a dedicated templating engine" and a proposal that makes sense. Fragments often contain literal
`{{ }}` (GitHub Actions `${{ }}`, Hugo, other templates).

## Decision
1. **MiniJinja**: a Rust library by the author of Jinja2; templates loaded at runtime; small; good error messages;
   Jinja syntax is widely known (`copier` uses it). Rejected: Askama (compile-time only), Tera (heavier), Handlebars
   (too limited).
2. **Opt-in per fragment** (a flag in `template.toml` or a `.j2` suffix); other fragments are copied verbatim.
3. **Render first, then merge.** The 3-way merge works on rendered text; changing a variable is treated like a
   template update.
4. **Variable precedence:** template defaults < joining (outer) template < project values in `.ctxm/ctxm.lock`.
   Built-ins: `project.name`, `project.path`.

## Consequences
- Rendering errors are reported per fragment before anything is written.

## Owner's words
- "Maybe we should use a dedicated templating engine. Propose something which makes sense" (2026-10-11)
