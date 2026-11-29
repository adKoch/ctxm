# AD-F1 r2 nits
Proposed by: inspector, task `AD-REQ-009-F1-collector-tidy` r2 (0 blocking).

- `metrics/program.sh:21`: `modules_jq` takes filter first, modules second; its two callers the other way
- `metrics/program.sh:28`: a caller that forgets `--` is not told so
- `docs/metrics-format.md:234-236`: the reflow splits two code spans across a line end
- `tests/metrics/compare/README.md:25` edited outside the scope list (no conflict)
- probe `compare-r2.sh:4` header promises a check of too-small outputs that no line makes
- Docs: the library has no page for its own conventions (line width 120)
