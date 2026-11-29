---
covers: [crates/core/src/library/**, tests/fixtures/library/**]
reviewed: 2026-10-11
---
# Library path probes

Inputs worth trying on any path check in `template.toml` (canonical form:
`../../core/library/templates/template-toml.md`). A
small probe crate with a printing `LibraryStore` (see `../../development/git-work/worktrees.md`) shows in one run what
reaches the store and the preview. Also probe the root template name passed to `flatten`, not only the links inside
templates.

## Non-canonical spellings
- `.`, `../`, `a//b`, `a/`, `a/./b`: they break identity (override, diamond) when paths are compared as strings.
- `a\b`, `C:x`, `x:y`: Windows separators and drive letters.
- `.. `, `... `: dot and space segments that Win32 normalisation may trim.
- `．．/x` (U+FF0E): a look-alike; harmless on POSIX, a plain name.

## Control and invisible characters
- `a\u0000b`, `a\n...`: control characters; a newline in a target forges extra lines in a text preview.
- U+202E (right-to-left override) and U+2028 (line separator) are not `char::is_control`. Rust `{:?}` escapes them,
  but raw string fields (the web UI) do not.
- A raw ESC (0x1b) in an unparseable `template.toml`: the `toml` crate's error echoes the source line, so the
  terminal escape reaches the message unless the message is escaped too.
- Characters outside Cf, Zl and Zp are still invisible or blank-looking and are accepted: U+00A0 and U+3000 (Zs
  spaces), U+FE0F (Mn, variation selector), U+3164 (Lo, Hangul filler). `{:?}` escapes the first three but prints
  U+3164 as a blank-looking letter. Whatever shows a name raw, such as the web UI, must make these visible.
- The hand-written Cf list in `paths.rs` drifts as Unicode grows: re-probe new format characters after a Unicode
  update.

## Lockfile claims
Compare a submission's "already in the lock" claims with `git diff <base>..<commit> -- Cargo.lock`.

## Join by copy
The new template's name becomes the first segment of every copied fragment path (`<name>/<fragment>`). Try a name
that is an existing fragment file (`rust/CLAUDE.md`), one equal to an existing fragment folder (allowed when no copied
path collides), a nested name `group/inner`, and the non-canonical spellings above. A source name goes into a
generated `template.toml` as a TOML string, so quotes, newlines and `]` in a source name must stay one link.
