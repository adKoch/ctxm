---
covers: [crates/core/src/rendering/**, crates/core/src/library/manifest.rs]
reviewed: 2026-10-11
---
# The `.j2` suffix: dropped

ADR-007 allowed two ways to opt a fragment into rendering: a flag in `template.toml` or a `.j2` suffix. TSK-013
decided (2026-10-12): **adopt only the flag** (`render = true` on the fragment entry,
`../library/templates/template-toml.md`).

## Why
- A suffix would give one fragment two spellings (`CLAUDE.md` and `CLAUDE.md.j2`), and the target would have to be
  derived by stripping it. The library keeps one canonical spelling per path (`../library/templates/README.md`): the
  fragment path and the `target` are both explicit in `template.toml`, so nothing is derived.
- Two opt-in mechanisms could disagree (a `.j2` fragment with `render = false`); one flag cannot.
- A fragment whose name really ends in `.j2` (a Jinja file the user manages as plain text) would be rendered by
  accident.
- The flag is already built, tested and shown in previews; a suffix would add rules to every handler and to the
  preview for no capability the flag lacks.

## What it means
- A fragment named `x.j2` is copied verbatim unless its entry says `render = true`; the name is never stripped.
- Revisit only if a template author asks for it; the change would touch `library/manifest.rs` and the apply task.
- ADR-007 names the suffix as an option; this is the choice it left open, recorded in the ADR's Clarifications
  (2026-10-11, Leader).
