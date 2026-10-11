# Escaping: Debug vs escape_debug (TSK-029 review, rustc 1.95)
- Exhaustive probe over every char, alone and after a base letter: `format!("{s:?}")` (quotes stripped) gives exactly
  the same text as `char::escape_debug` per character, except `'` (Debug of str leaves it, char escape_debug writes
  `\'`). Both already write every char of the core's `is_hidden` list (Cf, U+2028/2029, BOM) as `\u{..}`, so an
  `is_hidden` branch in front of `escape_debug` changes no output today.
- `str::escape_debug` differs: it escapes grapheme-extended chars only at the start of the string, and writes `\'`.
- Probe: copy the functions into a small `main.rs` under tmp-task, `nix develop . --command rustc -O ...`, loop over
  `0..=0x10FFFF`. Takes seconds.
- Umask mutation probes: put `umask 077` inside the script that `nix develop . --command bash <script>` runs.
