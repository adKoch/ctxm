---
covers: [crates/core/src/rendering/**]
reviewed: 2026-10-31
---
# What the rendering sandbox refuses

Detail of rendering's safety (`README.md`).

## Set in `Renderer::new`
- Undefined variables are errors (`UndefinedBehavior::Strict`); no loader and the MiniJinja `multi_template` feature
  is off, so `include`, `import` and `extends` are syntax errors; an unknown function is an error.
- `Renderer::new` removes every global not on an allow-list (`range`, `dict`, `namespace`).
- Features on: `builtins` (filters, tests), `serde` (required by `Environment::new` without a deprecation warning).

## Off by design (checked by probing minijinja 2.24)
- `include`, `import`, `extends`, `block`, `macro` and `break` are unknown statements; `debug()` (removed by the
  allow-list), `lipsum()`, `tojson` and `urlencode` are unknown.
- The parser depth is capped, `range` refuses over 100 000 items and `'a' * huge` is refused.

## Not bounded yet
Nested `range` loops (CPU), a `namespace()` doubling loop (memory) and `indent(2e9)`; limits need MiniJinja `fuel`
and an output budget (before subscriptions).

## Names that shadow
- `true`, `false`, `none`, `True`, `False`, `None` parse as literals and `not` is a syntax error, so a variable with
  such a name is unreachable (refused when `template.toml` is read, `../library/templates/template-toml.md`).
- `in`, `is`, `and`, `if`, `range`, `loop`, `self` and `namespace` do reach the variable, as a context variable
  shadows a global function.
- `{{ test-command }}` is a subtraction, so only identifiers work as names.
