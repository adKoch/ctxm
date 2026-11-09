---
id:
title: "Wiki: JSON merge types and the combine-json vector operation where the wiki lists them"
status: done by the librarian, c67b4a2
requirement: REQ-005
release: 0.5
milestone:
branch:
depends_on: [TSK-105]
scope: [wiki/pages/core/library/templates.md, wiki/pages/development/golden-vectors.md, wiki/pages/glossary/library-terms.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-105 worker
approved_by:
---
## Goal
Once TSK-105 merges, three wiki pages outside its scope describe the merge types and vector operations as before
JSON existed:
- `wiki/pages/core/library/templates.md`: the format table has no JSON row, and its rule line on the default merge
  type says "Markdown uses `markdown-merge`, TOML uses `toml-merge`, anything else is skipped with a warning";
  ADR-020 §3 (owner-approved) makes `json-merge` the default for `.json`. A rule line, so it needs the ADR-020 source.
- `wiki/pages/development/golden-vectors.md`: the list of `operations.rs` operations and of real case folders
  lacks `combine-json` and `tests/vectors/json/`.
- `wiki/pages/glossary/library-terms.md`: `json-merge` and `json-override` are "planned for 0.5".

An agent reading these pages would expect a `.json` target with no merge type to be skipped.

## Acceptance criteria
```gherkin
Scenario: the pages match the code
  When the three pages are read after TSK-105
  Then they list json-merge and json-override, the .json default, and the combine-json operation, and scripts/check-wiki.sh passes
```
