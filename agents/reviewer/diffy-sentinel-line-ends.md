# diffy sentinel line ends (TSK-041 review, 2026-10-12)
- `merge::merge_lines` re-runs a conflicting `diffy::merge` with each side lacking a final `\n` ended by
  `<private-use char>\n`; line equality is unchanged, so hunks are the same. A sentinel only ever sits on the last
  line of an input, so in the output it is either before a marker or at the very end (shared last line).
- When reviewing a merge change, check that the clean path is untouched and that existing vectors are only added to
  (`git diff --name-status main...<ref> -- tests/vectors | grep -v ^A` should be empty).
- The break inserted before a marker is `\n` even in CRLF files, like diffy's own marker lines.
