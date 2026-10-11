---
covers: [tests/**]
reviewed: 2026-10-11
---
# End-to-end tests

Part of the full tier (`tiers.md`), run by the tester at milestones and release end. Nothing exists yet.

## Approach
Each test builds a temporary project (a throwaway directory with a temporary library), runs the real `ctxm`
binary or server against it, and checks files on disk. Shared fixtures keep runs fast (`.claude/rules/verification.md`).

## Release 0.1 scenarios (REQ-001 section 6, outline)
- Apply a template of 3 fragments to a project with an existing `CLAUDE.md`: merged by section, history recorded.
- Local edit plus a template change, then `update`: the edit is kept and the change arrives, or a conflict is reported.
- `update --all` updates every registered project and stops on conflicts.
- `unapply` restores the original files.
- The web UI shows the same status and resolves a conflict that the CLI then sees as resolved.

The release plan details these; this list is the requirement's outline.

- **Rule (ADR-004):** a failed apply or update leaves the project as it was; failure paths deserve an e2e case.
