---
covers: [tests/**]
reviewed: 2026-11-28
---
# End-to-end tests

The tests of `tests/e2e/`: the Rust ones run in `scripts/test.sh` (`tiers.md`), the scripted journeys at milestones.

## Approach
Each test builds a temporary project, runs the real `ctxm`
binary or server against it, and checks files on disk. Fixtures and builders live in the `ctxm-e2e` library
(`tests/e2e/src/`), used as `ctxm_e2e::<module>`; a test file never copies one, nor loads one with `#[path]`
(`../tiers.md`).

| Page | What it lists |
|---|---|
| `sandboxes.md` | The CLI sandboxes: homes, projects, libraries, several projects, JSON, streams |
| `fixtures-with-releases.md` | Libraries with releases, projects locked by 0.7, drafts and own parts |
| `servers.md` | The local server and its sandboxes |

- `cli_journey.rs`: one user's `CLAUDE.md` through apply, edit, update, conflict, resolve, `update --all`
  and unapply, checked against the original files; built from the sandboxes.

## Release 0.1 scenarios (REQ-001 section 6, outline)
- Apply a template of 3 fragments to a project with an existing `CLAUDE.md`: merged by section, history recorded.
- Local edit plus a template change, then `update`: the edit is kept and the change arrives, or a conflict is reported.
- `update --all` updates every registered project and stops on conflicts.
- `unapply` restores the original files.
- The web UI shows the same status and resolves a conflict that the CLI then sees as resolved.

- **Rule (ADR-004):** a failed apply or update leaves the project as it was; failure paths deserve an e2e case.
