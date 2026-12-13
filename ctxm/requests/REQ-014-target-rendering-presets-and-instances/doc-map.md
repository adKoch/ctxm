# Doc map: REQ-014 (target rendering, presets, multi-instance templates & versioning)

Made by the librarian, map batch `REQ-014-doc-map`, 2026-12-13, against `main` at `fcf929b4` (v0.8.1). Pages are under
`wiki/pages/`. "Current" means checked against the files the page covers at `fcf929b4`.

## Owner profile note for planner
From `owner/profile.md`, `owner/vision-and-taste.md`, and `owner/design-rationale.md`:
- **Autonomy:** The owner readily delegates mechanical/internal choices (data-structure layout, helper names, internal
  error wording) when options are well-reasoned, and prefers concise recommendations over micro-questions. Keep
  product scope, contract/breaking changes, new dependencies, and security trade-offs for the owner.
- **Design taste:** Strongly favours simple, composable primitives over heavy abstractions (explicitly rejected a
  template interface/inheritance system). Dislikes over-restrictive validation that blocks edge-case naming, accepts
  narrow documented limits when risk is low, and expects zero shell-quoting friction on daily CLI commands (`-p` /
  `--preset` primary; `template(p1,p2)` visual/porcelain).
- **Profile gap:** The owner has not yet stated domain-by-domain technical strengths or weak spots (Rust, Nix, Svelte,
  security, CLI). Do not assume silent autonomy on cross-domain or security trade-offs.

---

## Section 1: Variable rendering in `entry.target` paths (Reqs 1–5)

### Pages
- `core/library/templates/template-toml.md` *(closest model for Req 1)*: documents `[template]` keys (`description`,
  `forked-from`), `[variables]`, `[[entry]]`, unknown-key refusal, and `check_relative` on `target` at parse time.
  **Current** (`reviewed: 2026-11-29`). **Matters:** Req 1 adds optional `[template] format = 1 | 2` (default `1`) and
  defers `check_relative` on `entry.target` until after rendering in `format = 2` while keeping `format = 1` literal.
- `core/rendering/README.md` and `core/rendering/sandbox.md` *(closest model for Req 2)*: documents `Renderer`,
  `RenderContext::new`, strict undefined variables, allow-listed globals, no loader, auto-escape off, and reserved
  variable names. **Current** (`reviewed: 2026-11-27` / `2026-10-31`). **Matters:** Req 2 reuses the exact strict
  MiniJinja sandbox to render every `entry.target` in `format = 2` regardless of `entry.render`.
- `core/history/plans/apply/README.md` *(closest model for Req 2 pipeline order)*: documents the 5-step apply order
  (refusals → flatten + directory expansion → render → combine per target → `compose_save` / `.ctxm/` / case-clash
  checks). **Current** (`reviewed: 2026-11-28`). **Matters:** Req 2 moves target rendering *before* `check_relative`,
  `.ctxm/` exclusion, directory-fragment expansion, code-running marks, server denylist checks, and target grouping.
- `core/history/ctxm-folder/draft-preview.md` and `cli/draft-command/README.md`: `draft show` previews with full draft
  and project context (`ProjectBuiltins::of_folder`). **Current** (`reviewed: 2026-11-28/29`). **Matters:** Req 4
  requires `draft show` target paths to match `draft apply`.
- `core/history/plans/update/dropped-files.md` and `core/history/plans/update/whole.md` *(closest model for Req 5)*:
  documents `Drop` (remove created / restore pre-existing base) vs. `Keep` (locally edited or deleted files kept/held)
  when a managed target is no longer emitted. **Current** (`reviewed: 2026-10-31` / `2026-11-28`). **Matters:** Req 5
  relies directly on these release rules when a variable change moves a managed file from `old` to `new`.
- `cli/library-commands/library-status.md` and `cli/README.md`: documents `ctxm show <template>` (`Flattened::preview`).
  **Current** (`reviewed: 2026-11-29` / `2026-12-13`). **Matters:** Req 3 adds `-p`/`--preset` and `--var` to `ctxm show`
  and prints raw unrendered targets clearly marked when variables (such as `project.name`) are unfilled.
