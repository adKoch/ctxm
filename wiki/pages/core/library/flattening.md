---
covers: [crates/core/src/library/flatten.rs, crates/core/src/library/flattened.rs, tests/fixtures/library/**]
reviewed: 2026-11-16
---
# Flattening a template

`flatten` resolves a template and its links (format: `template-toml.md`; joining: `joining.md`).

`flatten(store, name)` returns the ordered entries (`fragment`, `target`, `merge_type`, `render`, `source`) and the
merged variables, or one error and nothing.
- A link is expanded in place. A template reached again (a diamond) adds nothing.
- Two entries are the same when fragment and target match. The first place wins the position; an own entry beats a
  linked one, otherwise the later one wins. `source` is the template whose settings won. The same pair twice in one
  template is refused.
- Variables: linked templates first, the linking template on top (ADR-007 precedence, up to the library level).
- A link back into a template being flattened is a cycle; the error lists the path (`a -> b -> a`).
- `Flattened::preview` prints the result.

`flatten_list(store, &[names])` flattens an ordered list of templates as one whole (ADR-022 §1, TSK-151), as if a
links-only template linked them in that order; `flatten` is the list of one. The whole has no name: every `source`
is a real template, `Flattened::template` is the names joined with `, `. A name is checked as `flatten` checks it
(`InvalidName`); a missing template is `UnknownTemplate` with no `linked_from`; a cycle has the same path as when a
template links it. A name twice adds nothing the second time (a diamond). Overrides settle in `flattened.rs`
(`settle`, `Candidate`).

Rendering reads `render` and the variables: `../rendering/README.md`.

A template is marked `included` only after it is walked, and the stack is checked first, so a cycle between two
siblings (`a` links `b` and `c`; `b` ↔ `c`) is found. A walk that marks a node seen when it lists it, before it
walks it, never meets that cycle: check any new walk against this shape (`lineage.md` does).
