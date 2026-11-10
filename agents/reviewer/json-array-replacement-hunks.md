# JSON array entry replacement (TSK-125 review, 2026-11-10)
- `json/update/entries.rs` finds a replacement per LCS hunk: all entries new to the base in one hunk count as the
  replacement. So a side that replaced E with A and also put B next to it ("[a,X,Y]" vs "[a,X]" from "[a,b]")
  differs from a side that put only A: a conflict, though the union would be right. Safe direction (no data loss);
  watch for owner reports of spurious conflicts.
- No path override for the golden-vector runner: a hypothetical case needs a unit test in a copy of the crate.