- `security/README.md` and `server/local-security/writes.md`: code-running marks and sensitive-file denylist.
  **Current.** **Matters:** rendered targets are untrusted until validated against all safety checks (Req 2).

### Missing
None about today's codebase; `template-toml.md`, `apply/README.md`, and `dropped-files.md` accurately describe the
pre-REQ-014 literal-target pipeline.

### New spaces
- Add a subsection (or subpage `core/library/templates/target-rendering.md` if `template-toml.md` nears 600 words —
  it is ~500 words now) covering `[template] format = 2`, target rendering order, and `ctxm show` unrendered markers.
- Update `core/history/plans/apply/README.md` step order and `cli/library-commands/library-status.md` (`ctxm show` flags
  and unrendered target display).

---

## Section 2: Composable variable presets (Reqs 6–9)

### Pages
- `core/library/git-library-adapter.md` *(closest model for Reqs 6–7)*: documents library git layout
  (`local/templates/<name>/template.toml`, `local/fragments/<path>`), committed-tree-only reads, no symlink following,
  and `open_at(path, commit)`. **Current** (`reviewed: 2026-11-29`). **Matters:** Req 6 adds
  `local/presets/<name>.toml` under `LibraryStore` / `GitLibrary`; Req 7 reads library presets from the same pinned
  commit (`ReadFrom`) as the template.
- `core/library/templates/template-toml.md` and `core/library/templates/flattening.md` *(closest model for Reqs 6, 8,
  9)*: documents `[variables]` validation (`[A-Za-z_][A-Za-z0-9_]*`, reserved names), link resolution, `ReadFrom`, and
  variable precedence. **Current** (`reviewed: 2026-11-29` / `2026-11-27`). **Matters:** Req 6 adds `[presets.<name>]`
  in `format = 2` manifests; Req 8 defines preset order (`p1,p2`, duplicates/empty refused) and the 5-level precedence
  chain; Req 9 keeps `[[entry]] link = "..."` preset-free.
- `core/library/versions/links/README.md` and `core/library/versions/port/README.md`: how `ReadFrom` opens a template
  and its linked entries at a release commit. **Current** (`reviewed: 2026-11-29`). **Matters:** Req 7 uses the same
  `ReadFrom` mechanism so pinned applies read library presets at that pinned commit.
- `core/rendering/README.md`: documents `RenderContext` precedence. **Current** (`reviewed: 2026-11-27`). **Matters:**
  extend precedence from 3 layers to 5 (`template defaults` < `instance presets` < `project-wide values` <
  `instance-scoped values` < `project built-ins`).

### Missing
None about today's codebase (presets do not exist yet).

### New spaces
- New page `core/library/presets.md` (note: `core/library/` has 10 items already — check count before adding; if at 10,
  place under `core/library/templates/presets.md`, as `core/library/templates/` has 4 items) covering
  `local/presets/<name>.toml`, `[presets.<name>]` overrides, name grammar `[A-Za-z0-9_-]+`, `ReadFrom` pinning, and
  precedence.
- Update `core/library/git-library-adapter.md` (new `local/presets/` path and symlink refusal) and
  `core/rendering/README.md` (5-layer precedence).

---

## Section 3: Multiple instances of the same template (Reqs 10–13)

### Pages
- `core/library/templates/flattening.md` and `core/library/versions/two-versions/README.md` *(closest model for Reqs
  10–11)*: documents `flatten_list`, diamond deduplication (same name twice currently adds nothing), `flatten_with_own`,
  and per-pin flattening. **Current** (`reviewed: 2026-11-27/29`). **Matters:** Req 11 requires each `(template,
  presets)` instance to flatten and render in its own walk and `RenderContext` so diamond deduplication stays inside
  one instance and never drops a second instance of the same template.
- `core/history/plans/update/whole.md` *(closest model for Req 12)*: documents how `update/writers.rs` attributes
  targets to multiple templates in `ManagedFile.templates` and merges shared targets in project order. **Current**
  (`reviewed: 2026-11-28`). **Matters:** Req 12 adds deduplication when two instances emit identical `(target,
  merge_type, rendered_bytes)` while still recording both instances in `ManagedFile.templates`, and normal format-handler
  merging + per-instance line attribution when bytes differ.
