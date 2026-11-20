---
covers: [crates/**, web/src/**]
reviewed: 2026-11-20
---
# Domains and behaviours

The domains of the code and the glossary of behaviours; the glossary of behaviours is empty until a request set is approved.

## Domains
A domain is a code folder; the wiki and the tests use these names and invent none.
| Domain | Code | Wiki folder |
|---|---|---|
| core | `crates/core/src/`: `apply`, `draft`, `history`, `json`, `library`, `markdown`, `merge`, `registry`, `rendering`, `resolve`, `status`, `text`, `toml`, `unapply`, `update`, `whole_file` | `../core/` (`formats/` covers `json`, `markdown`, `merge`, `text`, `toml`, `whole_file`; `history/` covers `history`, `apply`, `update`, `unapply`, `resolve`, `status`, `registry`, `draft`; `library/`; `rendering/`) |
| cli | `crates/cli/src/` | `../cli/` |
| server | `crates/server/src/` | `../server/` |
| library-git | `crates/library-git/src/` | `../architecture/ports-and-adapters.md` |
| project-fs | `crates/project-fs/src/` | `../architecture/project-fs-adapter.md` |
| web | `web/src/` | `../web-ui/` |

The wiki folders follow the area of the product, not the code folder one to one (`../../guidelines.md`): the core's
sixteen modules sit in four wiki folders. Tests mirror the domain by path (`../testing/tests-and-tags.md`).

## Behaviours
No behaviour is defined yet: the project had no behaviour glossary before the ctxm templates. A behaviour is
proposed in a request set's doc map (name, meaning, the domains it crosses), becomes real when the owner approves the
set, and is written here by the librarian with its meaning, domains, where it was defined and retired names. It is
merged, split or retired only as an approved set says.

| Behaviour | Meaning | Domains | Defined in | Retired names |
|---|---|---|---|---|
| (none yet) | | | | |
