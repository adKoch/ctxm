---
covers: [crates/core/src/rendering/**]
reviewed: 2026-10-11
---
# Rendering

Variables are filled in by MiniJinja (ADR-007). Code: `crates/core/src/rendering/`; it is pure and never touches
files (applying it to files is the apply command's job).

- Jinja syntax; templates loaded at runtime. Rejected: Askama, Tera, Handlebars (ADR-007).
- Fragments often contain literal `{{ }}` (for example GitHub Actions), so rendering is opt-in.
- Built-in variables: `project.name`, `project.path`, given by the caller as `ProjectBuiltins`; adapters make it
  with `ProjectBuiltins::of_folder` (the folder and its last segment), so the CLI and the API plan alike.

## How it works
- `Renderer::render_entry(FragmentText { entry, bytes }, &RenderContext)` returns the bytes to merge: for an entry
  with `render = false` the fragment's own bytes (`{{ }}`, `{% raw %}` and invalid UTF-8 included), otherwise the
  rendered text. `Renderer::render_all` renders a list and returns either all outputs or the errors of every
  failing fragment and no output.
- `RenderContext::new(template_variables, project_values, project)`: the flattened template's variables (defaults,
  outer template already winning), then project values, then the built-ins; later wins. A variable named `project`
  cannot shadow the built-in. All values are strings.
- Safety, set in `Renderer::new`: undefined variables are errors (`UndefinedBehavior::Strict`); no loader and the
  MiniJinja `multi_template` feature is off, so `include`, `import` and `extends` are syntax errors; an unknown
  function is an error. `Renderer::new` removes every global not on an allow-list (`range`, `dict`,
  `namespace`). Features on: `builtins` (filters, tests), `serde` (required by `Environment::new` without a
  deprecation warning).
- Off by design (checked by probing minijinja 2.24): `include`, `import`, `extends`, `block`, `macro` and `break` are
  unknown statements; `debug()` (removed by the allow-list), `lipsum()`, `tojson` and
  `urlencode` are unknown. The parser depth is capped, `range`
  refuses over 100 000 items and `'a' * huge` is refused. Not bounded yet: nested `range` loops (CPU), a `namespace()`
  doubling loop (memory) and `indent(2e9)`; limits need MiniJinja `fuel` and an output budget (before subscriptions).
- Names that shadow: `true`, `false`, `none`, `True`, `False`, `None` parse as literals and `not` is a syntax error,
  so a variable with such a name is unreachable (refused when `template.toml` is read). `in`, `is`, `and`, `if`,
  `range`, `loop`, `self`
  and `namespace` do reach the variable, as a context variable shadows a global function. `{{ test-command }}` is a
  subtraction, so only identifiers work as names.
- Auto-escaping is off for every fragment name (MiniJinja would otherwise HTML-escape `.html`, `.htm`, `.xml`
  fragments); `{% autoescape true %}` stays the author's choice. Variable names must be identifiers and not
  `project` or the literals above, refused when `template.toml` is read (`../library/template-toml.md`); project values
  follow the same rule.
- The trailing newline is kept (MiniJinja drops one by default), and line endings pass through, so a rendered
  fragment differs from the source only where a variable stood.
- Errors (`RenderError`) name the fragment and, for template problems, the line: `fragment `a.md`, line 2: ...`.
  A non-UTF-8 fragment marked for rendering gives `RenderProblem::NotUtf8` and nothing is produced.
- No `.j2` suffix: only the `render = true` flag opts in (`j2-suffix.md`).
- Golden vectors: `tests/vectors/rendering/`, operations `render-opted-in` and `render-not-opted-in`
  (`../../development/golden-vectors.md`). Errors are covered by unit tests, since a vector has no error outcome.

- **Rule (ADR-007):** rendering is opt-in per fragment (a flag in `template.toml` or a `.j2` suffix); other
  fragments are copied verbatim.
- **Rule (ADR-007):** render first, then merge. The 3-way merge works on rendered text; changing a variable is
  treated like a template update.
- **Rule (ADR-007):** variable precedence: template defaults, then the joining (outer) template, then project values
  in `.ctxm/ctxm.lock`; later wins.
- **Rule (ADR-007):** rendering errors are reported per fragment before anything is written.

See `../history/README.md`, `../library/templates.md`.
