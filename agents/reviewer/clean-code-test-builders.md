# Test builders and the function-length limit (TSK-124 review, 2026-11-10)
- clean-code rule 11 lets *test functions* reach 30 lines; a named builder/helper in a test file is a normal function:
  20 lines, unless an exception comment says why. e2e journey builders (multi-step CLI setups) tend to cross 20 —
  check them with `grep -n "fn <name>" -A 30`.
- When a task's scope pins a test file and the file passes 200 lines, the limit break still needs the one-line
  exception comment (or a proposed correction to split it).
