---
covers: [crates/library-git/src/write/release.rs, crates/library-git/src/write/release/**, crates/library-git/src/write/manifest_change.rs, crates/library-git/src/write/manifest_change/**]
reviewed: 2026-11-27
---
# Probing a release write

How to probe `store_release` on `GitLibrary` (REQ-010 §2.2) so that every refusal writes nothing and a failure after the
commit leaves no new commit on the branch and no new tag.

A release is checked in full before anything is written: the branch (`DetachedHead`), the identifier (`Stale`), the
template (`UnknownTemplate`), the tag's name (`write/release/naming.rs`: `UnusableName`, `AlreadyReleased`) and
`template.toml` (`Unsaved`). Then come the objects (blob, tree, commit, tag object, on no reference), the working tree
and the index, and last the references (`write/release/publish.rs`): the tag, created only as a new one, then the branch
chosen at the checks, moved only from the parent; nothing there reads `HEAD` or refuses what the checks could see. A
commit made since is `Stale`. A failure of the branch deletes the tag, while it still names the release's tag object; a
tag or a `template.toml` that cannot be taken back is `ReleaseError::Unfinished`, naming it.

## Tests
`tests/e2e/tests/library_release*.rs` on `tests/e2e/src/release_writing.rs` (`planned`, `refused_writing_nothing`,
`state_of`), and the races in `crates/library-git/src/write/release/publish/tests.rs`.
- A refusal: `refused_writing_nothing` compares every file of the repository folder, `.git` included.
- A failure after the commit leaves unreferenced objects and reflog lines, so it is compared by `state_of`: the branch's
  tip, every tag, `status_lines` and the working tree's bytes.
- A failure is a held lock another git process would hold: `.git/refs/tags/<name>.lock` (the tag fails),
  `.git/refs/heads/<branch>.lock` (the branch fails, the tag is taken away).
- A tag, a commit or another branch checked out between the checks and the references cannot be timed from outside:
  `publish` is called directly with the objects ready. A tag that cannot be deleted again holds its own lock after
  `create_tag`. `write/release/tests.rs` checks what `taken_back` answers; `write/manifest_change/tests.rs` that an undo
  keeps what the user staged since.

## Names
- libgit2's `Tag::is_valid_name` is git's rule for a tag name: it agrees with `git check-ref-format` on `my notes`,
  `a..b`, `a~b`, `x.lock/y`, `.hidden`, a DEL, and refuses `-coding` as `git tag` does. Template names `check_relative`
  passes and git refuses: spaces, `~ ^ : ? * [`, `..`, `@{`, a segment ending `.lock` or starting `.`.
- Git cannot keep a tag beside a folder of tags of the same name. libgit2 refuses a loose pair with an OS error
  (`could not remove directory ... parent is not directory`), a packed pair with "collides with existing one", so the
  adapter looks first: each folder of the name as a tag (file, damaged file, packed line), and every tag below the name
  (listed references and `loose::tag_files`).
- Beside a release the refusal is `BesideRelease` naming it; beside a tag that is no release (`group` for `group/inner`)
  it is `BesideTag { tag: "group" }`.
- A tag of the name in any form (file, packed line, a file git cannot read) is `AlreadyReleased`, never replaced.

## Probed, not saved
Probe crate: `../git-adapter-probes.md` (REQ-010-3G). A bare library gets the commit and the tag; an executable
`template.toml` keeps 100755 in the commit and on disk; a held `.git/index.lock` fails before any reference moves, and
the same release is stored once it is gone; `git fsck --strict` passes and `git cat-file -p <tag>` shows the tag object
with its tagger line; a release in a linked worktree moves that worktree's branch and writes the tag in the common
folder, listed from the main worktree.

Not probed: case-insensitive filesystems (`Coding@1.0` beside `coding@1.0`), a damaged tag file below the name whose
name is not UTF-8 (libgit2 then fails the tag, after the checks), a concurrent writer racing the working tree.
