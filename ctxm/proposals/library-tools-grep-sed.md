# Library tool requirement names grep and sed
Proposed by: inspector, task `AD-REQ-009-F2-library-check-tidy` r1.

The library's tool requirement names `grep` and `sed` (`scripts/check.sh` `require_tools` and the README Tools line), because the lint step and many tests call them and neither is in coreutils.
