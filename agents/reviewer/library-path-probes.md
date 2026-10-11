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

- U+202E (right-to-left override) and U+2028 (line separator) — not `char::is_control`; Rust `{:?}` escapes them,
  but raw string fields (web UI) do not.
- A raw ESC (0x1b) in an unparseable `template.toml`: the `toml` crate's error echoes the source line, so the
  terminal escape reaches the message unless that message is escaped too.
- Beyond Cf/Zl/Zp: U+00A0 and U+3000 (Zs), U+FE0F (Mn, variation selector) and U+3164 (Lo, Hangul filler) pass a
  Cf/Zl/Zp check; `{:?}` escapes the first three but prints U+3164 as a blank-looking letter.

Also: compare the submission's "already in the lock" claims with `git diff <base>..<commit> -- Cargo.lock`.
