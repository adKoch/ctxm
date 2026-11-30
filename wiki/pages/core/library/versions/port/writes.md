---
covers: [crates/core/src/library/releases/writer.rs, crates/core/src/library/releases/unfinished.rs, crates/core/src/library/releases/template_name.rs, crates/core/src/library/tests/release_writing.rs, crates/core/src/library/tests/release_plan_writes.rs]
reviewed: 2026-11-27
---
# Storing a release

The write side of the versions port: `ReleaseWriter::store_release` stores a template's released `template.toml` and its
version as one step, or stores nothing.

- **Rule (REQ-010 §3):** a released version never changes: its tag never moves, and a release with no change is refused.

The port keeps the first half: a version a template already has is refused, never moved or replaced. Refusing a release
with no change belongs to the plan of a release (`../releasing/README.md`). The git adapter implements the write
(`git-adapter.md`).

## What is given: `NewRelease`
| Field | Holds |
|---|---|
| `template` | the local template's name, a `TemplateName`: checked by `check_relative` and read as a whole, so no unchecked name reaches the store |
| `version` | the `Version` the release gets |
| `manifest` | the whole text of the template's `template.toml` as released: where it links another template without a version, the released text names the version it stays on (REQ-010 §2.3) |
| `read_at` | the library's identifier when the release was planned |

The core writes the released text; a store never edits a link.

## What `store_release` does
- Every release is one new change of the library (in git a commit on the checked-out branch), and the version is
  recorded on that change. The released text replaces the template's `template.toml` in it; a text equal to the stored
  one makes a change of no file.
- So a release always moves the library's identifier: every plan made before it, of this template or another, is `Stale`
  after it. A release recorded on `read_at` would leave such plans standing: a link written as the version that was the
  latest when it was planned, a second version reviewed against the first one's predecessor.
- A release made outside ctxm (a tag added by hand) moves no identifier; the port cannot see it, and the trait doc says
  so (the owner accepted this limit, Q-O11). The same version tagged by hand is still `AlreadyReleased`.
- It returns the `Release` as `list_releases` will list it: the commit that holds the released text, and the time of the
  store's clock. The core has no clock.
- All or nothing: on an error the library, its releases and whatever the user keeps beside it are as they were
  (`.claude/rules/multi-component.md`, rule 4). The one exception is `ReleaseError::Unfinished`: the store stopped after
  it began to write and could not take all of it back. It names what is left (the tag, on a commit no branch holds, or
  the `template.toml` that may hold the released text) and says what to do, and never says "nothing was written".

## Refusals
Each refusal, when it is answered and how it prints: `write-refusals.md`.

Tests: `crates/core/src/library/tests/release_writing.rs`, on the double (`double.md`): a write that fails after the
change, a name beside a tag that is no release and a stopped release that keeps its first cause;
`crates/core/tests/contract/release_store/writes.rs`, for every store: a release that changes no file still makes every
plan from before it stale, and each refusal leaves the library as it was; `release_plan_writes.rs`: a planned release
stored stale, over a hand-made tag, or under a name the store refuses.
