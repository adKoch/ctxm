---
covers: [tests/e2e/src/library_repo.rs, tests/e2e/src/library_repo/layout.rs, tests/e2e/src/release_tags.rs, tests/e2e/src/released_templates.rs, tests/e2e/src/release_writing.rs, tests/e2e/src/legacy_sandbox.rs, tests/e2e/src/lock_pins.rs, tests/e2e/src/object_ids.rs, tests/e2e/src/object_ids/clock_guard.rs, tests/e2e/src/two_versions.rs, tests/e2e/src/two_versions/clashing.rs, tests/e2e/src/unread_clashes.rs, tests/e2e/src/draft_sandbox.rs, tests/e2e/src/expected_runs.rs]
reviewed: 2026-11-30
---
# Fixtures with releases, locks and drafts

Libraries with releases, projects with pins, drafts and own parts.

- Libraries with releases, and a project locked by 0.7 (REQ-010): `release_tags`,
  `released_templates`, `release_writing`, `legacy_sandbox`: `../library-probes/release-fixtures.md`.
- A project with a draft or an applied own part (REQ-011): `draft_sandbox::drafted_rules()`,
  `applied_own_part_reading_a_default()`, `own_part_locked_by_0_7()` (its lock as 0.7 wrote it). The draft tests run
  them with `expected_runs::ok(&sandbox, args)` (empty stdin, exit 0), `refused` (exit 1, project unchanged) and
  `refused_naming` (the same, and stderr says the reason); the update pin tests use `agreed` (answers `y`, exit 0) and
  `refused_despite_yes` (a Yes ready, exit 1, the reason in stderr, the whole home unchanged). Both refusals also
  compare the sandbox's library, which sits outside the home (`expected_runs::snapshots`).
- Pins in a lock (`lock_pins`): `pinned_to_version`, and the sandboxes `pinned_to_a_moved_release()` and
  `pinned_to_a_gone_release()` (the server's `incoming_pins.rs` uses them too);
  `pin_template_to(&sandbox, template, pin)` writes any pin into the lock. The ids a hostile pin is made of are
  `object_ids`: `tag_object_on_head`, and the digits a blob (`blob_sharing_digits_with_head`), a commit
  (`commit_sharing_digits_with_head`) or a second blob (`blobs_sharing_digits_no_commit_has`) shares, and an unreachable
  commit with a blob sharing its digits (`commit_and_blob_sharing_digits`, digits with a letter). Each hashes candidates
  and writes only the one found. The head's digits (`digits_only_the_head_has`) are at least four and as many more as it
  takes for no other object to start with them, at most five. The head helpers take only a library whose commits are
  signed at one fixed second in 2023 (`LibraryRepo::signing_at_a_fixed_second`, used by `coding_released`,
  `locked_by_0_7` and the pin tests' `unapplied`; commits the clock signs later in a test stay newer), whose ids are the
  same on every run, so no test fails for the clock's choice of ids: a head that needed more than five digits would fail
  on every run, and its fixture would be changed. A search for n digits expects about 16^n hashes and stops at 16^(n+1),
  so at five digits about 16.8 million at worst. `object_ids_distinct.rs` checks the rule on such a library.
- The clock guard (`object_ids/clock_guard.rs`) runs first in every head helper. It reads every commit and tag object
  of the library, loose or packed, and refuses one whose author, committer or tagger second is after `FIXED_SECOND`
  ("signed by the clock"), or an object it cannot read. A fixture's own fixed seconds (`signature_at`,
  `ReleaseTag::at`) stay at or below `FIXED_SECOND`. It reads signatures only: a blob with run-dependent bytes, or an
  object stored after the helper returns, is the fixture's or test's own care.
- A panic inside a `git2` callback (`Odb::foreach`) is caught; with a positive stop value the call returns `Ok` and
  later callbacks are refused, and the next failing `git2` call on that thread raises the stored panic. Collect
  inside the closure and assert after the call, as the clock guard does.
- Two versions of a template (`two_versions`): `two_versions_library_of(&Clashing)` names the clashing template, its
  fragment and its target (`CODING` is the usual); `two_versions_under_tools_of` adds `python` released as 1.0 and
  1.1 and `tools` linking `python@1.0`. The server's `clash_support.rs` builds on them; `release_python` takes the
  clashing template's name.
- Clashes that stay unread (`unread_clashes`): `unreadable_remedy()` breaks the manifest of `python@1.1`, a release
  the remedy trial reads; `update <template>`, `unapply --template` and `draft show` go on with the note
  (`cli_plan_clashes_unread.rs`), while `update --all`, which lists the templates, stops with exit 1.
  `clash_whose_trial_release_is_lost()` loses only the tree of `python@1.1` (`release_tags::lose_release_tree`) under
  a clash with no remedy, which the trial opens anyway: the clash stays unread after every template moves and
  `update --all` runs, for `cli_update_all_unread.rs`.
