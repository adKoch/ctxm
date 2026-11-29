# scripts/test.sh --help of its own
Proposed by: foundation-worker, task `REQ-012-7L-test-entry`.

Give `scripts/test.sh` a `--help` of its own, because today `scripts/test.sh --help` prints cargo's help and then runs all the scripts' tests and the web UI's tests (probed: exit 0, 264 and 484 tests ran). The code path is the same as on `main`, so this is not from this item.
