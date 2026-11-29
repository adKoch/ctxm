# e2e commit-refusal tests assert the whole line
Proposed by: inspector, task `REQ-010-7A-commit-pin-one-route` r1.

Have the e2e commit-refusal tests assert the whole stderr line, not its head — `refused_despite_yes` uses `contains`, so a reworded or lost tail on any asked refusal passes today.
