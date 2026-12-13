# 2026-12-13: target path rendering, variable presets, multi-instance templates & versioning

## The owner (2026-12-13)
> "I want to add a set of related capabilities to `ctxm` so a single template library (like `ctxm-templates`) can target
> multiple agentic tools (Claude Code, Antigravity, Codex, etc.) cleanly — without duplicating domain templates and
> without building a heavy interface/inheritance system."

Four connected parts:
1. **Variable rendering in `target` paths:** allow `entry.target` in `template.toml` to use MiniJinja variables
   (e.g. `{{ rules_file }}` or `{{ agent_dir }}/agents/planner.md`), rendered against the active variable context before
   path safety checks (`check_relative`) and target grouping; define clean behavior for `ctxm show`, `ctxm draft show`,
   and `ctxm update` / `draft` when a variable change moves a managed file.
2. **Variable presets:** named, composable variable presets (e.g. `claude`, `antigravity`, `codex`) with clear
   precedence (`template defaults < preset(s) in order < explicit --var / project values`) reusable across many
   templates without repeating them in every `template.toml`.
3. **Multiple instances of the same template with different presets:** allow applying the same template more than once
   with distinct preset combinations (e.g. Claude Code and Antigravity in the same repository), with scoped variables
   per instance and distinct identity across lock, `ManagedFile.templates`, CLI, porcelain, and Web UI.
4. **Versioning & backwards compatibility:** bump `.ctxm/ctxm.lock` format version (preserving read compatibility with
   `1..=8`), record `ctxm_version` in the lock, and add an optional manifest format version in `template.toml`
   (defaulting to legacy literal `target` paths when omitted).

Non-goals / constraints:
> "Do **not** build a template interface/inheritance type system — composition + strict MiniJinja variables + presets is
> the intended model. Existing projects and existing `template.toml` files without presets or rendered targets must
> continue working unchanged."

## Refinement & settled decisions (owner, 2026-12-13)
After librarian briefs across `crates/core`, `crates/cli`, `crates/server`, and `web`, main raised the design choices
around preset storage, shell quoting for `template(...)`, shared targets, variable scoping, versioning, and Web UI
scope.

Owner on `()` syntax:
> "I was thinking that () would be mostly for visuals in ui if neccessary. We could handle them how you see optimally,
> it was just the suggestion. Can you suggest how to handle scenarios you listed with just introducing presets and other
> stuff?"

Main proposed a structured-identity design (`template` + `presets` structurally in core/lock/draft/API; `--preset` /
`-p` as primary CLI input with optional quoted `'template(p1,p2)'` shorthand; `template(p1,p2)` as display/porcelain
label; hybrid library + template-local presets read at the template's pinned commit; `[template] format = 2`;
deduplicating identical shared targets across instances while merging differing ones; drop-old + create-new on variable
moves; lock v9 with `ctxm_version` and `draft.toml` v3; focused Web UI display + preview preset selector + editor fix).

Owner:
> "all that sounds good"

→ Drafted `ctxm/requests/REQ-014-target-rendering-presets-and-instances/request.md` for owner approval.
