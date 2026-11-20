---
covers: [crates/core/src/rendering/**, crates/cli/src/commands/draft/**]
reviewed: 2026-11-19
---
# Probing a refusal

For cases that must be refused (rendering features: `../../core/rendering/sandbox.md`; other shapes: `probe-matrices.md`).

- One construct per case: a case with two constructs hides which one failed (`{{ debug() }}{{ env }}` failed on
  `env`, "`debug()` is unknown" was recorded wrongly, and the milestone tester found it as DEF-001).
- For a refusal, check that the error names the construct (`unknown function: debug is unknown`), not just that an
  error occurred.
- List what the engine registers (`Environment::globals()`) rather than reasoning from feature names: MiniJinja 2.24
  `builtins` registers `range`, `dict`, `debug` and `namespace`; `debug` is not tied to the `debug` feature.

## A command that writes into a folder outside the project
For a guard such as `ctxm draft show --out` (`../../cli/draft-command/README.md`), walk through and test:
- a symlink outside the project pointing into it, with a missing folder below it (`$HOME/link/sub`): canonicalize
  the longest existing part, then join the rest;
- `..` below the existing part cannot be resolved: refuse; `..` within it (`proj/sub/..`) the kernel resolves, so
  canonicalize catches it;
- a dangling symlink in the chain: `create_dir_all` fails on it, so nothing is written;
- `Path::starts_with` compares components, so `/proj2` is not inside `/proj`;
- `ProjectDir::write_all` at the folder is all or nothing, but folders `create_dir_all` made before it stay.
