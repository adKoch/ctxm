---
covers: [crates/core/src/library/manifest/format.rs, crates/core/src/library/entry.rs, crates/core/src/library/flattened.rs, crates/core/src/rendering/renderer.rs]
reviewed: 2026-12-14
---
# Format-2 target path rendering

How `[template] format = 2` enables MiniJinja rendering of `entry.target` paths while keeping format-1 manifests
strictly literal (REQ-014).

- **Rule (REQ-014 §1.1):** `[template] format` defaults to `1` when omitted, accepts only `1` or `2`, and refuses
  unknown integers (`LibraryError::UnsupportedFormat`).
- **Rule (REQ-014 §1.2):** in format `2`, every `entry.target` is rendered through the strict MiniJinja sandbox
  regardless of `entry.render`, before `check_relative`, `.ctxm/` exclusion, directory-fragment expansion,
  code-running marks, server denylist checks, and target grouping.
- **Rule (REQ-014 §1.3):** previewing without project context (`Flattened::preview_targets`) renders format-2 targets
  with available defaults, presets, and values, and marks targets with unfilled variables as `unrendered: true`
  rather than failing.

## How it works
- `TemplateFormat` (`manifest/format.rs`) parses `[template] format` into `V1` or `V2` and exposes
  `renders_targets()`.
- `EntryChecker::fragment` (`entry.rs`) skips `check_relative` on `entry.target` when `format.renders_targets()` is
  true, deferring path validation until render time. `entry.fragment` and `link` are always checked immediately.
- Every `FlatEntry` records `target_format: TemplateFormat`, so mixed inheritance (a format-2 template linking a
  format-1 template) keeps each entry's own source format.
- `Renderer::render_target(&entry, &context)` (`rendering/renderer.rs`) renders format-2 targets through the same
  strict sandbox as fragment content and returns format-1 targets unchanged.
- `Flattened::preview_targets(&renderer, &context)` (`flattened.rs`) returns `Vec<PreviewEntry>`: filled targets are
  rendered (`unrendered: false`), targets failing with `RenderError::has_unfilled()` keep their raw expression with
  `unrendered: true`, and syntax or sandbox errors still return `Err(RenderError)`. `has_unfilled()` populates only on
  `ErrorKind::UndefinedError` when `undeclared_variables(false)` finds a top-level name absent from `RenderContext` and
  globals, so accessing a nonexistent attribute on an existing `project` object still returns `Err`.

## Reading guide
1. `crates/core/src/library/manifest/format.rs` — `TemplateFormat` parsing and gating.
2. `crates/core/src/library/entry.rs` — deferred `check_relative` on format-2 `entry.target`.
3. `crates/core/src/rendering/renderer.rs` — `Renderer::render_target` using the strict sandbox.
4. `crates/core/src/library/flattened.rs` — `PreviewEntry` and `Flattened::preview_targets`.

## Extension note
- Apply and update render each `FlatEntry`'s target via `apply::render_instance` (`Renderer::render_target`) before
  `check_relative`, `.ctxm/` exclusion, directory-fragment expansion (re-checking every expanded child path),
  code-running marks, and target grouping.
- To add a future manifest format `3`, add a variant to `TemplateFormat` and handle it explicitly in
  `from_number`, `number`, and `renders_targets`.
- **Must not change:** format-1 entries must never have `entry.target` passed to MiniJinja, `entry.fragment` must
  always pass `check_relative` at flatten time, and syntax or sandbox errors in `entry.target` must never be hidden
  as `unrendered`.

See `template-toml.md`, `presets.md`, `../../rendering/README.md`, `../../rendering/sandbox.md`.
