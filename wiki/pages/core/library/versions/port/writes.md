---
covers: [crates/core/src/library/releases/writer.rs, crates/core/src/library/tests/release_writing.rs]
reviewed: 2026-11-22
---
# Storing a release

The write side of the versions port: `ReleaseWriter::store_release` stores a template's released `template.toml` and its version as one step, or stores nothing.

- **Rule (REQ-010 §3):** a released version never changes: its tag never moves, and a release with no change is refused.

The port keeps the first half: a version a template already has is refused, never moved or replaced. Refusing a release with no change belongs to the plan of a release, which is not built yet. No adapter implements the write yet either.

## What is given: `NewRelease`
| Field | Holds |
|---|---|
| `template` | the local template's name, checked by `check_relative` |
| `version` | the `Version` the release gets |
| `manifest` | the whole text of the template's `template.toml` as released: where it links another template without a version, the released text names the version it stays on (REQ-010 §2.3) |
| `read_at` | the library's identifier when the release was planned |

The core writes the released text; a store never edits a link.

## What `store_release` does
- The released text replaces the template's `template.toml` as one change of the library, and the version is recorded on that change.
- A text equal to the stored one changes no file: the version is then recorded on `read_at`, as a description save that changes nothing writes nothing (`../../writes/editing-descriptions.md`).
- It returns the `Release` as `list_releases` will list it: the commit that holds the released text, and the time of the store's clock. The core has no clock.
- All or nothing: on an error the library, its releases and whatever the user keeps beside it are as they were (`.claude/rules/multi-component.md`, rule 4).

## Refusals: `ReleaseError`
| Refusal | When |
|---|---|
| `AlreadyReleased { template, version }` | the template has this version |
| `Write(WriteError::Stale)` | the library changed since `read_at` |
| `Write(WriteError::UnknownTemplate)` | no local template has this name |
| `Write(WriteError::Unsaved)` | the template's `template.toml` has changes of the user that are not committed |
| `Write(WriteError::DetachedHead)`, `Write(WriteError::Failed)` | as for any write to the library |

- `ReleaseError` wraps `WriteError` and adds no variant to it: the server maps every `WriteError` variant to an API error word (`crates/server/src/api/refusal.rs`), so a new one there changes the API contract.
- It prints as one line, the template's name escaped; `AlreadyReleased` says that nothing was written and to release another version.
- A template name the store cannot use in a release's name (`../README.md`, The tag) has no refusal of its own.

Tests: `crates/core/src/library/tests/release_writing.rs`, on the double (`double.md`): a stored release is listed at the commit that holds the released text, and each refusal leaves the library as it was.
