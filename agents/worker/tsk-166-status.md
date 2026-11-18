# TSK-166 status

Branch `task/TSK-166-cli-status-registry`. Done and committed: status (human + porcelain trailing template fields),
registry e2e (already correct), docs/cli.md status/registry parts, wiki (status-and-diff, porcelain, registry).

Blocked (Exception, input-required): `update --all` on a project with several templates is refused by
`applied_named` in `crates/cli/src/commands/update/planner.rs`, outside scope. Needed change (verified locally, e2e
passed): replace the `match` in `applied_named` with
`if !history.templates.iter().any(|applied| applied.name == template) { return Ok(None); }`, delete
`several_templates` (then unused) and the "(TSK-166) several are refused" doc sentence.

Then, once in scope:
- add the e2e test `update_all_plans_each_project_once_and_the_one_with_two_templates_with_both` (plus
  `NIX_ONLY`, `with_a_nix_only_project`) to `tests/e2e/tests/cli_several_templates_status.rs`: dry-run
  `update --all nix` from the home over `project` (game-code, nix) and `<home>/nix-only` (nix); one `project <path>`
  heading each, one `update templates game-code, nix (`, one `update template nix (`.
- docs/cli.md line ~164: replace "A project with several templates ... fails with an error" with "is updated with
  all its templates, as `ctxm update` in it would".
- wiki: update-all/README.md flow step 2 (`applied_named`: several now go through), update-command.md line on
  `applied_named` (outside scope: proposed or librarian).
- Proposed `porcelain-up-to-date-conflicted-unused.md`: not folded in, its fix needs `commands/update.rs` (outside
  scope).
