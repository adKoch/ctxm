---
covers: [wiki/**, scripts/check-wiki.sh]
reviewed: 2026-11-30
---
# Writing wiki pages

The rules are `../../../guidelines.md`; the librarian keeps the wiki. Summary for anyone proposing a change.

| Item | What it covers |
|---|---|
| `README.md` | This page: the form of a page, rules, gaps, moving and splitting |
| `checks.md` | The finders of `scripts/check-wiki.sh`; adding a check |
| `reviewing.md` | Reviewing a changed list or a split page; running the check on a copy |

## Form
- Front matter: `covers:` (paths or globs on one line, each matching a file that exists; may be empty) and
  `reviewed: YYYY-MM-DD`.
- At most 600 words per page and 10 items per folder; a longer page becomes a folder of the same name.
- The first sentence under the title is a one-sentence summary (guidelines); split at the limit before trimming facts.
  The check fails (since 0.5) when the first paragraph under the `# ` title is missing, is a heading, list, table,
  quote or code block, or has no sentence end (`.`, `!`, `?` before a space or line end). A list item starts with
  `-`, `*` or `+` and a space, so a paragraph opening with bold text (`**Term** is …`) counts as a summary.
  `scripts/check.sh` shows one status line, so run `scripts/check-wiki.sh` to see the pages named.
- Every folder has a `README.md` listing its items. Names: lowercase, hyphens, `.md`.
- Lines wrap at 120 characters (`../../../guidelines.md`, Limits): a list item's continuation lines are indented under
  its text. Front matter, tables, headings and code blocks are left as they are; a longer prose line fails the
  check, unless it is one code span or word that no wrap can shorten (`checks.md`).
- Link to records, `docs/` and `.claude/rules/`; never copy them.

## Rules in pages
- A requirement is a rule line: `- **Rule (ADR-003):** ...`, with its source.
- **Rule (wiki guidelines):** a rule is added, changed or removed only with the owner's approval.
- To suggest a rule, report it as a proposal; do not write it.
- **Rule (wiki guidelines):** the reviewer changes no page; the wiki is never evidence that a change works.

## Gaps
A change that moves, renames or removes a function, file or module: run `grep -rn "<old name>" wiki docs`; a hit
outside a finished task's record is stale (of names, the check script reads only `covers:` paths and the page
paths the code names).
Workers and reviewers note a wrong or missing page as a `Docs:` line in their report; the librarian acts on it.

## Moving and splitting
- A split or moved page gets a row in `../../../archive.md` (path, reason, last commit), as every one so far has.
- A `covers:` entry matches a file that exists now; a path the work will create goes in only when it does.
- A data file (a golden vector, a fixture) that must hold a `wiki/pages/…` path that is not a page writes it from
  parts, as `wiki-copy.mjs` does (`checks.md`).

Check with `scripts/check-wiki.sh`; its finders and adding a check: `checks.md`; reviewing a page: `reviewing.md`.
