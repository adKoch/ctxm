# A graph walk that dedupes before recursing can hide cycles (TSK-131 review, 2026-11-16)

A walk that marks nodes as seen when it lists them, before it walks them (to list every direct link first),
skips a node already listed but not on the current stack. A cycle between two siblings (a -> [b, c], b -> c,
c -> b) is then never met: neither is on the other's stack. `flatten` catches it because it marks a template
`included` only after walking it. Check a new walk against `flatten` on this shape; ask for a test of it.
