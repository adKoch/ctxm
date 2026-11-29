# 7H r1 nits
Proposed by: inspector, task `REQ-010-7H-e2e-runners` r1.

Inspection r1 (0 blocking) left 8 nits and 2 Docs lines: `ctxm/tmp/REQ-010-7H-e2e-runners/inspection-r1.md` (copied below in short). Main: nits 1, 3, 6, 7 and the 2 Docs lines go to 7J (same e2e area, after 7H); the rest here for the group sort.
- 1 template-release/extending.md:47 names removed `release_command`
- 2 `refused_and_unwritten` local runner in cli_draft_values.rs:11
- 3 sandboxes.md:46 "defines none of its own" untrue
- 4 `expected_runs::ok` prints stderr only, no #[track_caller]
- 5 `command_ending_with_os_argument` one user
- 6 cli_output_errors.rs `large_library` name, literal path, repeated Stdio
- 7 expected_runs.rs module comment lacks refused_naming
- 8 scope bookkeeping (json callers)
