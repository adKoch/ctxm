# JSON comma-layout and huge-number probe (TSK-113 review, 2026-11-10)

- Exhaustive layout probe: keys a/m/z, each absent or one of 3 values on base/ours/theirs; base and ours each in
  comma-at-end, comma-first and comma-on-own-line style; LF and CRLF (316,368 triples). Every conflicted result
  gave valid JSON for each of the three sections; every conflict in an ours file with comma-first or own-line commas
  equalled `merge::merge_lines`. Count "unusual" only when ours has a comma: a one-key file has none, so its style
  makes no difference (false positives otherwise).
- Number equality without access to `same_value`: `merge("[]", "[x]", "[y]")` is clean and keeps one entry exactly
  when x equals y. 20,000 random exponents up to 1e30 with shifted mantissas, fractions, `E+000..` padding and
  zeros: no mismatch.
- Stale after TSK-113: `wiki/pages/testing/probes/json-probes.md` still says a huge exponent saturates and that
  comma-first layouts break "every section is valid".
