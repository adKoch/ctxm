# Library path probes (TSK-010 review, 2026-10-12)

A quick probe crate (per working-in-worktrees.md) with a printing `LibraryStore` shows in one run what reaches the
store and the preview. Inputs worth trying on any path check in `template.toml`:

- `.`, `./`, `a//b`, `a/`, `a/./b` — non-canonical spellings; they break identity (override, diamond) when paths are
  compared as strings.
- `a\b`, `C:x`, `x:y` — Windows separators and drive letters.
- `.. `, `... ` — dot/space segments that Win32 normalisation may trim.
- `a\u0000b`, `a\n...` — control characters; a newline in a target forges extra lines in a text preview.
- `．．/x` (U+FF0E) — a look-alike; harmless on POSIX, a plain name.
- The root template name passed to `flatten` — not only the links inside templates.

Also: compare the submission's "already in the lock" claims with `git diff <base>..<commit> -- Cargo.lock`.
