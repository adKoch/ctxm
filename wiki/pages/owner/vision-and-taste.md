---
covers: []
reviewed: 2026-12-13
---
# Owner vision and taste

The owner's long-term vision for `ctxm`, how the product and its docs should feel, and the workflow principles voiced
in `ctxm/discussions/` and ADRs.

## Product vision
- **Core goal:** a local-first, offline-capable single binary (`ctxm`) managing a git-backed library of reusable,
  combinable text files — agentic-tool project files first, any text file in general — applied with format-aware
  merging, per-project history and 3-way updates (`AGENTS.md`, ADR-002, ADR-009). CLI and embedded local web UI come
  first; a hosted server and subscriptions come later (ADR-008).
- **One library, many agentic tools (2026-12-13):** a single template library (`ctxm-templates`) should cleanly target
  multiple agentic tools (Claude Code, Antigravity, Codex, etc.) and even multiple tool instances in the same
  repository, without duplicating domain templates
  (`ctxm/discussions/2026-12-13-target-rendering-presets-multi-instance.md`).
- **Backwards compatibility:** existing projects and `template.toml` manifests that do not use newer features (like
  presets or rendered targets) must continue working unchanged (2026-12-13).

## UX and ergonomics taste
- **Sensible defaults with escape hatches:** apply the latest template version by default, while still allowing
  explicit version selection or commit-hash pins "just in case" (`ctxm/discussions/2026-11-20-migration-and-0-8.md`).
- **Fail-forward visibility:** diagnostic commands should surface problems without hiding everything else behind one
  broken file (`library status` lists unreadable templates and continues, Q-O18, 2026-11-27).
- **Helpful warnings:** when two versions of one template clash, let the later win, warn clearly, and note if a newer
  version of the linking template resolves the clash (2026-11-20).
- **Consistent visual polish:** shared visual treatments across screens (e.g. keeping the unified yellow warning bars
  in the web UI, 2026-11-30).

## Documentation and reporting taste
- **Easy to comprehend, never straining:** user docs (`docs/cli.md`) and RC records should use visual examples
  (command invocations with example output), short lists, tables and a one-screen summary, linking out to full logs
  rather than dumping walls of text (`ctxm/discussions/2026-11-29-rc1-doc-examples.md`).
- **Clarity over pedantic capture:** example output may be shortened or tidied ("a bit made up for readability and
  point sake", 2026-11-29) as long as it keeps the real command shapes, labels, marks and refusal words.

## Methodology taste
- **General improvements over one-off fixes:** when a workflow gap appears (e.g. agents learning from sightings in
  REQ-013, or tracking template metrics), prefer a general mechanism in the templates over a narrow patch
  (`ctxm/discussions/2026-11-21-learning-from-sightings.md`, `2026-11-21-template-metrics.md`).
- **Right-sized execution:** keep full planning for substantial work and a lightweight direct lane for small edits
  (`ctxm/discussions/2026-11-29-context-resets.md`).

See `design-rationale.md` and `profile.md`.
