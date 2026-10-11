# MiniJinja rendering probes (TSK-011 review, minijinja 2.24.0)

Probe crate: `agents/reviewer/tmp-task/probe/` in the worktree (per working-in-worktrees.md), one case per process
run under `timeout 20` so a hang shows as exit 124.

- **Auto-escape follows the template name.** `render_named_str(name, ...)` with the default callback turns on HTML
  escaping for names ending `.html`, `.htm`, `.xml`, also after a `.j2`/`.jinja`/`.jinja2` suffix (`a.html.j2`); with
  the `json` feature also `.json/.js/.yaml/.yml`. Passing the fragment path as the name therefore escapes values in
  HTML/XML fragments (`R&D` -> `R&amp;D`). Fix: `set_auto_escape_callback(|_| AutoEscape::None)`.
- **Safe by feature set** (`builtins`, `serde` only): `include`/`import`/`extends`/`block`/`macro`/`break` are
  "unknown statement"; `debug()`, `lipsum()`, `tojson`, `urlencode` are unknown; parser depth is capped (150) for
  deep `(((` / `[[[`; `range` refuses > 100 000 items; `'a' * huge` is refused.
- **Not bounded:** nested `range` loops (CPU), `namespace()` + `~` doubling in a loop (memory), `indent(2e9)`
  (2 GB in one call). Needs `fuel` plus an output/size budget.
- **Variable names:** `{{ test-command }}` parses as subtraction; non-identifier names are unreachable. Even
  identifiers are not all reachable: `true`, `false`, `none`, `True`, `False`, `None` parse as literals and `not` is a
  syntax error. `in`, `is`, `and`, `if`, `range`, `loop`, `self`, `namespace` do reach the variable (a context
  variable shadows a global function). Fix of TSK-011 round 1 (`library/variables.rs`) refuses non-identifiers and
  `project` only.
- Re-probe after the round-1 fix: `set_auto_escape_callback(|_| AutoEscape::None)` leaves `.html`/`.xml`/`.html.j2`
  values unescaped; `{% autoescape true %}` still escapes on request.
- Preserved: BOM, CRLF, trailing blank lines (`keep_trailing_newline`), a value containing `{{ }}` is not re-rendered,
  `{%- -%}` trims as the author asked.
- Error messages: the fragment name is `escape_debug`ed; engine messages do not echo template string content.
