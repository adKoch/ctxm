---
id: ADR-014
title: CLI design — commands, where things live, the review step, output and exit codes
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
Milestone 3 builds the first commands the owner uses. The Leader proposed a design (2026-10-11); the owner accepted
it as a whole ("all sound good"), together with two Markdown decisions from the milestone 2 test.

## Decision
1. **Where things live.**
   - Library: a git repository, default `~/.local/share/ctxm/library`; a configured path
     (`ctxm config library <path>`, stored in `~/.config/ctxm/config.toml`) overrides the default, and `CTXM_LIBRARY`
     overrides both (precedence: environment > config > default). `ctxm library init` creates it with the
     `local/` layout and a first commit.
   - Project history: `<project>/.ctxm/`. ctxm never edits `.gitignore`; committing `.ctxm/` is the user's choice
     (ADR-004).
   - Commands act on the current directory's project, or on `-C <dir>` (as git does).
2. **Commands.** `apply <template> [--var k=v]`, `status`, `diff [--incoming | --local] [file]`,
   `update [--dry-run] [--all <template>]`, `resolve <file>`, `unapply [file]`, `templates`, `show <template>`,
   `library init`, `config`.
3. **Review step (ADR-008).** Before writing, every command that changes files prints a per-file summary (path,
   merge type, what changes, `EXECUTABLE`/code-running marks), says how many changes can run code, and asks
   `Apply? [y/N/d=show diff]` — always, default No. `--dry-run` never writes; `--yes` skips the question only for the
   same plan a `--dry-run` showed (the plan is identified, e.g. by a hash the dry run prints).
4. **Output.** Colours only on a terminal, `NO_COLOR` respected; `--porcelain` gives stable plain lines for scripts and
   the web UI; template-supplied text is always printed escaped.
5. **Exit codes.** 0 ok, 1 error, 2 conflicts left, 3 aborted by the user.
6. **Markdown (from the milestone 2 test).** A leading byte-order mark in a fragment is stripped before merging (the
   file's own BOM stays); gaps between a fragment's sections collapse to exactly one blank line, blank lines inside a
   section are kept.

## Consequences
- The CLI and the web UI share one plan/porcelain format.
- Two small Markdown follow-ups (BOM stripping is new work; collapsing is already the behaviour).

## Owner's words
- "all sound good" (2026-10-11), on: strip a fragment's BOM (recommended), keep collapsing blank lines between
  sections (recommended), and the CLI design as proposed.

## Clarifications
- 2026-10-11 (Leader): the proposal named both overrides without an order; the conventional precedence is
  environment > config file > default, so `CTXM_LIBRARY` can override the library for one shell or one run.
