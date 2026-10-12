# diffy conflict markers are not always whole lines (TSK-039 review, 2026-10-12)

`diffy::merge` 0.4.2 writes `<<<<<<< ours\n` at a line start, but appends `||||||| original\n`, `=======\n` and
`>>>>>>> theirs\n` straight after the previous side's text. When a side's last line has no final newline (a conflict
at the end of a file), the marker is glued to it:

    diffy::merge("a\nc", "a\nb", "a\nd")
    = Err("a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n")

ctxm passes raw text to `merge_lines` (handler.rs, markdown/update.rs, toml/mod.rs), so this reaches users.
Only `<<<<<<< ours` is guaranteed to be a whole line. Code that finds markers by whole-line equality (TSK-039
`resolve/markers.rs`) misses the other three in that case.

Probe: a scratch cargo project with `diffy = "=0.4.2"`, run with `nix develop -c` and `--offline`.
