# File modes: umask-dependent assertions and mutation probes (TSK-025 review, round 1)

- A test that asserts an exact on-disk mode of a file created with `OpenOptions::create_new` (`0o644`) depends on
  the process umask: it passes at 022 and fails at 002 (0o664) and 077 (0o600). Probe with the umask changed before
  `cargo test` (a script that runs `umask 002` then the tests, inside `nix develop`). Assert only the bits the code
  sets (`mode & 0o111`), or compute the expectation from the umask.
- Git checks out an executable as `0o777 & !umask`; forcing `0o755` makes a file group/world-readable under umask 077
  while its siblings are `0o600`. Adding x where r is set (`mode | (mode & 0o444) >> 2`) keeps the umask without libc.
- "Each new test fails on the base commit" when the base does not compile the tests: run mutation probes instead.
  `git archive <commit> | tar -x -C agents/reviewer/tmp-task/mut`, `sed -i` one undo per case, own `CARGO_TARGET_DIR`,
  `cargo test -p <crates> --offline`, grep `FAILED`. Five mutations of TSK-025 took about 3 minutes in total.
- Pitfall (round 2): `git archive` gives every file the commit's mtime, so with one shared `CARGO_TARGET_DIR` a
  file restored by the next `fresh` copy is *older* than the last build and cargo keeps the previous mutant of an
  untouched crate (an M4 core mutant leaked into M6). Use one target dir per mutation, or `touch` the tree after
  extracting.
- "x bits equal r bits >> 2" alone does not catch a forced `0o755` (it is self-consistent at any umask). Comparing an
  executable with a plain sibling written in the same copy (`exec == plain | (plain & 0o444) >> 2`) does, at any umask.
- A conflict branch keyed on a path the core derives injectively from the source path (`owned_path`) cannot be
  reached with a consistent store at one pin: no test can catch a mutation there, and none is needed.
