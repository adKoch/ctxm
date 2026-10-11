---
id: TSK-nnn
title: Research reserved paths — a template keeps a directory or file empty or untouched
status: proposed
requirement: REQ-001
release: <later>
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [owner, ADR-015]
approved_by:
---
## Goal
From the owner (ADR-015, 2026-10-11): "we should probably later run more detailed research on maybe actually
introducing also reserved directories, so e.g. when we have git template we specify that we want given directory/file
empty as it might be required in given setup."

The outcome wanted: a researched proposal for the owner — how a template declares reserved paths, what happens when
another template or fragment targets them, and how this interacts with joins, `.git/` targets and the review step.

## Constraints
- Research and a proposal first; a requirement or ADR before any code. Not in release 0.1.
