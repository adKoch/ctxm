# Probing a byte-order-mark change (TSK-026 review)

- Strip the BOM on both sides of any comparison. Stripping it only from the fragment broke text `append-unique`:
  a file `"\u{feff}a\n"` and fragment `"\u{feff}a\n"` matched on base (both lines `\u{feff}a`) but gave
  `"\u{feff}a\na\n"` after the fragment alone was stripped (the file's first line still carries the BOM). The same
  template applied twice to a target it created is exactly this shape.
- The useful matrix: files `a\n`, `\u{feff}a\n`, `\u{feff}a\r\nb\r\n`, `\u{feff}`, `""`, `\u{feff}a`; fragments with
  and without a BOM, a BOM-only one, one repeating the file's first line. Run every merge type, diff base and branch,
  then grep the branch output for a BOM not at offset 0 (`grep -P '=> "(.+)\\u\{feff\}'` on `{:?}` output).
- Text `prepend` onto a BOM file puts the file's BOM mid-result (old behaviour); `tests/e2e/tests/line_endings.rs`
  asserts the file's bytes stay the suffix, so keeping the BOM first needs that test changed too.
- `FormatHandler::merge` (3-way update) does not strip a fragment BOM; not wired to a caller yet (2026-10).
