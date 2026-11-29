# cli.rs runs in an empty home
Proposed by: inspector, task `REQ-010-7H-e2e-runners` r1.

Run `tests/e2e/tests/cli.rs:7`'s `run` through `Sandbox::with_empty_home().run`, as the file's third test does; today `--version` and `--help` run with the developer's whole environment and HOME (cli rule 14).
