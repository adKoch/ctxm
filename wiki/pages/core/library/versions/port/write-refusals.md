---
covers: [crates/core/src/library/releases/writer.rs, crates/core/src/library/releases/unfinished.rs, crates/core/src/library/tests/release_writing.rs, crates/core/src/library/tests/release_plan_writes.rs]
reviewed: 2026-11-28
---
# Refusals of a release write

Every `ReleaseError` that `ReleaseWriter::store_release` answers, when it does, and how it prints (`writes.md`).

| Refusal | When |
|---|---|
| `AlreadyReleased { template, version }` | the template has this version |
| `UnusableName { template, version, reason }` | the store cannot hold a release of this name; `reason` is a boxed `NameRefusal`: `ReferenceRules` (git's rules for a tag name refuse it) , `BesideRelease { template, version }` (the name sits beside that release, as `team@2.0/more@1.0` beside `team@2.0`) or `BesideTag { tag }` (beside a tag that is no release, as `group/inner@1.0` beside `group`) |
| `Write(WriteError::Stale)` | the library changed since `read_at` |
| `Write(WriteError::UnknownTemplate)` | no local template has this name |
| `Write(WriteError::Unsaved)` | the template's `template.toml` has changes of the user that are not committed |
| `Write(WriteError::DetachedHead)` | the library has no branch checked out, so the release's change would belong to no branch |
| `Write(WriteError::Failed)` | as for any write to the library |
| `Unfinished(Box<Unfinished>)` | the store stopped after it began to write and could not take it all back: it names the tag or the file left and why it stopped. Only `ReleaseError::stopped(release, cause, LeftBehind { tag, file })` makes one: with nothing left it answers the cause alone, and a cause that is itself unfinished gives its own cause, while what that one left stays named |

- `ReleaseError` wraps `WriteError` and adds no variant to it: the server maps every `WriteError` variant to an API
  error word (`crates/server/src/api/refusal.rs`), so a new one there changes the API contract.
- It prints as one line, the template's name escaped (the variants hold the name as a text, so they escape it
  themselves), ending "nothing was written", except `Unfinished`, which says what is left and how to remove it, and
  gives its cause in a few words of its own; `AlreadyReleased` says to release another version, `UnusableName` says why
  (a `NameRefusal` prints its own words, the other release's name escaped) and to rename the template or release another
  version. The plan's `AlreadyReleased` prints the same sentence (`already_released`).
- `UnusableName` carries the template, the version and a typed reason with its facts, never the store's text; only the
  store knows its naming rules, so the double refuses it only when told to (`double.md`).

Tests: `crates/core/src/library/tests/release_writing.rs` (`a_release_whose_write_fails_leaves_the_library_as_it_was`),
`release_plan_writes.rs` (a planned release stored stale, over a hand-made tag, or under a name the store refuses).
