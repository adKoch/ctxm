---
covers: [crates/core/src/library/status.rs, crates/core/src/library/status/**, crates/core/src/library/release_plan/changed.rs, crates/core/src/library/tests/library_status.rs]
reviewed: 2026-11-27
---
# Library status

What the core says about the versions of the library's templates: the facts `ctxm library status` prints (REQ-010 §2.5, f; behaviour `check-library-versions`). Nothing is written.

- **Rule (REQ-010 f):** a template never released is *unreleased*.
- **Rule (REQ-010 §2.2):** a template whose files differ from its latest version is *unversioned*.
- **Rule (REQ-010 §2.5):** a template that links a version of another that is not the latest *links an older version*.

`library_warnings(library)` gives a `Vec<LibraryWarning>`: the templates in name order, each with its release state first (`Unreleased` or `Unversioned { latest }`), then its `LinksOlder { linked, links, latest }`, by linked template and then the older version nearest the latest first, each once. Each has a fixed word from `LibraryWarning::name()` in `words.rs` (`unreleased`, `unversioned`, `links-older`) and a one-line sentence from `Display`, names escaped.

## How each is found
- Every template's releases are read once, by its whole name (`Releases::of_template`: `team@2.0` is a template, not `team` at 2.0); a store walks its tags for each read.
- **Unversioned** is `release_plan::changed_since`: the review a release plan holds is not empty, the template's links without a version written as the latest versions first. So a template that links another without a version is unversioned once the other has a newer version: releasing it would change its `template.toml`. A link that cannot be written that way (to a template never released) is compared as written.
- **Links an older version** reads each template's links as flattening does (`EntryChecker::link`). A link without a version follows the latest, and a link to a version the template lacks is flattening's refusal (`UnknownVersion`); neither is a warning.

## Refusals
A template whose `template.toml` is refused, or one with a link whose name is refused, ends the status with that refusal, as flattening would; so does a store that cannot be read. A status never skips a template silently.

## Adding a warning
1. A variant of `LibraryWarning` (`status/warning.rs`) with its sentence in `Display`.
2. Its word in `LibraryWarning::name` (`words.rs`), then every place `../../../architecture/shared-words.md` lists.
3. Its check as a module of its own under `status/`, called from `library_warnings` in the order of the list above.
4. A test in `library_status.rs`, with the look-alike that is not warned about beside it.

Tests: `crates/core/src/library/tests/library_status.rs`.
