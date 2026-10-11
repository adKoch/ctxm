---
id:
title: Variable names that Jinja reads as literals or keywords are accepted but unreachable
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/core/src/library/variables.rs, crates/core/src/library/tests.rs, wiki/pages/core/library/template-toml.md, wiki/pages/core/rendering/README.md]
found_by: [TSK-011 reviewer]
approved_by:
---
## Goal
Every variable name `template.toml` accepts can be used in a fragment. Today `true`, `false`, `none`, `True`, `False`,
`None` (parsed as literals) and `not` (a syntax error) pass the identifier check; reserve them next to `project`.
