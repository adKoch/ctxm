---
id: REQ-014
title: Variable-rendered target paths, composable presets, multi-instance templates, and lock/manifest versioning
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-12-13 — "cool, I also think REQ looks good and we can move on")
release: 0.9
source: ctxm/discussions/2026-12-13-target-rendering-presets-multi-instance.md
---
# REQ-014: target rendering, presets, multi-instance templates & versioning

## Goal
A single template library (such as `ctxm-templates`) can target multiple agentic tools (Claude Code, Antigravity,
Codex, etc.) — even simultaneously in the same repository — using MiniJinja variables in target paths, reusable
composable variable presets, and multiple preset-differentiated instances of a template, without duplicating domain
templates or introducing a template interface/inheritance system, and without breaking existing projects or manifests.

## Requirements

### 1. Variable rendering in `entry.target` paths
1. **Manifest format gating.** `template.toml` gains an optional `[template] format` integer (defaulting to `1` when
   omitted). Format `1` keeps exact historical semantics (literal `target` paths validated before rendering). Format
   `2` enables MiniJinja rendering of `entry.target` and template-local presets. Unknown future format versions are
   refused cleanly.
2. **Render before safety checks and grouping.** In format `2`, every `entry.target` is rendered with the existing
   strict MiniJinja sandbox against the active variable context — regardless of whether `entry.render` is `true` —
   *before* `check_relative`, `.ctxm/` exclusion, directory-fragment expansion, code-running marks, server denylist
   checks, and target grouping.
3. **Previewing without project context (`ctxm show`).** `ctxm show` accepts `-p` / `--preset` and `--var`, rendering
   targets with template defaults plus any given presets/values. If a target still references an unfilled variable (for
   example `project.name` or a project-only variable), `ctxm show` displays the raw target expression clearly marked as
   unrendered rather than failing.
4. **Draft preview (`ctxm draft show`).** Renders targets with full draft and project context so paths match
   `ctxm draft apply`.
5. **Moving a managed file on variable change.** When a variable or preset change moves a managed file from `old` to
   `new` during `update` or `draft apply`, `new` is created/merged and `old` is released via existing release rules
   (removed or restored to base if unedited; kept/held if locally edited so user edits are never lost).

### 2. Composable variable presets
6. **Hybrid preset definitions.**
   - **Library-level presets** live at `local/presets/<name>.toml` with optional `[preset] description = "..."` and
     `[variables]` (same variable-name rules as `template.toml`), reusable across all templates in the library.
   - **Template-local presets** live under optional `[presets.<name>]` in `format = 2` `template.toml`, defining
     template-specific presets or overriding a library-level preset of the same name for that template.
   - Preset names match `[A-Za-z0-9_-]+`.
7. **Pinning reproducibility.** When a template is read at a pinned version or commit (`ReadFrom`), library-level
   presets for that template are read from the same commit so pinned applies remain reproducible.
8. **Composition & precedence.** One or more presets may be combined in order (`-p p1,p2` or `-p p1 -p p2`). Order is
   significant (`p1` then `p2`, later wins); empty or duplicate preset lists (`p1,p1`) are refused. Precedence is:
   `template defaults` < `instance presets (in order)` < `project-wide values` < `instance-scoped values` < `project built-ins`.
9. **Preset-free links.** `[[entry]] link = "..."` does not take presets; presets are selected only when applying,
   drafting, updating, or previewing a template.

### 3. Multiple instances of the same template
10. **Structured instance identity.** An applied template instance is identified structurally by `(template, presets)`.
    A project may apply the same template multiple times as long as each instance has a distinct preset combination
    (including order). Applying an already-applied `(template, presets)` pair is refused.
11. **Per-instance flattening & variable scoping.** Each instance is flattened and rendered with its own walk and
    `RenderContext` (diamond deduplication stays within an instance, never dropping a second instance).
    - `--var` on single-instance `apply` or `update` scopes to that instance.
    - `ctxm draft set-var` / `remove-var` operate on project-wide values by default, and on instance-scoped values when
      `--template` (and optional `-p` / `--preset`) is given.
    - `.ctxm/own/` continues to use project-wide values and defaults.
12. **Shared targets across instances.** When two instances emit fragments targeting the same rendered path (such as
    `.gitignore` or `ctxm/README.md`):
    - If they emit identical `(target, merge_type, rendered_bytes)`, the write is deduplicated while **both** instances
      are recorded in `ManagedFile.templates` (so unapplying one keeps the file until the last instance is unapplied).
    - If they emit different rendered bytes to the same target, they combine in project order with the target's normal
      format handler, with `draft show` attributing lines to each instance label.
13. **CLI ergonomics & display syntax.**
    - Primary CLI input uses `-p` / `--preset` (comma-separated or repeatable) across `apply`, `show`, `update`,
      `unapply --template`, `draft add`, `draft remove`, `draft set-var`, and `draft remove-var` so users never need
      shell quoting.
    - Quoted `template(p1,p2)` / `template(p1,p2)@version` is also accepted as shorthand on input; combining both
      `(...)` and `--preset` is refused.
    - Display and porcelain format: plain `template` when applied with no presets; `template(p1,p2)` whenever presets
      are present. This canonical instance label goes into existing porcelain `<name>` / `<template>` / `<source>`
      fields so existing plain-template scripts remain byte-compatible.
    - Bare template names on `update`, `unapply --template`, and `draft remove` target the plain (no-preset) instance if
      applied; otherwise they refuse with a message listing the applied preset instances and the `-p` flag to use.
      `ctxm update` (no argument) updates all applied instances, and `ctxm update --all <template>` continues matching by
      bare template name in `registry.toml`.
    - Newly authored template names forbid `(`, `)`, and `,` while existing templates and locks remain readable.

