# Release with uncommitted edits: a caselist case for 3E/3G/3H
Proposed by: inspector, task REQ-010-3J on 3B (2026-11-22)

Proposed: a case for 3E/3G/3H's caselists — the owner edits a fragment or `template.toml` of the template, does not commit, and releases. The adapter reads committed content only and `Unsaved` covers `template.toml` alone, so the tag would mark a commit without the edit, with no word to the owner.
