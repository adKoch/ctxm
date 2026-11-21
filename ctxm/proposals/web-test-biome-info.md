# Proposal: the Biome info in a web test
From: reviewer, task REQ-009-1L-kept-unmanaged-one-path (2026-11-21).

Proposed: fix the Biome info in the web test file (`noUnusedTemplateLiteral`-style suggestion at `stateOf(MARKED + "a lone\rcarriage return\r\n")`, around line 34 of the test "shows every CRLF or LF line on its own…"), so lint prints no info. It is outside 1L.
