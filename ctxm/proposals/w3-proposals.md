# w3-proposals

Proposed by: librarian, task v0.8-W3.

Proposed: a `scripts/check-wiki.sh` rule that fails a prose line over 120 characters outside tables, headings, code blocks and front matter, because the wrap rule exists only as a convention and the check does not read line length.
Proposed: a check for identifiers and `covers:` paths that no longer exist, built from the idea behind the lookup I used (`ctxm/tmp/v0.8-W3/stale-ids.txt`, scratch script in the session scratchpad), because the stale names (`pin_coding_to`, `read_copy`, `answered_yes`, a deleted `pinned.rs`) were found only by that one-off pass.
Proposed: `docs/cli.md` should say, next to the usage-hint paragraph, that a bare `-` also ends the walk, because the docs follow-up listed it and the page `usage-line.md` states it from the code.
