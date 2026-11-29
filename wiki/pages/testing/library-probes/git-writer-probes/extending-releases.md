---
covers: [crates/library-git/src/write/release.rs, crates/library-git/src/write/release/**, crates/library-git/src/write/manifest_change.rs, tests/e2e/src/release_writing.rs, tests/e2e/tests/library_release*.rs]
reviewed: 2026-11-27
---
# Extending the release write

Where to start reading the git adapter's release write, how to add a refusal or a step to it, and what a change must
keep.

## Reading order
1. `crates/library-git/src/write/release.rs`: `store_release` runs the checks in order, then `Releasing::run` writes.
2. `write/release/naming.rs`: `new_tag_name`, the tag's name checked against git's rules and the library's tags.
3. `write/release/publish.rs`: the two references, tag then branch, and taking the tag away.
4. `write/manifest_change.rs`: the new `template.toml` text in the tree, the working tree and the index; a description
   save uses it too.
5. `tests/e2e/src/release_writing.rs`, then `tests/e2e/tests/library_release.rs`, `library_release_names.rs`,
   `library_release_refusals.rs`, `library_release_failures.rs`, and `write/release/publish/tests.rs`; each test opens
   with the break it catches.

## Adding a refusal
1. A check that reads only, called from `store_release` (or `new_tag_name` for a name) before `Releasing::run`, so
   nothing is written when it refuses.
2. The refusal is a core word: a `ReleaseError` or `WriteError` variant, or a `NameRefusal` reason. A new one changes
   the core first (`../../../core/library/versions/port/extending/port-changes.md`), with the double refusing it; the
   adapter follows.
3. A test in the `library_release*.rs` file of its kind, sending the case through `planned` and
   `refused_writing_nothing`, asserting the refusal as a value.
4. Its line in `releases.md`.

**Worked example:** a tag in the way that is no release. `tag_beside` finds any tag above or below the name; `beside`
names a release with `BesideRelease` and any other tag with `BesideTag`, a `NameRefusal` reason added in the core first
(its words, a test on the double), then the adapter. Its test is
`a_tag_that_is_no_release_in_the_way_is_refused_naming_that_tag`.

## Adding a step to the write
A step that can fail after the checks writes only what no reference names (an object), or something
`ManifestChange::undo_worktree` or `take_away` puts back; where putting back fails, `taken_back` answers
`ReleaseError::Unfinished` naming what is left, never the cause alone. A new reference goes in `publish`, moved only
from the value read at the checks (`reference_matching`), and is put back if a later step fails. Test it with a held
lock (`library_release_failures.rs`, compared by `state_of`) and, for a race, by calling `publish` directly.

## What must not change
- Every refusal comes before the first object is written: `refused_writing_nothing` compares `.git` byte for byte. The
  branch that moves is the one the checks read (`Publication::branch`); `publish` never reads `HEAD`.
- A tag is created only as a new one (`force` false) and never moved, replaced or deleted, except the one this write
  made, while it still names this write's tag object.
- The tag is made before the branch moves, and the branch moves only from the parent.
- The tag is annotated, its tagger time is the release time, and the answer is the release as `list_releases` reads it
  back.
- `releases::release_named` (which calls `Tag::is_valid_name`) is the one rule for a name in the listing and in the
  write: a name git refuses as a tag is never a release. A change to the rule goes there.
- The adapter stores the core's released text as it is; it never edits a link.
