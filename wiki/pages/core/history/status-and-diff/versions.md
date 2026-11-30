---
covers: [crates/core/src/status/versions.rs, crates/core/src/status/versions/**]
reviewed: 2026-11-28
---
# A project's version facts

What the core says about the versions of a project's templates, for `ctxm status` (REQ-010 §2.5, f, g; behaviour
`check-project-versions`); `README.md` has the file states.

`project_versions(library, &templates)` reads each template at the pin the lock records (a version at its release, a
commit as `ReadFrom::Commit`, never `Now`) and gives `ProjectVersions { warnings, clashes }`. A version pin whose
release moved or is gone is refused first (`check_version_pins`, `ProjectVersionsError::Pin`); nothing is written.

## Warnings
In the lock's order, per template its release state first, then its links to older versions (the linked template's name,
then the version nearest the latest first, each once). Each has a fixed word from `ProjectWarning::name()`
(`words/warning.rs`)
and a one-line `Display`.
- `Unreleased { commit }` (`unreleased`): the template has no release; the project uses it at a commit (f).
- `NewerVersion { pinned, latest }` (`newer-version`): a version pin the latest release outranks. A commit pin names no
  version to compare.
- `LinksOlder { linked, links, latest }` (`links-older`): a link of the template, read as pinned, names a version of
  `linked` that is not its latest. A link without a version is read where its linker is read, so it names no version to
  compare and is not warned.

## Clashes
`clashes_listed` over the pinned templates (`../../library/versions/two-versions/clash.md`), grouped per template and
pair of pins (`ClashGroup` in `library/clash/groups.rs`, shared with the plans: both pins, the remedy, its `entries`),
in the order the pairs first appear. `headline()` is the group's one line. The remedy is tried at the project's pins: a
newer release of a template the project lists at a version is read in its place. Main's decision (4B inspection): one
line per pair, its entries under it.

Tests: `crates/core/src/status/versions/tests.rs` and `tests/` beside it (the remedy, the pin refusals, the order of
older links); the grouping is tested in `crates/core/src/library/tests/clash_groups.rs`.
