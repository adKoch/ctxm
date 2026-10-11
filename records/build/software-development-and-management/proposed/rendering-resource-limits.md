---
id: TSK-nnn
title: Bound the time and memory a rendered fragment can use
status: proposed
requirement: REQ-001
release: <before subscriptions>
milestone: <n>
branch:
depends_on: [TSK-011]
scope: [Cargo.toml, crates/core/Cargo.toml, crates/core/src/rendering/**, wiki/pages/core/rendering/**]
wiki: [wiki/pages/core/rendering/README.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-011 reviewer]
approved_by:
---
## Must read

## Goal
Rendering an opted-in fragment (TSK-011) has no bound on CPU time or memory. Probed with minijinja 2.24.0 as
configured in `crates/core/src/rendering/renderer.rs`:
- `{% for a in range(100000) %}{% for b in range(100000) %}{% endfor %}{% endfor %}` runs for 10^10 iterations
  (`range` alone is capped at 100 000 items, nesting is not).
- `{% set ns = namespace(x='aa') %}{% for i in range(40) %}{% set ns.x = ns.x ~ ns.x %}{% endfor %}` doubles a
  string 40 times (2^41 bytes).
- `{{ 'a\nb'|indent(2000000000) }}` allocates 2 GB in one filter call.

Today templates come only from the user's own library, so this is a hang the user causes. Once templates come from
subscribed sources (ADR-005, ADR-008), rendering runs before the diff is shown (render first, then merge, ADR-007),
so a hostile template could hang or exhaust memory of the CLI or the local server before the user can review
anything. The outcome wanted: a fragment that exceeds a fixed budget fails with a per-fragment `RenderError`, like
any other rendering problem. (MiniJinja's `fuel` feature bounds instructions but not one large allocation such as
`indent`; an output size budget or removing such filters may also be needed.)

## Acceptance criteria
```gherkin
Scenario: a runaway template is stopped
  Given an opted-in fragment with nested loops, a doubling string, or a huge indent width
  When it is rendered
  Then rendering stops within a bounded time and memory with an error naming the fragment
```
