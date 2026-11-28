# collector-mv-escaped
Proposed by: standard-worker, task `AD-REQ-009-A8-collector-0-8-lock`.

"Proposed: wrap `mv` in `run_escaped`'s equivalent so its failure lines are escaped too. It is left raw because the stand-ins `interrupting-mv.sh` and `stopping-mv.sh` signal `$PPID`, which a command substitution would change. It needs a way to capture stderr without a subshell, or a change to those stand-ins."
