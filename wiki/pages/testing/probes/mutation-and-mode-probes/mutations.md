---
covers: [crates/library-git/src/**, tests/**]
reviewed: 2026-11-30
---
# Mutation probes in a copy

How a reviewer applies mutations to a write when the base cannot run the new tests, and how to compare resubmissions.
On-disk modes and umasks: `README.md`.

## Mutation probes
- When the base commit cannot compile the new tests ("each new test fails on the base" cannot be run), mutate
  instead: `git archive <commit> | tar -x -C ctxm/tmp/<task-name>/mut`, one `sed -i` undo per case, its own
  `CARGO_TARGET_DIR`, the copy's `scripts/test.sh --crate <crate> --offline` once per crate
  (`../../../development/git-work/recipes.md`, probe from a copy), grep `FAILED`. Five mutations took about 3 minutes.
- **Stale crate:** `git archive` gives every file the commit's mtime, so with one shared target dir a file restored
  by the next fresh copy is older than the last build and cargo keeps the previous mutant (a core mutant leaked into
  the next case). Use one target dir per mutation, or `touch` the tree after extracting.
- A branch keyed on a value the core derives injectively from another (`owned_path` from the source path) cannot be
  reached with a consistent store: no test can catch a mutation there, and none is needed.

## Resubmissions
Diff the previous round's probe output against the resubmission's, not only the base against the branch: the only rows
that change should be the fixed ones, which shows that a refactor changed nothing else.

- **Mutations in a copy:** reverting whole files to the base (`git show <base>:<file> > <copy>/<file>`) is the quickest
  "old code with new tests" probe; the host has no `python3`, so edit with `sed`. A test that swaps `{:?}` for
  `escaped` cannot fail on old code for a `&str` (same text); only paths (`OsStr` Debug prints `\xFF`) and double
  escaping differ.

- **Script with a guard (TSK-033):** one function per case: `git archive <commit> crates Cargo.toml Cargo.lock tests
  scripts | tar -x` into its own folder, one `sed -i`, then `git diff --no-index --quiet` of the mutated file against
  the worktree's. Equal means the `sed` matched nothing: report "not applied", not "no test caught it". Own
  `CARGO_TARGET_DIR` per case, the copy's `scripts/test.sh --crate <crate> --offline`
  (`../../../development/git-work/recipes.md`, probe from a copy; without `scripts/`, the hand run there), grep the
  failed test names. Seven cases over three crates took about 4 minutes inside
  `nix develop <worktree> --command bash <script>`.
- An error whose `Display` escapes can be probed by swapping to `{:?}` when the test input holds a quote: Debug adds
  outer quotes, so the test fails even for a `&str`.
- A mutation that drops a plan-identifier input derived from already hashed text (`base_executable` in
  `unapply/identity.rs`, `clears_executable` in `apply/identity.rs`) survives by construction: not a missing test.
