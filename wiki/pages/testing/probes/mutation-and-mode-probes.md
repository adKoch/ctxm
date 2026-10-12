---
covers: [crates/library-git/src/**, tests/**]
reviewed: 2026-10-12
---
# Mutation probes and file-mode probes

## On-disk modes
- A test asserting an exact mode (`0o644`) of a file made with `OpenOptions::create_new` depends on the umask: it
  passes at 022 and fails at 002 (`0o664`) and 077 (`0o600`). Run the tests under `umask 022`, `002` and `077` (a
  script that sets the umask, then `cargo test`, inside `nix develop`). Assert only the bits the code sets: x bits
  (`mode & 0o111`), or compute the expectation from the umask.
- Git checks out an executable as `0o777 & !umask`. Forcing `0o755` makes a file group/world-readable under umask 077
  while its siblings are `0o600`. Adding x wherever r is set (`mode | (mode & 0o444) >> 2`) keeps the umask, no libc.
- "x bits equal r bits >> 2" alone does not catch a forced `0o755` (self-consistent at any umask). Compare the
  executable with a plain sibling written in the same run: `exec == plain | (plain & 0o444) >> 2`.

## Mutation probes
- When the base commit cannot compile the new tests ("each new test fails on the base" cannot be run), mutate
  instead: `git archive <commit> | tar -x -C agents/reviewer/tmp-task/mut`, one `sed -i` undo per case, its own
  `CARGO_TARGET_DIR`, `cargo test -p <crates> --offline`, grep `FAILED`. Five mutations took about 3 minutes.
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

- **Script with a guard (TSK-033):** one function per case: `git archive <commit> crates Cargo.toml Cargo.lock tests |
  tar -x` into its own folder, one `sed -i`, then `git diff --no-index --quiet` of the mutated file against the
  worktree's. Equal means the `sed` matched nothing: report "not applied", not "no test caught it". Own
  `CARGO_TARGET_DIR` per case, `cargo test -q --offline -p <crate>`, grep the failed test names. Seven cases over
  three crates took about 4 minutes inside `nix develop <worktree> --command bash <script>`.
- An error whose `Display` escapes can be probed by swapping to `{:?}` when the test input holds a quote: Debug adds
  outer quotes, so the test fails even for a `&str`.
- A plan identifier that hashes the lock text before cannot change when a value parsed from that lock is hashed too
  (`base_executable` in `unapply/identity.rs`), nor when a write-mode byte that follows from hashed inputs is
  (`clears_executable` in `apply/identity.rs`). A mutation that drops such a line survives by construction: it is
  not a missing test. Ten cases in `ctxm-core` took about 6 minutes; one `CARGO_TARGET_DIR` per parallel case is the
  slow part (a full core build each).
