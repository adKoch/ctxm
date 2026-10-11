# Probe one construct per case (lesson from DEF-001, TSK-011)

- In the TSK-011 round-1 review the probe case `{{ debug() }}{{ env }}` failed with "undefined value". The error came
  from `{{ env }}`; `debug()` itself rendered a dump of the whole context. I recorded "`debug()` is unknown", the
  librarian moved it into `wiki/pages/core/rendering/README.md`, and the milestone tester found it as DEF-001.
- Rule for probes: one construct per case, and for a refusal check that the error message names the construct
  (`unknown function: debug is unknown`), not just that some error occurred.
- MiniJinja 2.24 `builtins` registers four globals: `range`, `dict`, `debug`, `namespace` (`defaults.rs`
  `build_globals`). `debug` belongs to `builtins`, not to the `debug` feature, so turning `debug` off does not remove
  it. List `Environment::globals()` instead of reasoning from feature names.
- Builtin filters and tests take `&State` only for auto-escape, undefined handling and filter/test lookup
  (`is filter`, `is test`); none reads the context. Checked by grepping `state.lookup` / `known_variables` in
  `filters.rs`, `tests.rs`, `functions.rs`.
