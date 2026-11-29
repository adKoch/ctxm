---
covers: [crates/core/src/rendering/**]
reviewed: 2026-11-27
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
- Safety is set in `Renderer::new`: strict undefined variables, no loader, an allow-list of globals. What it
  refuses, what is not bounded yet (CPU, memory) and which names shadow a variable: `sandbox.md`.
- Auto-escaping is off for every fragment name (MiniJinja would otherwise HTML-escape `.html`, `.htm`, `.xml`
  fragments); `{% autoescape true %}` stays the author's choice. Variable names must be identifiers and not
  `project` or the literals `true`, `false`, `none`, `True`, `False`, `None` (`sandbox.md`), refused when
  `template.toml` is read (`../library/templates/template-toml.md`); project values follow the same rule.
- The trailing newline is kept (MiniJinja drops one by default), and line endings pass through, so a rendered
  fragment differs from the source only where a variable stood.
- Errors (`RenderError`) name the fragment and, for template problems, the line: `fragment `a.md`, line 2: ...`. A
  non-UTF-8 fragment marked for rendering gives `RenderProblem::NotUtf8` and nothing is produced. For an undefined
  value, `RenderProblem::Template.unfilled` (read with `RenderError::unfilled()`) lists the variables the text reads
  that nothing fills, sorted, because the engine does not name them; the message is unchanged, and only an unapply's
  advice prints the list.
- No `.j2` suffix: only the `render = true` flag opts in (`j2-suffix.md`).
- Golden vectors: `tests/vectors/rendering/`, operations `render-opted-in` and `render-not-opted-in`
  (`../../development/golden-vectors/README.md`, `runner.md`). Errors are covered by unit tests, since a vector has
  no error outcome.

- **Rule (ADR-007):** rendering is opt-in per fragment (a flag in `template.toml` or a `.j2` suffix); other
  fragments are copied verbatim.
- **Rule (ADR-007):** render first, then merge. The 3-way merge works on rendered text; changing a variable is
  treated like a template update.
- **Rule (ADR-007):** variable precedence: template defaults, then the joining (outer) template, then project values
  in `.ctxm/ctxm.lock`; later wins.
- **Rule (ADR-007):** rendering errors are reported per fragment before anything is written.

| Item | What it covers |
|---|---|
| `sandbox.md` | Statements and functions refused, what is not bounded yet, names that shadow a variable |
| `j2-suffix.md` | Why only the `render = true` flag opts in, never a `.j2` suffix |

See `../history/README.md`, `../library/templates/README.md`.
