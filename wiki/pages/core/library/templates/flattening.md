---
covers: [crates/core/src/library/flatten.rs, crates/core/src/library/flatten/**, crates/core/src/library/flattened.rs, crates/core/src/library/own.rs, tests/fixtures/library/**]
reviewed: 2026-11-27
---
# Flattening a template

`flatten` resolves a template and its links (format: `template-toml.md`; joining: `../joining.md`).

`flatten(library, name)` returns the ordered entries (`fragment`, `target`, `merge_type`, `render`, `source`,
`read_from`) and the merged variables, or one error and nothing.
- A link is expanded in place. A template reached again at one pin (a diamond) adds nothing; at another pin it is
  another layer (`../versions/two-versions/README.md`, also for `flatten_at`).
- A link with a version (`coding@2.0`) reads its template, and every entry and plain link it brings, as the library
  was at that release; one without a version is read where its linking template was, so the caller's templates
  and their plain links are read as the library is now. Each entry records it in `read_from`, and every reader of
  its fragment reads there. A version with no release is refused (`UnknownVersion`), looked up before the cycle
  and diamond checks, wherever the link is met, as the lineage does. More: `../versions/links/README.md`.
- Two entries are the same when fragment and target match. The first place wins the position; an own entry beats a
  linked one, otherwise the later one wins. `source` is the template whose settings won. The same pair twice in one
  template is refused.
- Variables: linked templates first, the linking template on top (ADR-007 precedence, up to the library level).
- A link back into a template being flattened is a cycle; the error lists the path (`a -> b -> a`).
- `Flattened::preview` prints the result.

`flatten_list(library, &[names])` flattens an ordered list of templates as one whole (ADR-022 §1, TSK-151), as if a
links-only template linked them in that order; `flatten` is the list of one. The whole has no name: every `source`
is a real template, `Flattened::template` is the names joined with `, `. A name is checked as `flatten` checks it
(`InvalidName`); a missing template is `UnknownTemplate` with no `linked_from`; a cycle has the same path as when a
template links it. A name twice adds nothing the second time (a diamond). Overrides settle in `flattened.rs`
(`settle`, `Candidate`).

## The project's own layer
`flatten_with_own(library, &templates, own)` (`own.rs`; TSK-158, REQ-009 §2.5, ADR-022 §1) is `flatten_list` with a
draft's `OwnFragment`s (`../../history/ctxm-folder/draft.md`) added after every template's entries, in the draft's
order. They skip `settle`: an own entry never overrides or moves a template's entry for the same target; both stay,
the own one last. With no own fragments the result is `flatten_list`'s.
- An own entry: `fragment` is where its content was read (`OwnFolder::content_path`; `OwnLayer { fragments, folder }` is
  the third argument): `own_fragment_path(target)` for a draft being applied or previewed, `.ctxm/own/<target>` for the
  applied layer (neither is a library path, so it is never read from the store); `target`, `merge_type` and `render` as
  the draft gives them.
- `source` is `OWN_LAYER` (`.`), a name `check_relative` refuses, so no template is ever mistaken for it;
  `FlatEntry::is_own` asks. The preview prints it as `from .`. `Flattened::template` still lists only templates.
- Each target is checked by `check_relative` and must appear once; a refusal is `InvalidEntry` with template `.` and
  entry `own fragment <n>`. Case clashes and `.ctxm/` targets are the draft's checks (`Draft::validate`).

Rendering reads `render` and the variables: `../../rendering/README.md`.

A template is marked `included` only after it is walked, and the stack is checked first, so a cycle between two
siblings (`a` links `b` and `c`; `b` ↔ `c`) is found. A walk that marks a node seen when it lists it, before it
walks it, never meets that cycle: check any new walk against this shape (`../lineage.md` does).
