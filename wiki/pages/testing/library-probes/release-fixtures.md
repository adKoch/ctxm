---
covers: [tests/e2e/src/release_tags.rs, tests/e2e/src/release_tags/**, tests/e2e/src/released_templates.rs, tests/e2e/src/legacy_sandbox.rs, tests/e2e/src/release_writing.rs]
reviewed: 2026-11-30
---
# Release fixtures

The e2e library's builders for a library with releases, honest or hostile, a release stored through the git adapter and
a project locked by 0.7 (REQ-010); the tools table is `../helper-tools/tools.md`.

One call per case. A release call takes the library and a `ReleaseTag`: `ReleaseTag::on(&commit, "coding", "2.0")` is a
hand-made tag without a time, `.at(100)` adds one.
- `release_tags`: `release`, `release_packed` (in `packed-refs`), `move_release`; on no commit `release_on_tree`,
  `release_on_blob`, `release_following_branch`; `release_without_tagger`; `tag_outside_grammar` (`coding@../x`); a
  damaged tag file (`release_tags/damaged.rs`).
- `released_templates`: `commit_template` and `release_template` write the template too (a name prefix is `coding-extra`
  released); `release_each(&library, &CODING_AS_ACCEPTED)` gives the acceptance order, `CODING_TIMES_AGAINST_COMMITS`
  one only the tags' times give; `versions_listed` reads it back.
- `release_writing`: a release stored as an entry point stores it: `planned(library, template, version)` (the core's
  plan, panics when the core refuses), `store`, `refused_writing_nothing` (every file of the folder, `.git` included, as
  before), `state_of` (branch, tags, index and working tree as git reports them, for a failure after the commit) and
  `game_linking_coding()`.
- `legacy_sandbox::locked_by_0_7()`: a project locked by 0.7 (lock version 6); the 0.7 text is built by `text_of`, not
  by the 0.7 binary; `scripts/probe-0.7-project.sh` compares it with what ctxm 0.7.0 leaves
  (`../../development/scripts/probe-tools.md`). Its commits, like those of `coding_released` and
  `game_linking_coding`, are signed at one fixed second (`LibraryRepo::signing_at_a_fixed_second`), so the ids are
  the same on every run (`../e2e/fixtures-with-releases.md`). The other 0.7 project,
  `draft_sandbox::own_part_locked_by_0_7()`, takes only its lock from 0.7.

These builders are the e2e library's only. The git adapter's own tests write their damaged tag files and `packed-refs`
by hand, with `git2` and `fs` (`crates/library-git/src/tests/all_releases.rs`,
`../../core/library/versions/port/listing-all.md`).

Adding a case: read `release_tags.rs`, then `released_templates.rs`, then `legacy_sandbox.rs`.
- Another hostile target is a function in `release_tags/targets.rs` that picks the object and calls `add_tag`; another
  scenario is a `const` list of `TemplateRelease` beside `CODING_AS_ACCEPTED`.
- Keep: names are checked by the core's grammar (a `ReleaseTag` panics outside it, `tag_outside_grammar` inside it); a
  `packed-refs` line goes through `release_tags/packed.rs`, as git refuses to create such names; the owner's signature
  is read from the library, never copied; `legacy_sandbox` holds 0.7's lock and registry itself and never calls the
  binary or the core, which write the newest lock; `own_part_locked_by_0_7` is not that kind: its project is today's
  output with only the lock replaced.
