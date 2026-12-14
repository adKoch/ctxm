# template release and library status name uncommitted fragment changes
Proposed by: release-tester, task `v0.8.1-T-1` (defect D1 in `ctxm/tmp/v0.8.1-T-1/report.md`).

Proposed: have `template release` and `library status` say when the template's fragments or files in the library working tree have uncommitted changes (the D1 case), and have `template release --dry-run` warn about an uncommitted `template.toml`, which is now refused only after the question.
