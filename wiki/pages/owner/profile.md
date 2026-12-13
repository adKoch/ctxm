---
covers: []
reviewed: 2026-12-13
---
# Owner profile

What the owner has stated or demonstrated in `ctxm/discussions/` about working style, delegation and taste, so `main`
and `planner` know where to decide autonomously vs. ask; unstated areas are marked as gaps rather than guessed.

## Delegation and autonomy
- **Routine and mechanical choices:** delegates readily when options and trade-offs are framed clearly ("No opinion,
  you decide", "You decide and maintain this", "Take suggestions", `ctxm/discussions/2026-11-20-migration-and-0-8.md`).
  When a release has many small open points, prefers `main` to decide and summarise later ("do what you deem optimal
  for this release and later create a report on it. Do this instead of asking", 2026-11-27).
- **Decisions kept by the owner:** product scope, requirement changes, new dependencies or flake inputs (after hearing
  why they are needed), security trade-offs, release acceptance, and publishing/applying template updates.

## Engineering and process instincts
- **Simple composable primitives over heavy abstractions:** explicitly rejects heavy type/interface layers when
  composition plus strict variables and presets solve the problem
  (`ctxm/discussions/2026-12-13-target-rendering-presets-multi-instance.md`).
- **Low-friction, non-blocking rules:** avoids over-restrictive validation that blocks unexpected real-world cases
  ("just common sense should be enough to have sensible naming, but would not block any unexpected stupid situations",
  2026-11-20).
- **Pragmatic risk acceptance:** willing to accept narrow, documented edge-case limits rather than adding heavy
  machinery (e.g. hand-made git tags outside `ctxm`, Q-O11; the 2-3 ms `setpriv` early-KILL window, Q-O14;
  `ctxm/discussions/2026-11-20-migration-and-0-8.md`).
- **Proportional process:** dislikes heavyweight multi-agent ceremonies and excessive task splitting for small changes
  (`ctxm/discussions/2026-11-29-context-resets.md`), which drove the two-lane workflow (full vs. direct) and planner
  sizing adjustments.
- **Readable, visual outputs:** expects documentation, proposals and RC records to be easy to scan with concrete
  examples, short lists and tables rather than dense prose (`ctxm/discussions/2026-11-29-rc1-doc-examples.md`).

## Environment and library home
- The live template library is `~/projects/ctxm-templates` (private GitHub repo `adKoch/ctxm-templates`);
  `/home/adam/projects/ai-directives` is deprecated (`ctxm/discussions/2026-11-29-rc1-doc-examples.md`,
  `2026-11-30-template-home.md`).

## Gaps to confirm with the owner
The owner has not yet explicitly stated domain-by-domain technical strengths and weak spots (for example Rust core
internals, Nix flake packaging, Svelte/CSS/web UI, security/threat modeling, or CLI ergonomics). Until stated, treat
only the delegation patterns above as confirmed and ask the owner before assuming autonomy on domain-specific
trade-offs.

See `vision-and-taste.md` and `design-rationale.md`.
