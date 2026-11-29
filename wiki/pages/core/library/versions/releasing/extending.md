---
covers: [crates/core/src/library/release_plan.rs, crates/core/src/library/release_plan/**, crates/core/src/library/tests/release_support.rs, crates/core/src/library/tests/release_planning.rs, crates/core/src/library/tests/release_plan_refusals.rs, crates/core/src/library/tests/release_plan_link_refusals.rs, crates/core/src/library/tests/release_plan_writes.rs, crates/core/src/library/tests/release_plan_marks.rs]
reviewed: 2026-11-27
---
# Extending release planning

Where to start reading the release plan, how to add a refusal or a kind of reviewed file, how to test one, and what a
change must keep.

## Reading order
1. `crates/core/src/library/release_plan.rs`: `ReleaseRequest`, then `plan_release`, which decides and delegates in the
   order of the checks (`refusals.md`).
2. `release_plan/version_check.rs`, `linked_versions.rs` with `link_text.rs`, `check_flattens` in `release_plan.rs`
   (over `library/overlay.rs`), then `template_files.rs`, `review.rs` and `marks.rs`, in call order; `template_files.rs`
   and `marks.rs` find a fragment's files with `library/landing.rs`.
3. `release_plan/plan.rs` (the types), `identity.rs` (the identifier), `error.rs` (the refusals and their one line
   each).
4. `releases/template_name.rs`: `TemplateName`, the checked name `NewRelease` holds.
5. The tests in `crates/core/src/library/tests/`: `release_support.rs`, then `release_planning.rs`,
   `release_plan_refusals.rs`, `release_plan_link_refusals.rs`, `release_plan_writes.rs`, `release_plan_marks.rs` (the
   code marks), and the read-back guard's in `release_plan/link_text/tests.rs`; each test opens with the break it
   catches.

## Adding a refusal to the plan
1. A variant of `ReleasePlanError` with one sentence: what is refused, which template and version, what to do, "nothing
   was written".
2. Its check as a function of its own, called from `plan_release` at its place in the order; a refusal that only the
   store can know goes to `ReleaseError` instead (`../port/extending/port-changes.md`), as `UnusableName` did.
3. A test in `release_plan_refusals.rs` (`release_plan_link_refusals.rs` for a link) that sends the case through
   `refused_plan`, which also checks the library's history is unchanged, with an accepted look-alike beside it.
4. Its line in `refusals.md`.

**Worked example:** `ReadsAsReleased` came with `AlreadyReleased`: `reads_alike` in `version_check.rs`, the variant,
`a_version_that_reads_as_one_the_template_has_is_refused` with `2.1-b`, `2.1.1-a` and `2.1` accepted, and point 3 of
`refusals.md`.

## Adding a kind of reviewed file
A file a template owns that the review does not show yet: a `TemplateFile` variant, read in `template_files.rs`
`files_of` at both states, hashed in `identity.rs` `hash_file` (a new word, never a reuse of `template.toml` or
`fragment`), and bump `IDENTITY_VERSION`. A test in `release_planning.rs` shows it created, changed and removed.

## Testing
- `coding_changed_since_2_0()`: `coding` released at 2.0 with `base` at 1.0, `base` released again at 1.1, then `coding`
  changed in every way the review shows; `CODING_AT_2_0`, `CODING_NOW` and `content_now()` are its texts and content.
- `plan_on(&library, template, version)` plans on a `MemoryLibrary`'s head, read at its commit, as an entry point does;
  `release` plans and stores; `refused_plan` and `refused_leaving_history` return a refusal after checking `history()`
  is unchanged.
- A store refusal is set up on the double (`../port/double.md`), never by knowing git's rules.

## What must not change
- The plan writes nothing and takes no writer; the identifier covers everything the release stores and the review shows.
- Every created or modified file that can run code where an apply writes it carries its marks, from the same `risks_of`
  an apply uses; marks follow from the content at `read_at`, which the identifier covers, so it needs no field for them.
- The latest is `Releases::latest`, never the last listed or the highest text.
- A link with a version stays as written; only the value of a versionless `link` changes in the text.
- No fallback: a linked template the library holds that was never released is refused, never released as written; a link
  to no template or to the template itself is refused by flattening, never told to release first.
- A refused release changes nothing, and each refusal keeps its abuse test (`.claude/rules/network-security.md`, 13 and
  14).
