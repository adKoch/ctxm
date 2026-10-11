---
id: ADR-012
title: Any agent may propose a dependency; the reviewer weighs the trade-off and decides; impactful ones go to the owner
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
supersedes_in_part: ADR-002 (decision 4: "each confirmed by the task that adds it"), the v0.1 plan's dependency approval list
---
## Context
ADR-002 required every crate to be confirmed with its task, and workers had to raise an Exception for any other.
`diffy` then pulled in `nu-ansi-term`, and the question of transitive dependencies came to the owner. The owner sees
dependencies as "just big decisions" for the agents to weigh.

## Decision
1. **Any agent may propose a dependency** (crate, npm package, flake input) when its task needs one. The worker adds
   it and justifies it in the Submission: what it is for, the alternatives (another crate, the standard library,
   writing it ourselves), its transitive dependencies, license, maintenance, and build impact.
2. **The reviewer decides.** It weighs the trade-off, checks `cargo tree` (or the equivalent) for surprises, and
   reports `Dependency: <name> — accepted | rejected | owner — <trade-off>`. Rejected is a blocking finding.
   Transitive dependencies are part of the same trade-off, not separate decisions.
3. **Very impactful trade-offs go to the owner** (reviewer marks `owner`; the Leader asks before merging). Impactful
   means at least one of: a C/native build or new toolchain; a non-permissive license (not MIT, Apache-2.0, BSD, ISC,
   Zlib, Unicode, or similar); network, process or filesystem access pulled into the core; a large tree (about 30+
   new crates) or a big binary-size jump; an unmaintained or single-maintainer critical crate; replacing or
   contradicting an accepted ADR.
4. The core's own code still uses no IO, terminal or network crate (ADR-002); a transitive dependency the core never
   calls is a trade-off item, not a violation.
5. Dependencies already accepted stay accepted: `clap`, `tempfile`, `diffy`, `pulldown-cmark`, `toml_edit`, and
   `git2` with vendored libgit2 (ADR-009, owner-approved).

## Consequences
- Fewer Exceptions and owner questions; the reviewer's trade-off line is the record of each decision.
- The Leader collects `Dependency:` lines in the task's Log and the release plan.

## Owner's words
- "Dependencies are just big decisions, agents are open to propose them and mainly reviewer should give their
  tradeoff and decide whether it's worth it. If some tradeoffs are very impactful then you should also ask me."
  (2026-10-11)
