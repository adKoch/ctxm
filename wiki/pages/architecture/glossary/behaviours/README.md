---
covers: [crates/**, web/src/**]
reviewed: 2026-12-13
---
# Domains and behaviours

The six domains of the code and the index of approved user behaviours across releases.

| Item | What it covers |
|---|---|
| `list.md` | Every approved behaviour (REQ-010, REQ-011, REQ-014): meaning, domains crossed, source, retired names |

## Domains
A domain is a code folder; the wiki and the tests use these names and invent none.

| Domain | Code | Wiki folder |
|---|---|---|
| core | `crates/core/src/`: `apply`, `draft`, `history`, `json`, `library`, `markdown`, `merge`, `registry`, `rendering`, `resolve`, `status`, `text`, `toml`, `unapply`, `update`, `whole_file`, `words` | `../../../core/` (`formats/` covers `json`, `markdown`, `merge`, `text`, `toml`, `whole_file`; `history/` covers `history`, `apply`, `update`, `unapply`, `resolve`, `status`, `registry`, `draft`; `library/`; `rendering/`) |
| cli | `crates/cli/src/` | `../../../cli/` |
| server | `crates/server/src/` | `../../../server/` |
| library-git | `crates/library-git/src/` | `../../ports-and-adapters.md` |
| project-fs | `crates/project-fs/src/` | `../../project-fs-adapter.md` |
| web | `web/src/` | `../../../web-ui/` |

The wiki folders follow the area of the product, not the code folder one to one (`../../../../guidelines.md`): the
core's seventeen modules sit in four wiki folders. Tests mirror the domain by path
(`../../../testing/tests-and-tags.md`).
