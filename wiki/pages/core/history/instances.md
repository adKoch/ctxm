---
covers: [crates/core/src/history/instance.rs, crates/core/src/apply/render_instance.rs]
reviewed: 2026-12-13
---
# Template instances

A project can apply the same template more than once with distinct preset combinations (REQ-014 §3; behaviour
`apply-multiple-instances`).

## Identity and syntax
- `TemplateInstance { template, presets }` (`history/instance.rs`) is the canonical structured identity. Preset order
  is significant: `agent(a,b)` and `agent(b,a)` are distinct instances.
- `TemplateInstance::label()` formats a plain instance as `template` and a preset instance as `template(p1,p2)`. That
  canonical label is stored in `ManagedFile.templates`, shown in `LineMark::Layer` for preset instances, and emitted in
  human and porcelain output so plain templates remain byte-compatible.
- `InstanceReference::parse` reads `<template>[(p1,p2)][@<version>]`, validating the template path (`check_relative`),
  preset names (`[A-Za-z0-9_-]+`), and non-empty/non-duplicate preset lists (`parse_preset_list`).

## Bare-name resolution
`resolve_instance_index(instances, target)` (used by `History::resolve_instance`, `Draft`, `update`, and `unapply`):
- An exact `(template, presets)` match selects that instance.
- A plain target (`presets` empty) with no plain match returns `Err(AmbiguousInstance)` when preset instances of that
  template exist, listing every applied preset instance (escaped) and `-p`/`--preset`.
- An explicit preset target with no exact match returns `Ok(None)` (`NotApplied` / `NotListed`).

## Per-instance flattening and shared targets
`apply/render_instance.rs` owns the single per-instance pipeline used by both first-apply and whole-project planning:
- Each `(template, presets)` instance runs its own `flatten_listed` walk and 5-layer `RenderContext`
  (`template defaults` < `instance presets` < `project values` < `instance values` < `project built-ins`), so diamond
  deduplication stays inside one instance and never drops a second instance.
- `Writers::from_fragments` records every emitting instance label per target before deduplication.
- `deduplicate_shared` collapses identical `(target, effective_merge_type, rendered_bytes)` emitted by different
  instances (preserving `executable`), keeping both instances in `ManagedFile.templates`. Differing bytes combine in
  project order with the target's format handler and per-instance `LineMark` attribution.
- `.ctxm/own/` continues rendering on top with project-wide values and accumulated template defaults.

## Reading guide
1. `crates/core/src/history/instance.rs` — `TemplateInstance`, `InstanceReference`, `AmbiguousInstance`,
   `resolve_instance_index`.
2. `crates/core/src/history/lock/` and `crates/core/src/history/validate.rs` — Lock v9 persistence and boundary checks.
3. `crates/core/src/draft/` — `DraftInstance`, Draft v3 format, and scoped draft edits.
4. `crates/core/src/apply/render_instance.rs` — per-instance flattening, preset resolution, and shared-target
   deduplication.
5. `crates/core/src/update/whole.rs`, `update/scope.rs`, `unapply/template.rs` — whole-project planning and scoped
   operations.

## Extension note
To wire a new command or API endpoint (such as CLI `-p`/`--preset` in `2C` or OpenAPI `0.8.0` in `3A`) onto instances:
- Parse user input with `InstanceReference::parse` (never split `(` or `,` ad hoc) and pass `TemplateInstance` or
  `presets`/`instance_values` on `PinnedApply`, `ScopedUpdate`, `TakeOut`, or `Draft` methods.
- Always resolve bare names through `resolve_instance_index` / `History::resolve_instance` / `Draft::resolve_instance`;
  never fall back to matching `AppliedTemplate.name` alone when presets may be present.
- Never deduplicate across instances before building `Writers`, and never share a `Walk` across two instances.
