---
id: TSK-010
title: Library model — template.toml, flattening with join by link, preview of the result
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-010-library-model
depends_on: [TSK-005]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs, crates/core/src/library/**, tests/fixtures/library/**, wiki/pages/**]
wiki:
  - wiki/pages/core/formats/README.md   # merge type names each handler supports (ADR-011 validation)
  - wiki/pages/core/rendering/README.md   # variable precedence; the result carries variables, TSK-011 renders
  - wiki/pages/core/library/storage-and-pins.md   # what the git adapter (TSK-012) reads; the format must fit it
  - wiki/pages/architecture/workspace.md   # new dependencies serde and toml (ADR-012)
  - wiki/pages/development/wiki-pages.md   # writing the template.toml format page with its example
  - wiki/pages/development/working-in-worktrees.md   # shell limits; merging Cargo.lock with parallel tasks
  - wiki/pages/glossary/library-terms.md   # template, fragment, link, flattened result
rounds: { review: 3/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/joining.md   # link rules: cycles refused, diamond once, own entries override; flattened preview
- wiki/pages/core/library/templates.md   # what template.toml holds, merge types, target-path rules
[worker]
- wiki/pages/architecture/ports-and-adapters.md   # the library is read through a port; in-memory test implementation
- wiki/pages/development/rust-workspace.md   # crate layout, workspace dependencies, clean-code rules

## Goal
A template is defined in a `template.toml` and can link other templates; the core turns it into one ordered list of
"fragment → target path with merge type" entries (the flattened result) that apply and the web UI preview can use,
and refuses broken or unsafe templates before anything is written (ADR-003, ADR-011, ADR-008).

## Acceptance criteria
```gherkin
Scenario: a template flattens to its fragments in order
  Given a template.toml listing three fragments, each with a target path and a merge type
  When the template is flattened
  Then the result lists the three entries in the template's order, each with its fragment, target, merge type and source template

Scenario: a linked template is included in place, and own entries override it
  Given template B linking template A, and B having its own entry for a fragment and target A also has
  When B is flattened
  Then A's entries appear where the link is, and the shared entry appears once with B's settings

Scenario: a template reached twice is included once
  Given template D linking B and C, which both link A
  When D is flattened
  Then A's entries appear once, at the first place A is reached

Scenario: a link cycle is refused
  Given template A linking B and B linking A
  When A is flattened
  Then an error names the cycle and nothing is returned

Scenario: a broken or unsafe template is refused before anything is written
  Given a template whose entry names a missing fragment, an unknown merge type, or a target path that is absolute or leaves the project
  When it is flattened
  Then an error names the template, the entry and the reason
```

## Constraints
- Pure core: the library is read through a port (ADR-002); tests use an in-memory implementation that is not product
  code (test support only). The git adapter comes in TSK-012.
- Variables are declared in `template.toml` (defaults) and carried in the flattened result; rendering is TSK-011.
- Merge type names and defaults per ADR-011; a missing merge type stays "none" (the handler default applies).
- Join by copy (with `forked-from`) is TSK-012, not here; the `template.toml` format must leave room for it.
- Dependencies per ADR-012 (`serde` + `toml` were already listed in the v0.1 plan).
- Document the `template.toml` format in the wiki with a complete example.

## Out of scope
- Rendering (TSK-011), the git library (TSK-012), writing into projects (TSK-013+).

## Testing notes
Fixture libraries under `tests/fixtures/library/` with real-shaped templates: a base Claude workflow template, a Rust
template linking it, and a game template linking both (the diamond).

## Release notes
Templates are defined in template.toml, can link other templates, and flatten to an ordered, checked list.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 2, wave 2).
- 2026-10-11: librarian references batch 60d2848 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), in parallel with the other wave-2 task (no shared files).
- 2026-10-11: submission 7928576 on task/TSK-010-library-model. Worker's lines:
  Wiki: must-read wiki/pages/core/library/joining.md — link rules: cycles refused, diamond included once, own entries override; flattened preview
  Wiki: must-read wiki/pages/core/library/templates.md — template.toml holds ordered fragments with target path and merge type; target never leaves the project; no merge type means handler default
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — library read through the `LibraryStore` port; in-memory test implementation, not product code
  Wiki: must-read wiki/pages/development/rust-workspace.md — clean-code rules apply, `clippy.toml` argument limit 4 (it flagged a 5-argument method, which I regrouped), and a dependency is proposed by the task that needs it
  Wiki: read wiki/pages/development/working-in-worktrees.md, wiki/pages/core/formats/README.md, wiki/pages/core/rendering/README.md, wiki/pages/core/library/storage-and-pins.md, wiki/pages/architecture/workspace.md, wiki/pages/development/wiki-pages.md, wiki/pages/glossary/library-terms.md
  Wiki: created wiki/pages/core/library/template-toml.md
  Wiki: updated wiki/pages/core/library/README.md, wiki/pages/core/library/joining.md, wiki/pages/core/library/templates.md, wiki/pages/architecture/ports-and-adapters.md
  Wiki: saved ~10 min (working-in-worktrees.md) — shell limits: chained commands and heredocs are refused, so I used Write/Edit and one command per call
  Wiki: missing — nothing in the wiki says the registry crate cache is offline except `toml` 0.5 (`toml` 0.8 and `serde_spanned` had to be fetched; network was available). cost ~3 min.
  Dependency: serde (1, feature `derive`) — deserialize template.toml into typed structs — alternatives: hand-walking `toml_edit` documents (more code, weaker unknown-key errors) — already in the tree transitively (serde_core/serde_derive in the lock); MIT/Apache-2.0; small build impact; planned in the v0.1 plan.
  Dependency: toml (0.8, default features) — parse template.toml via serde — alternatives: `toml_edit` with its serde feature (already a dependency, but it brings in the same serde_spanned/toml_datetime pieces); `toml` is the standard serde front end — new transitive crates in Cargo.lock: `toml`, `serde_spanned` (`toml_datetime` and `toml_edit` were already present); MIT/Apache-2.0; pure Rust, no native build; planned in the v0.1 plan.
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (4 blocking: no canonical path form — `./x`, `a//b`, `a\b`, `.` accepted, breaking override/diamond identity; control characters forge preview lines (ADR-008); root template name unchecked; two functions over the size limits). Reviewer's lines:
  Dependency: serde (1, derive) — accepted — the standard serde front end; it adds serde, serde_core and serde_derive, and `syn`, `quote` and `proc-macro2` were already in the lock. MIT/Apache-2.0, pure Rust, very well maintained, no IO.
  Dependency: toml (0.8) — accepted — it reuses the `toml_edit` 0.22 and `toml_datetime` already in the lock and adds only `serde_spanned`. MIT/Apache-2.0, pure Rust, no IO. `cargo tree -i toml` shows only ctxm-core using it.
  Wiki: must-read wiki/pages/core/library/joining.md — cycles rejected, a diamond included once, own entries override linked ones (I checked the override and diamond semantics against these)
  Wiki: must-read wiki/pages/core/library/templates.md — a target path never leaves the project folder (ADR-008), and an unsupported merge type is an error before anything is written
  Wiki: read wiki/pages/development/working-in-worktrees.md, wiki/pages/core/library/storage-and-pins.md, wiki/pages/core/library/template-toml.md, wiki/pages/architecture/ports-and-adapters.md, .claude/rules/clean-code.md, .claude/rules/verification.md, ADR-003, ADR-008, ADR-011, ADR-012
  Wiki: also used wiki/pages/development/working-in-worktrees.md (the probe-crate recipe ran first time)
  Wiki: missing — a canonical form for library and target paths (separator, `.` and empty segments, control characters); ADR-008 lists only `..`, absolute paths and symlinks
  Wiki: saved ~10 min (working-in-worktrees.md, probe crate)
- 2026-10-11: Leader decisions (within ADR-003/005/008): paths have one canonical form — `/`-separated, no empty, `.` or `..` segments, no trailing `/`, no `\`, no control characters, no segment ending in a dot or space; anything else is refused, not normalised. Fragment paths and link names resolve relative to the template's own library section (`local/`, later `sub/<name>/`); document it. `forked-from` stays reserved; its shape (one or several sources) is decided by TSK-012. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 31344ff (4 blocking fixed; 5–12 done). Worker's lines:
  Wiki: must-read wiki/pages/core/library/joining.md — cycles refused, diamond included once, own entries override, flattened preview
  Wiki: must-read wiki/pages/core/library/templates.md — a target path never leaves the project folder (ADR-008); merge type unknown to a handler is an error before anything is written (ADR-011)
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters; the library is read through the `LibraryStore` port
  Wiki: must-read wiki/pages/development/rust-workspace.md — clean-code limits apply to product and test code; clippy argument limit 4
  Wiki: read wiki/pages/development/working-in-worktrees.md
  Wiki: updated wiki/pages/core/library/template-toml.md (canonical paths, resolution base, link-only keys, `combine` note, `forked-from` reserved), wiki/pages/core/library/templates.md (line wrap)
  Wiki: saved ~5 min (working-in-worktrees.md) — shell limits: chained commands and heredoc appends are refused, so I used Edit/Write
  Dependency: serde (1, derive) — unchanged from my first Submission; the correct lock delta is 5 new crates (serde, serde_core, serde_derive, serde_spanned, toml)
  Dependency: toml (0.8) — unchanged from my first Submission
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: CHANGES REQUESTED (1 blocking: `RawEntry::classify` 25 lines without an Exceptions comment. Non-blocking: TOML parse error printed unescaped (ESC reaches the terminal); bidi/format characters accepted in names; section must become part of template identity in TSK-012). Reviewer's lines:
  Dependency: serde (1, derive) — accepted — unchanged from round 1. The lock adds 5 crates (serde, serde_core, serde_derive, serde_spanned, toml); `syn`, `quote` and `proc-macro2` were already present. MIT/Apache-2.0, pure Rust, no IO.
  Dependency: toml (0.8) — accepted — unchanged from round 1. It reuses the `toml_edit` 0.22 and `toml_datetime` already in the lock; only ctxm-core uses it.
  Wiki: must-read wiki/pages/core/library/joining.md — cycles rejected, a diamond included once, own entries override (I re-checked the literal D→B,C→A test and the override surviving the diamond)
  Wiki: must-read wiki/pages/core/library/templates.md — a target path never leaves the project folder (ADR-008); the canonical form is now in template-toml.md
  Wiki: read wiki/pages/core/library/template-toml.md, the TSK-010 Log (Leader decisions), .claude/rules/clean-code.md
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate, rebuilt on 31344ff)
  Wiki: missing — rules for Unicode format characters (bidi overrides) in names shown to users; the canonical form names only control characters
  Wiki: saved ~10 min (working-in-worktrees.md, probe crate)
- 2026-10-11: Leader decisions: the canonical form also refuses Unicode format and separator characters (Cf, Zl, Zp — bidi overrides, zero-width, line/paragraph separators); every template-supplied text in errors is printed escaped; add the "section becomes part of identity" line for TSK-012. Findings sent to the worker, review round 2/3 (last round before the limit).
- 2026-10-11: resubmission eef1b4b (blocking fixed; 2–4 done). Worker's lines:
  Wiki: must-read wiki/pages/core/library/joining.md — cycles refused, diamond included once, own entries override, flattened preview
  Wiki: must-read wiki/pages/core/library/templates.md — a target path never leaves the project folder (ADR-008); an unsupported merge type is an error before anything is written (ADR-011)
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters; the library is read through `LibraryStore`
  Wiki: must-read wiki/pages/development/rust-workspace.md — clean-code limits apply to product and test code; clippy argument limit 4
  Wiki: updated wiki/pages/core/library/template-toml.md (invisible characters in the canonical form, section-identity line under "Room left", trimmed to 600 words)
  Wiki: saved ~3 min (template-toml.md, written earlier) — had the format and canonical-form sections to extend
  Dependency: serde (1, derive) — unchanged since the first Submission and accepted in review; the lock delta is serde, serde_core, serde_derive, serde_spanned and toml
  Dependency: toml (0.8) — unchanged since the first Submission and accepted in review
- 2026-10-11: dispatched to reviewer, review round 3 (last before the limit).
- 2026-10-11: review round 3: PASS (nits: one long wiki line; `expect` in `into_fragment` relies on `classify`. Notes: Zs spaces, variation selectors and the Hangul filler are still accepted → the web UI must show paths with visible whitespace; the hand-written Cf list drifts with Unicode, escaping is the second defence). Reviewer's lines:
  Dependency: serde (1, derive) — accepted — unchanged since round 1. The lock adds 5 crates (serde, serde_core, serde_derive, serde_spanned, toml); `syn`, `quote` and `proc-macro2` were already present. MIT/Apache-2.0, pure Rust, no IO.
  Dependency: toml (0.8) — accepted — unchanged since round 1. It reuses the `toml_edit` 0.22 and `toml_datetime` already in the lock; only ctxm-core uses it.
  Wiki: must-read wiki/pages/core/library/joining.md — cycles rejected, a diamond included once, own entries override (the cycle and override probes still behave this way)
  Wiki: must-read wiki/pages/core/library/templates.md — a target path never leaves the project folder (ADR-008); the canonical form in template-toml.md now spells this out
  Wiki: read wiki/pages/core/library/template-toml.md, the TSK-010 Log (round-2 Leader decisions)
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate, rebuilt on eef1b4b)
  Wiki: saved ~10 min (working-in-worktrees.md, probe crate)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
