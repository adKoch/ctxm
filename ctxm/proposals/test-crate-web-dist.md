# Which crates need web/dist for test.sh --crate
Proposed by: inspector, task `REQ-012-7L-test-entry` r1.

Say in `focused-tests.md`, or decide in the crate form, which crates need `web/dist/`, because a failing-first proof on a crate that never reads the web UI is refused until a full build has run (finding 1); needs the owner's or main's call, since it loosens a refusal.

Main: a loosened check is the owner's (CLAUDE.md, Security); for the owner.
