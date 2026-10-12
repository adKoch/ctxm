---
id: TSK-nnn
title: Conflict markers are glued to the last line when a side has no final newline
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-015]
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-039 reviewer]
approved_by:
---
## Goal
Filed by the Leader from the TSK-039 review, issue 2 (verbatim):

Only `<<<<<<< ours` is always a whole line. `diffy` 0.4.2 appends `||||||| original`, `=======` and `>>>>>>> theirs`
straight after the previous side's text. When a side's last line has no final newline, the marker ends up on the same
line as that text. I checked this against the real crate: `diffy::merge("a\nc", "a\nb", "a\nd")` gives
`"a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"`. ctxm passes raw text to `merge_lines`
(handler.rs:183, markdown/update.rs, toml/mod.rs), so a conflict at the end of a file without a final newline produces
exactly this.

The outcome wanted: a conflict ctxm writes always has each marker on its own line, the user's text is unchanged
around it, and golden vectors show the no-final-newline case for each handler.
