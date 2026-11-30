---
covers: [crates/library-git/src/**, tests/**]
reviewed: 2026-11-09
---
# File-mode probes

Probes for code that writes files: the umask and the execute bit.

## On-disk modes
- A test asserting an exact mode (`0o644`) of a file made with `OpenOptions::create_new` depends on the umask: it
  passes at 022 and fails at 002 (`0o664`) and 077 (`0o600`). Run the tests under `umask 022`, `002` and `077` (a
  script that sets the umask, then `scripts/test.sh --crate <crate>`, inside `nix develop`). Assert only the bits the
  code sets: x bits
  (`mode & 0o111`), or compute the expectation from the umask.
- Git checks out an executable as `0o777 & !umask`. Forcing `0o755` makes a file group/world-readable under umask 077
  while its siblings are `0o600`. Adding x wherever r is set (`mode | (mode & 0o444) >> 2`) keeps the umask, no libc.
- "x bits equal r bits >> 2" alone does not catch a forced `0o755` (self-consistent at any umask). Compare the
  executable with a plain sibling written in the same run: `exec == plain | (plain & 0o444) >> 2`.


Mutation probes and comparing resubmissions: `mutations.md`.
