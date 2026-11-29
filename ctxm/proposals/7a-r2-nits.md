# 7A r2 nits
Proposed by: inspector, task `REQ-010-7A-commit-pin-one-route` r2 (0 blocking).

- the fix report says `probe.sh` ran 110 commands; the script and its outputs hold 88 runs
- `probe2.sh:136-137`: the API half of case 14 tried with the ESC name only (not the line break)
- `crates/core/src/library/releases/commit_pin.rs:107-111,147`: `CommitPinRefusal` keeps a public Display and Error with no product caller
- `crates/core/src/library/releases/store.rs:72-74`: the port's doc comment names its caller
- cases 19 (`unapply --template`, version-pinned first template left with an unheld full id) and 20 (API `getDraftPreview`, pin-table name with a line break): for T-1
