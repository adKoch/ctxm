---
id: ADR-013
title: Keep git2 with vendored libgit2, trim its Unicode tree, and ship third-party notices with every binary
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
amends: ADR-009 (records the measured cost of git2), ADR-010 (license obligations of bundled C code)
---
## Context
The TSK-012 review (ADR-012 decision 3, marked `owner`) measured what ADR-009's choice costs: 39 new crates, about
21 of them the ICU4X chain pulled in by `url` → `idna` → `idna_adapter`; a C build of libgit2 1.9.7 and zlib; and
licenses that crate metadata does not show — libgit2 is GPLv2 with the linking exception, its bundled `xdiff` is
LGPL-2.1+ and always compiled, PCRE2 (BSD) and others require their notices with a binary.

## Decision
1. Keep `git2` with `vendored-libgit2`, default features off (ADR-009 stands).
2. Pin `idna_adapter` in the workspace to drop the ICU4X chain. Prefer `~1.1` (the smaller unicode-rs backend, keeps
   non-ASCII hostnames); fall back to `=1.0.0` (ASCII-only hostnames) only if `~1.1` still adds a large tree.
   The task that pins it records the resulting crate count.
3. Before the first binary is distributed, the packaging task (TSK-021) ships a `THIRD-PARTY-NOTICES` file
   (all crates' licenses plus libgit2's `COPYING` and its bundled components, which cargo metadata misses) and
   settles the LGPL `xdiff` obligations (e.g. offer of source / relinkable objects), recorded in the RC record.

## Consequences
- About 20 fewer crates in the lock; a slightly faster clean build.
- One more packaging step; legal obligations are written down before any binary leaves the owner's machine.

## Owner's words
- "lets go with b" (2026-10-11), on options (a) accept + notices task, (b) (a) + pin `idna_adapter`, (c) switch to gix.
