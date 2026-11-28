# A shared stderr note through `Output`
Proposed by standard-worker, task `REQ-010-4H-project-status-cli`: "let `Output::note` be public, or add a shared
`warn`, so a command can write a stderr note through it. Why: `status/versions.rs` writes `note:` with a direct
`writeln!` to stderr, as `question.rs` and `serve.rs` do, because `output.rs` is outside this item's scope."