- `core/history/plans/unapply-plan/several.md` and `cli/unapply-command/README.md`: unapplying one template of several
  keeps shared files owned by remaining templates. **Current.** **Matters:** Req 12 & Req 13 (`unapply --template` with
  `-p` / `--preset` and ambiguous bare-name refusal).
- `cli/apply-command/README.md`, `cli/update-command/README.md`, `cli/draft-command/edit.md`, `cli/update-all/README.md`
  *(closest models for Req 13)*: CLI argument parsing (`commands/named.rs`, `assignment.rs`), `--var`, `draft
  set-var`/`remove-var`, and `update --all <template>` matching `registry.toml`. **Current** (`reviewed: 2026-11-28/29`).
  **Matters:** Req 13 adds `-p`/`--preset` and optional quoted `template(p1,p2)` parsing across these commands,
  instance-scoped `--var` / `draft set-var --template`, and bare-name ambiguity refusals.
- `cli/output-and-exit-codes/porcelain.md` and `porcelain-kinds.md`: tab-separated porcelain records and escaping.
  **Current** (`reviewed: 2026-11-29`). **Matters:** Req 13 places canonical `template(p1,p2)` labels into existing
  `<name>` / `<template>` / `<source>` fields while keeping plain templates byte-compatible.
- `core/library/templates/template-toml.md` and `core/library/writes/`: template authoring name checks (`check_storable`).
  **Current.** **Matters:** Req 13 forbids `(`, `)`, and `,` in newly authored template names while keeping existing
  templates/locks readable.

### Missing
None about today's codebase.

### New spaces
- New page `core/history/instances.md` (or under `core/history/version-pins/instances.md` — check `core/history/` item
  count first: it currently has 9 items, so 1 new page fits at 10/10) covering `(template, presets)` structured identity,
  canonical `template(p1,p2)` formatting, per-instance flattening/scoping, and shared-target deduplication.
- Update `cli/draft-command/edit.md`, `cli/apply-command/README.md`, `cli/update-command/README.md`,
  `cli/unapply-command/README.md`, and `cli/output-and-exit-codes/porcelain.md`.

---

## Section 4: Versioning, backwards compatibility & Web UI (Reqs 14–16)

### Pages
- `core/history/ctxm-folder/lock.md`, `lock-checks.md`, and `core/history/version-pins/README.md` *(closest model for
  Req 14)*: documents lock format 8, `[[templates]]`, `[[files]].templates`, `NeedsVersion` / `UnsupportedVersion`
  checks, and backwards-compatible reads of versions `1..=7`. **Current** (`reviewed: 2026-11-27/29`). **Matters:** Req
  14 bumps `.ctxm/ctxm.lock` to `version = 9` (reading `1..=8`), adding top-level `ctxm_version`, per-instance `presets`
  and `values` on `[[templates]]`, and canonical instance labels in `[[files]].templates`.
- `core/history/ctxm-folder/draft.md` *(closest model for Req 15)*: documents `.ctxm/draft/draft.toml` versions `1..=2`,
  `Draft::validate`, `[pins]`, `[values]`, and `NeedsVersion` / `UnsupportedVersion`. **Current** (`reviewed:
  2026-11-28`). **Matters:** Req 15 bumps `draft.toml` to `version = 3` (reading `1..=2`) for per-instance presets,
  pins, and scoped values.
- `server/api-contract.md` and `server/draft-api.md` *(closest model for Req 16 API)*: OpenAPI 3.1 contract rules
  (required fields, minor version bump in `info.version`, `scripts/check-api.sh`, three-way fixed-word tests, `Label {
  raw, shown }`, `getProjectStatus`, `getIncoming`, `getDraftPreview`). **Current** (`reviewed: 2026-11-28/30`).
  **Matters:** API responses expose structured presets and instance labels (`template(p1,p2)`), template endpoints list
  available presets, and preview accepts preset selection.
- `web-ui/screens/README.md`, `web-ui/screens/template-versions.md`, `web-ui/screens/views/draft.md`, and
  `web-ui/screens/screens-0-2/projects.md` *(closest model for Req 16 UI)*: Project, Draft, Projects, Incoming, and
  Template screens, keying lists, and `web/stub/` parity. **Current** (`reviewed: 2026-11-09`–`11-29`). **Matters:** Req
  16 keys lists by instance identity, displays `template(p1,p2)` and presets, shows available presets on Template, and
  adds a preset selector on Preview.
