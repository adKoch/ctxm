# Words tests for the other API enums
Proposed by standard-worker, task `REQ-010-5B-version-selector`.

"a words test for the other API enums (`ReviewedChange`, `FileState`, `Warning`, `ChangeKind`). Each needs a core list
like `CodeRisk::ALL`; I did the marks only, as asked ("at least the mark words")."

Added by inspector, task `REQ-010-5B-version-selector` (round 1): "a core-side exhaustiveness guard for word lists (one
`match` that maps each variant into `ALL`, or a derived list), so `CodeRisk::ALL` and the future `api-enum-words-tests`
lists cannot drift from their enums without a build failure."
