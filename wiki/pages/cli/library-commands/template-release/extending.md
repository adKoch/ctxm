---
covers: [crates/cli/src/cli/template.rs, crates/cli/src/commands/template/release.rs, crates/cli/src/commands/template/release/**, crates/cli/src/porcelain/release.rs, tests/e2e/tests/cli_template_release*.rs]
reviewed: 2026-11-27
---
# Extending `ctxm template release`

Where to start reading the command, the pattern it sets for a command that writes the library from a reviewed plan, how to add a refusal or a record, and what must not change.

## Reading order
1. `crates/cli/src/cli/template.rs`: `TemplateReleaseArguments`.
2. `crates/cli/src/commands/template/release.rs`: `run`, then `Releasing::run`, which holds the whole flow, then `plan`, `store` and `refused`.
3. `release/confirmation.rs`, `release/review.rs`, `release/question.rs`, in call order.
4. `crates/cli/src/porcelain/release.rs`: the three records and `FileMode`.
5. The tests, `tests/e2e/tests/cli_template_release.rs`, `cli_template_release_refusals.rs`, `cli_template_release_streams.rs`; each opens with the break it catches.

## The pattern
For a command that writes the library from a plan the owner reviews:
- A struct named for the step (`Releasing`) holds the opened adapter, the arguments and the output. Its `run` decides and delegates, in this order: plan, `--yes` check, review, dry run, agreement, store.
- `plan()` is the one core call. It is called again after a `y` with the same adapter, and the identifiers are compared.
- `Confirmation` (`check_same_plan` before anything is printed, `agreed(plan, plan_again, output)`) names the command to run again in its refusals.
- `review.rs` prints from one plan: `print` (records or lines), `print_dry_run`, `print_released`. The records live in `porcelain/<command>.rs`; a classifying word is decided once (`FileMode::of`) and both outputs match on it.
- Every refusal is the core's or the store's `Display`, through one `refused`: the CLI words nothing about the domain.

## Adding a refusal
1. It belongs to the plan (`ReleasePlanError`, `../../../core/library/versions/releasing/extending.md`) or to the store (`ReleaseError`); the CLI prints it unchanged, so no CLI code changes.
2. A binary test in `cli_template_release_refusals.rs`: `assert_refused(&sandbox, arguments, reason)` answers `y`, checks exit 1, one `error:` line holding `reason`, and the library folder byte for byte. A case about what the process is given (stdin, stdout, an argument's bytes, the environment) goes in `cli_template_release_streams.rs`, with `release_command` and `answered_yes`.
3. Its words in the refusal paragraph of `docs/cli.md`.

**Worked example:** the name the library cannot use beside a tag that is no release (`NameRefusal::BesideTag`, from 3G). No CLI code: `refused` prints the store's line. The test `a_name_the_library_cannot_use_in_a_release_is_refused_naming_it_and_why` adds a lightweight tag `group` beside the template `group/inner` and expects `it would sit beside the tag `group``; `docs/cli.md` names `group/inner@1.0` beside a tag `group`.

## Adding a field or a record
- A new field goes last on its record and a new need is a new kind (`.claude/rules/cli.md` 4). A classifying field takes a fixed word from a `match` in `porcelain/release.rs`; the human line takes its words from the same value.
- Change `docs/cli.md`'s row and the expected records of `porcelain_gives_the_release_its_files_and_the_stored_release`.
- A new kind of reviewed file (a `TemplateFile` variant) needs an arm in `file_path`, `file_source` and the review's `file_line`; the compiler names each.

## What must not change
- A `--yes` identifier is compared before anything is printed, and the review is printed before the question, so a closed pipe ends the command before it asks.
- After a `y` the plan is made again; nothing is stored when its identifier changed.
- The question defaults to No: only `y` or `yes` releases, and the end of the input is exit 3.
- Exit codes 0, 1 and 3 only; a new code is the owner's decision.
- Each refusal keeps its binary test (`.claude/rules/network-security.md` 13 and 14).