- `web-ui/template-editor/README.md` and `web-ui/template-editor/sending.md` *(closest model for Req 16 editor fix)*:
  `sending.md` documents that `requestOf` in `web/src/lib/template-editor/draft.ts` (`line 160`) defaults a blank
  fragment path to `entry.target`. **Current** (`reviewed: 2026-11-02/05`). **Matters:** Req 16 stops auto-copying
  `entry.target` into the default fragment path when `entry.target` contains `{{ ... }}`.

### Missing
None about today's codebase; `lock.md`, `draft.md`, `draft-api.md`, and `sending.md` all match `fcf929b4`.

### New spaces
- Update `core/history/ctxm-folder/lock.md` (format 9, `ctxm_version`, per-instance `presets`/`values`),
  `core/history/ctxm-folder/draft.md` (format 3), `server/draft-api.md` (contract 0.8.0 structured presets/instances),
  `web-ui/screens/template-versions.md` (or a new sibling under `web-ui/screens/views/` for the Preview preset
  selector — note `web-ui/screens/` is at 10/10 items so new pages go inside its subfolders), and
  `web-ui/template-editor/sending.md`.

---

## Behaviours (glossary)

Existing behaviours in `wiki/pages/architecture/glossary/behaviours.md` **touched** by REQ-014:
- `update-one-template` (gains `-p`/`--preset` and bare-name ambiguity refusal when preset instances exist)
- `check-project-versions` (displays instance labels `template(p1,p2)` in `ctxm status`)
- `pin-template-to-commit` (pinned templates also read library presets at that pinned commit)
- `set a draft's value` (gains `--template` / `-p` instance-scoped draft values)
- `apply the draft with a value` (draft preview/apply renders targets and scopes instance values)
- `choose-template-version` (Template screen also displays available presets; Preview adds preset selector)
- `use-two-versions` (per-instance flattening interacts with two-version clash detection)

**Proposed new behaviours** for REQ-014 (domains use exact names from `glossary/behaviours.md`):

| Proposed name | Meaning | Domains | Same as |
|---|---|---|---|
| `render-target-paths` | A format-2 template renders MiniJinja variables in `entry.target` before safety checks and grouping, moving files safely on variable change | core, cli, server | new |
| `apply-with-presets` | The user selects one or more composable variable presets (`-p`/`--preset`) when applying, drafting, updating, or previewing a template | core, cli, library-git, server, web | new |
| `apply-multiple-instances` | A project applies the same template multiple times with distinct preset combinations, scoped variables, and deduplicated or merged shared targets | core, cli, server, web | new |

*Glossary note:* `wiki/pages/architecture/glossary/behaviours.md` is currently **590/600 words**. Once these behaviour
names are confirmed, writing them into the glossary will split `behaviours.md` into
`wiki/pages/architecture/glossary/behaviours/` (per the 600-word rule; `glossary/` currently has 6 items, so it has
plenty of room).

---

## Gaps and questions for planner / owner
1. **Behaviour names:** Confirm the 3 proposed behaviour names above (`render-target-paths`, `apply-with-presets`,
   `apply-multiple-instances`) so the librarian can split and update `glossary/behaviours.md`.
2. **OpenAPI contract version & error codes:** Planner should assign the next contract minor version (`0.8.0`) and
   specify exact query parameters / response schemas for preset-aware preview (`getTemplate` / preview endpoint) and
   structured instance fields on `getProjectStatus`, `getIncoming`, and `getDraftPreview`.
3. **Directory-fragment target rendering:** Req 2 specifies rendering `entry.target` *before* directory-fragment
   expansion; planner should ensure the expanded child paths also re-run `check_relative`, `.ctxm/` exclusion, and
   code-running marks, with golden/unit abuse tests for traversal payloads like `agent_dir = "../escape"`.
4. **Preset validation & `library status`:** Req 6 defines `local/presets/<name>.toml` and `[presets.<name>]`; planner
   should clarify whether an unreadable `local/presets/*.toml` is surfaced by `ctxm library status` (consistent with
   the owner's Q-O18 "List and go on" taste) or only when a template/command references that preset.
