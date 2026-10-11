---
id: ADR-015
title: Templates may target files inside `.git/`; such changes are marked as able to run code
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
A target path such as `.git/hooks/pre-commit` or `.git/config` stays inside the project, so ADR-008 decision 5 allows
it, but a git hook or a `core.hooksPath` change runs code on the user's next commit, and a subscribed source could
ship one. The TSK-014 worker raised whether ctxm should write there at all (proposed `targets-inside-git-folder`).
The Leader recommended refusing such targets.

## Decision
1. Targets inside `.git/` are allowed, as any other path inside the project.
2. Every change to a path with a `.git` segment is marked as able to run code in the review step (ADR-008 decision 2;
   already built in TSK-014 as `CodeRisk::GitFolder`).
3. Later (research, not 0.1): **reserved paths** — a template may declare a directory or file it needs to stay empty
   or untouched for its setup (e.g. a git template), so other templates and fragments cannot write there.

## Consequences
- No code change in 0.1; the existing mark carries the risk to the user's review.
- Reserved paths are a candidate for a later release (inbox item `reserved-paths-research`).

## Owner's words
- "I would allot .git, we should probably later run more detailed research on maybe actually introducing also reserved
  directories, so e.g. when we have git template we specify that we want given directory/file empty as it might be
  required in given setup. For now let's allow it." (2026-10-11)
