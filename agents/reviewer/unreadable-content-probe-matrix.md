# Unreadable content: probe matrix (TSK-007 review)

To check that no merge type changes a file on unreadable input, one probe crate (`working-in-worktrees.md`) loops over
`[None, each format merge type, replace, skip-if-exists, one unsupported type]` x `[bad existing, bad fragment]` and
prints `content == existing` plus each warning's `Display`. Inputs: TOML `"[a\nx = 1\n"` (unclosed header) and a
Latin-1 `0xE9` byte; Markdown the same byte, also with a BOM and CRLF. Under a minute, covers every arm of `combine`.

Expected by design (TSK-007): `replace` writes the bytes, `skip-if-exists` says "already exists" (that is its real
reason), unsupported types return `HandlerError`. `FormatHandler::merge` takes `&str`, so non-UTF-8 never reaches a
3-way update in the core; invalid TOML there gives a line-based conflict.
