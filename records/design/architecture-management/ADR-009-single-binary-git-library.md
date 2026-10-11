---
id: ADR-009
title: ctxm ships as a single binary that needs no git installed; the git adapter uses git2 with vendored libgit2
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
The v0.1 plan proposed calling the `git` binary from the git adapter. The owner wants the tool packaged as a binary
"without assumption of having git installed".

## Decision
1. `ctxm` is distributed as a single binary; at run time it needs no `git`, no libgit2 and no other tool installed.
2. The git library adapter uses **`git2`** with its `vendored-libgit2` feature (libgit2 compiled in statically).
   Chosen over `gix` (pure Rust) because the later hosted sync and subscriptions need fetch and push with
   credentials, which libgit2 supports fully.
3. 3-way merging stays in the core with `diffy` (ADR-004); no `git merge-file`.
4. The `git` binary stays in the dev shell for development only.

## Consequences
- Builds compile libgit2 (C): slower clean builds; the flake provides the C toolchain (and `pkg-config`, `cmake`
  if the crate needs them).
- Revisit `gix` if its push support matures and a pure-Rust build becomes worth it.

## Owner's words
- "I think we should try to package our tool into a binary without assumption of having git installed. let's use the
  library" (2026-10-11)
