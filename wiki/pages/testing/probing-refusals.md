---
covers: [crates/core/src/rendering/**]
reviewed: 2026-10-11
---
# Probing a refusal

For cases that must be refused (rendering features: `../core/rendering/sandbox.md`; other shapes: `probe-matrices.md`).

- One construct per case: a case with two constructs hides which one failed (`{{ debug() }}{{ env }}` failed on
  `env`, "`debug()` is unknown" was recorded wrongly, and the milestone tester found it as DEF-001).
- For a refusal, check that the error names the construct (`unknown function: debug is unknown`), not just that an
  error occurred.
- List what the engine registers (`Environment::globals()`) rather than reasoning from feature names: MiniJinja 2.24
  `builtins` registers `range`, `dict`, `debug` and `namespace`; `debug` is not tied to the `debug` feature.
