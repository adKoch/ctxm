# Reviewing a wiki page split (learned on TSK-056)

- Rule lines unchanged: `git grep -h '\*\*Rule' <rev> -- wiki | sed 's/^ *//' | sort` at base and head, then `diff`.
- Links in this wiki are mostly backtick paths, not `[..](..)`: resolve each `` `x.md` `` relative to its page.
- After moving text out of a page, grep the page that stays for "above" / "below": a pointer to text that moved
  goes stale and no check finds it (TSK-056: `core/rendering/README.md` "the literals above").
- Check the `covers:` globs of new pages exist, and every folder's README lists each item.
