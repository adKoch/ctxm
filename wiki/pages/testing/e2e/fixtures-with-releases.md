---
covers: [tests/e2e/src/release_tags.rs, tests/e2e/src/released_templates.rs, tests/e2e/src/release_writing.rs, tests/e2e/src/legacy_sandbox.rs, tests/e2e/src/lock_pins.rs, tests/e2e/src/object_ids.rs, tests/e2e/src/two_versions.rs, tests/e2e/src/two_versions/clashing.rs, tests/e2e/src/unread_clashes.rs, tests/e2e/src/draft_sandbox.rs, tests/e2e/src/expected_runs.rs]
reviewed: 2026-11-29
---
# Fixtures with releases, locks and drafts

Libraries with releases, projects with pins, drafts and own parts.

- Libraries with releases, and a project locked by 0.7 (REQ-010): `release_tags`,
  `released_templates`, `release_writing`, `legacy_sandbox`: `../library-probes/release-fixtures.md`.
- A project with a draft or an applied own part (REQ-011): `draft_sandbox::drafted_rules()`,
  `applied_own_part_reading_a_default()`, `own_part_locked_by_0_7()` (its lock as 0.7 wrote it). The draft tests run
  them with `expected_runs::ok(&sandbox, args)` (empty stdin, exit 0) and `refused` (exit 1, project unchanged); the update pin tests use
  `agreed` (answers `y`, exit 0) and `refused_despite_yes` (a Yes ready, exit 1, the reason in stderr, the whole home
  unchanged). Both refusals also compare the sandbox's library, which sits outside the home (`expected_runs::snapshots`).
- Pins in a lock (`lock_pins`): `pinned_to_version`, and the sandboxes `pinned_to_a_moved_release()` and
  `pinned_to_a_gone_release()` (the server's `incoming_pins.rs` uses them too); `pin_coding_to(&sandbox, pin)` writes
  any pin into the lock. The ids a hostile pin is made of are `object_ids`: `tag_object_on_head`, and the digits a
  blob (`blob_sharing_digits_with_head`), a commit (`commit_sharing_digits_with_head`) or a second blob
  (`blobs_sharing_digits_no_commit_has`) shares. Each hashes candidates and writes only the one found. The digits are
  at least four and as many more as it takes for no other object of the library to start with them, so no test fails
  for the clock's choice of ids (`object_ids_distinct.rs`).
- Two versions of a template (`two_versions`): `two_versions_library_of(&Clashing)` names the clashing template, its
  fragment and its target (`CODING` is the usual); `python`'s releases are `release_python_1_0` and
  `release_python_1_1_on_3_0`, taking the clashing template's name. The server's `clash_support.rs` builds on them.
- Clashes that stay unread (`unread_clashes`): `unreadable_remedy()` breaks the manifest of the release the remedy
  reads, which stops every command that lists the templates; `clash_whose_remedy_release_is_lost()` loses only that
  release's tree (`release_tags::lose_release_tree`), the clash stays unread after every template moves and
  `update --all` runs, for `cli_update_all_unread.rs`.
