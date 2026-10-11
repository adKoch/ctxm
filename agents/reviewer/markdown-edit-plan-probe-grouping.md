# Markdown edit-plan probes: group the diff by file shape

Learned reviewing TSK-024 (2026-10-11).

- A probe printing one line per `merge type | file | fragment => result` (escape with `escape_debug`) over ~45 files x
  ~25 fragments runs in seconds for both base and branch. `diff` the two outputs, then group the changed lines by
  file (`awk -F' \\| '`): the edge-shape files change on almost every fragment, so a file that changes on only one or
  two fragments points straight at an unintended change.
- In TSK-024 that showed the list-joining decision moving from the untouched text to the output: a fragment preamble
  `- p` now joins a list the same merge appended to the last section (`"## A\nx\n"` + `"- p\n\n## A\n- b\n"` gives
  `- b\n- p` instead of `- b\n\n- p`), on ordinary files with a final break.
- Quick global check for doubled blank lines: count results matching `\n\n\n` or `\r\n\r\n\r\n` in each output.
- Include a list-item preamble, a list body for a matched section and a list-ending file in the fragment set;
  plain-text fragments never exercise `JoinLists`.
- Always include an empty fragment (and one that adds nothing) in the set: a merge that adds nothing must return the
  file byte for byte. TSK-024 round 2 special-cased files empty in substance (`"\n"`, `"\r\n"`) and an empty
  fragment then erased their line breaks.
- Include a fragment that starts with a BOM: its BOM is copied into the middle of the file (main too).
