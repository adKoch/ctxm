---
covers: [wiki/**, scripts/check-wiki.sh]
reviewed: 2026-11-30
---
# Reviewing wiki pages

How to read a changed page and how to run the wiki check on a copy.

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

