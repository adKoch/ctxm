---
covers: [crates/core/src/library/lineage.rs, crates/core/src/library/lineage/**, crates/core/src/library/tests/lineage.rs, crates/core/src/library/tests/lineage_problems.rs, crates/core/src/library/tests/versioned_link_problems.rs]
reviewed: 2026-11-27
---
# What a template inherits from

`library::lineage` lists the templates one template links, directly or through another template, and the sources it
was forked from, read from the `template.toml`s as stored and never failing on a broken link.

Built in TSK-131 (REQ-006) for the API's `listTemplates` and `getTemplate` (`../../server/api-contract.md`); the web UI
shows it (TSK-132). The format is unchanged (REQ-006 §3): `link` entries and `forked-from` as
`templates/template-toml.md` writes them. A link with a version (`coding@2.0`) is listed by name and walked as at that
release (`versions/links/README.md`).

## The answer
`lineage(library, name, &manifest) -> Result<Lineage, StoreError>` takes the template's parsed manifest (both callers
have it). `Lineage { ancestors, problem }`, each `Ancestor { template, kind, in_library }`:
- **`Direct`:** the template's own links, in entry order. A template linked directly and also reached through a link
  is listed once, as direct (REQ-006 §2a.3): every direct link is listed before any is walked.
- **`Indirect { via }`:** a template reached only through links, each once (a diamond adds nothing), depth first in
  entry order. `via` is the template whose link reached it first, the immediate linker, so in `a → b → c → d` the
  entry `d` is via `c` (REQ-006 §2a.2).
- **`Forked { commit }`:** each `forked-from` entry in copy order, split at the last `@` (`joining.md`); `commit` is
  `None` when there is no `@`. Recorded, never followed: a source's own links are not walked.
- `in_library`: whether `read_template` finds it now. A deleted copy source or a missing link is listed with `false`;
  a non-canonical forked-from name is `false` without asking the store, which only takes canonical names.

## Problems never fail it
Only a store that cannot answer is an error (the API's `500 library-unreadable`). Everything else is kept as
`problem`, the first met, in the `LibraryError` words `flatten` would refuse with, and the walk goes on:
- a link name `check_relative` refuses: left out, `InvalidEntry` with the entry's label (as `EntryChecker::link`);
- a link back into a template being walked: left out, `Cycle` with the path (`a -> b -> a`); a self-link too;
- a missing linked template: listed (`in_library: false`), `UnknownTemplate` naming who links it;
- a version its template has no release of: listed, not walked, `UnknownVersion`, looked up first (before the
  cycle check, also for a template walked already), as `flatten` does;
- a linked template whose `template.toml` cannot be parsed: listed, its links unknown, `Unreadable`.
Fragment problems of a linked template (a missing fragment, an unknown merge type) are not looked for: the preview
reports them.

The order of discovery decides which problem is first: the direct links are checked before any is walked, so a
refused direct link name comes before a broken template further down.

**Listing and walking are kept apart.** `listed` decides that a template appears once; `walked` that each layer's links
are read once (`versions/two-versions/README.md`). Every link is still followed from each template that has it, unless
that layer was walked, so the check against the stack sees a cycle between two templates that were both listed first
(`a` links `b` and `c`, `b` ↔ `c`: `b -> c -> b`, as `flatten` reports). Skipping a link because its template is already
listed misses that cycle (review of TSK-131).

## Tests
`crates/core/src/library/tests/lineage.rs` (the kinds) and `lineage_problems.rs` (problems and cycles) and
`versioned_link_problems.rs` (a missing version in a diamond or a cycle), each compared with `flatten`, on an
in-memory store; the server's `crates/server/tests/contract/lineage.rs` (chain, reached both ways,
diamond, a copy with a deleted source, empty, cycles, missing).
