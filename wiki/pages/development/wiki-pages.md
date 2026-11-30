---
covers: [wiki/**, scripts/check-wiki.sh]
reviewed: 2026-11-29
---
# Writing wiki pages

The rules are `../../guidelines.md`; the librarian keeps the wiki. Summary for anyone proposing a change.

## Form
- Front matter: `covers:` (paths or globs on one line, each matching a file; may be empty) and
  `reviewed: YYYY-MM-DD`.
- At most 600 words per page and 10 items per folder; a longer page becomes a folder of the same name.
- The first sentence under the title is a one-sentence summary (guidelines); split at the limit before trimming facts.
  The check fails (since 0.5) when the first paragraph under the `# ` title is missing, is a heading, list, table,
  quote or code block, or has no sentence end (`.`, `!`, `?` before a space or line end). A list item starts with
  `-`, `*` or `+` and a space, so a paragraph opening with bold text (`**Term** is …`) counts as a summary.
  `scripts/check.sh` shows one status line, so run `scripts/check-wiki.sh` to see the pages named.
- Every folder has a `README.md` listing its items. Names: lowercase, hyphens, `.md`.
- Lines wrap at 120 characters (`../../guidelines.md`, Limits): a list item's continuation lines are indented under
  its text. Front matter, tables, headings and code blocks are left as they are; a longer prose line fails the
  check, unless it is one code span or word that no wrap can shorten (`wiki-checks.md`).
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

## Reviewing a list item added to a page
Read the whole list after the change, not only the hunk: a bullet inserted above the indented last line of the previous
bullet takes that line over and changes what its "it" means (TSK-164). The check script does not see this.

## Reviewing a page split
- Rule lines unchanged: `git grep -h '\*\*Rule' <rev> -- wiki | sed 's/^ *//' | sort` at base and head, then `diff`.
- Links are mostly backtick paths: resolve each relative to its page. Check that every folder's README lists each
  item (the check script reads the `covers:` globs).
- After moving text out, grep the page that stays for "above" / "below": a pointer to moved text goes stale and no
  check finds it.

## Checking a copy of the wiki
- The script finds the repo root from its own path and reads the code and every `covers:` path: copy the whole
  tracked tree into a temp folder, not `scripts/` and `wiki/` alone.
- Run it as `nix develop -c bash <copy>/scripts/check-wiki.sh` from the worktree; called directly, the copy's
  devshell step tries to enter the copied flake and fails.
- To probe the summary rule alone, extract `opens_with_summary` (`sed -n '/^opens_with_summary/,/^}/p'`) and run it
  on sample pages.

Check with `scripts/check-wiki.sh`; its finders, and adding a check: `wiki-checks.md`.