### 4. Versioning, backwards compatibility & Web UI
14. **Lock format v9 & `ctxm_version`.** Bump `.ctxm/ctxm.lock` to `version = 9`, preserving full read compatibility
    with versions `1..=8`. Record top-level `ctxm_version` (the `ctxm` binary version that wrote the lock), per-instance
    `presets` and scoped `values` on `[[templates]]`, and canonical instance labels in `[[files]].templates`.
15. **Draft format v3.** Bump `.ctxm/draft/draft.toml` to `version = 3` (reading `1..=2`) to store per-instance
    presets, pins, and scoped values.
16. **Web UI support.**
    - Display instance labels (`template(p1,p2)`) and structured presets across Project, Draft, Projects, Incoming, and
      Template screens, keying lists by instance identity rather than bare template name.
    - Show available presets on the Template screen and provide a preset selector on the Preview screen so rendered
      target paths can be inspected.
    - In the Template Editor, do not auto-copy an `entry.target` containing `{{ ... }}` into the default fragment path.

## Acceptance
```gherkin
Scenario: variable-rendered target path passes safety checks and lands at rendered path
  Given a format 2 template with an entry targeting "{{ agent_dir }}/agents/planner.md"
    And a library preset "claude" setting agent_dir = ".claude"
  When the user applies the template with --preset claude
  Then the file is written at ".claude/agents/planner.md"
    And a preset or --var setting agent_dir = "../escape" is refused before writing

Scenario: applying two preset instances of the same template in one project
  Given a format 2 template with "{{ rules_file }}" and a shared ".gitignore" entry
    And library presets "claude" (rules_file = "CLAUDE.md") and "antigravity" (rules_file = "AGENTS.md")
  When the user applies the template with -p claude and then with -p antigravity
  Then both "CLAUDE.md" and "AGENTS.md" exist with their respective rendered content
    And ".gitignore" is written once without duplicate lines and lists both instances in ManagedFile.templates
    And unapplying only the claude instance removes "CLAUDE.md" while keeping ".gitignore" and "AGENTS.md"

Scenario: composable presets and variable precedence
  Given template default x = "base", preset p1 setting x = "one" and y = "from-p1", preset p2 setting x = "two"
  When the template is applied with -p p1,p2 and --var y=override
  Then x resolves to "two" and y resolves to "override"

Scenario: variable change moves a managed file safely
  Given a project with an applied instance whose file landed at "OLD.md" via rules_file = "OLD.md"
  When the user updates the instance with --var rules_file=NEW.md
  Then "NEW.md" is created with the rendered content
    And "OLD.md" is removed or restored if unedited, or kept/held if it has local edits

Scenario: legacy manifests and locks keep exact historical behavior
  Given a template.toml with no format field and an entry whose target is literally "a/{{b}}" or standard relative path
    And an existing project with a lock at version 8 (or earlier 1..=8)
  When ctxm reads the template and project
  Then the legacy manifest keeps literal target semantics and the lock loads without error
    And saving the project writes lock version 9 with ctxm_version set to the current binary version

Scenario: ambiguous bare name refusal on multi-instance project
  Given a project with "agent(claude)" and "agent(antigravity)" applied
  When the user runs ctxm unapply --template agent
  Then ctxm refuses and lists the applied instances with the --preset flag needed to select one
```

## Out of scope
- Template interfaces, type systems, or inheritance beyond existing `link` composition + strict MiniJinja variables +
  presets.
- Passing presets inside `[[entry]] link = "..."`.
- Authoring/editing `local/presets/*.toml` files from the Web UI (manage them as library files first).
- Automatic rename-migration of local user edits when a variable change moves a managed file from `old` to `new`.

## Notes on feel and risk
- **Security (ADR-008):** Rendered targets are untrusted until validated; every rendered target (including expanded
  directory-fragment children) must pass `check_relative`, `.ctxm/` exclusion, code-running marks, and server denylist
  checks.
- **Backwards compatibility:** Existing projects (lock `1..=8`, draft `1..=2`, porcelain scripts on plain templates, and
  `template.toml` without `format`) must continue working unchanged.
- **CLI ergonomics:** Users should never be forced to quote parentheses in their shell; `-p` / `--preset` is primary,
  while `template(p1,p2)` stays readable in `status`, porcelain, and the Web UI.

## Decisions (owner, 2026-12-13)
- **Preset storage:** Hybrid — `local/presets/<name>.toml` in the library + optional template-local `[presets.<name>]`
  override in `format = 2` manifests; pinned templates read library presets at their pinned commit (`ReadFrom`).
- **CLI vs display syntax:** `-p` / `--preset` primary on CLI (with optional quoted `'template(p1,p2)'` shorthand);
  `template(p1,p2)` for visual/porcelain display; structured `(template, presets)` identity in core, lock, draft, and API.
- **Shared targets:** Deduplicate identical `(target, merge_type, rendered_bytes)` while recording both instances in
  `ManagedFile.templates`; merge differing rendered bytes normally in project order.
- **Target rendering:** Gated by `[template] format = 2`; renders all entries' targets regardless of `render = true`.
- **Moving files:** Drop-old + create-new via existing `released::release` rules (locally edited old files kept/held).
- **Versioning:** Lock v9 (`ctxm_version` + per-instance `presets`/`values`), draft v3, manifest `format = 2`.
- **Web UI:** Display + Preview preset selector + Template Editor default-path fix; preset file authoring deferred.
