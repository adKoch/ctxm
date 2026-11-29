---
covers: [crates/**, web/src/**]
reviewed: 2026-11-29
---
# Domains and behaviours

The domains of the code and the glossary of behaviours: ten, from REQ-010 and REQ-011.

## Domains
A domain is a code folder; the wiki and the tests use these names and invent none.
| Domain | Code | Wiki folder |
|---|---|---|
| core | `crates/core/src/`: `apply`, `draft`, `history`, `json`, `library`, `markdown`, `merge`, `registry`, `rendering`, `resolve`, `status`, `text`, `toml`, `unapply`, `update`, `whole_file`, `words` | `../../core/` (`formats/` covers `json`, `markdown`, `merge`, `text`, `toml`, `whole_file`; `history/` covers `history`, `apply`, `update`, `unapply`, `resolve`, `status`, `registry`, `draft`; `library/`; `rendering/`) |
| cli | `crates/cli/src/` | `../../cli/` |
| server | `crates/server/src/` | `../../server/` |
| library-git | `crates/library-git/src/` | `../ports-and-adapters.md` |
| project-fs | `crates/project-fs/src/` | `../project-fs-adapter.md` |
| web | `web/src/` | `../../web-ui/` |

The wiki folders follow the area of the product, not the code folder one to one (`../../../guidelines.md`): the core's
seventeen modules sit in four wiki folders. Tests mirror the domain by path (`../../testing/tests-and-tags.md`).

## Behaviours
A behaviour is a thing a user does in one interaction. It enters this list with an approved request set, written by
the librarian with its meaning, domains, where it was defined and retired names; it is merged, split or retired only as
an approved set says. The 0.8 behaviours below are approved and built: `release-template`, `check-library-versions`
and the three of REQ-011 at milestone 3; `use-two-versions` (the core, 4B), `update-one-template`, `pin-template-to-commit`
and `check-project-versions` at milestone 4; `choose-template-version` at milestone 5. A plan's clash warning (`clash`,
in `library-terms.md`) reaches the CLI, the API and the web UI from the same core function; the table keeps the
domains the owner approved.

| Behaviour | Meaning | Domains | Defined in | Retired names |
|---|---|---|---|---|
| `release-template` | The owner names a template's next version and tags it after reviewing what changed since the last one (`ctxm template release`) | cli, core, library-git | REQ-010 | |
| `check-library-versions` | The owner reads which templates have unversioned changes or link an older version (`ctxm library status`) | cli, core, library-git | REQ-010 | |
| `check-project-versions` | `ctxm status` in a project says a template it uses, or one they link, has a newer version | cli, core | REQ-010 | |
| `use-two-versions` | A project applies templates that link different versions of one template and both are read, the later winning | core | REQ-010 | |
| `update-one-template` | The owner moves one template of a project to its latest version, or a named one (`ctxm update <template>`) | cli, core, library-git | REQ-010 | |
| `choose-template-version` | In the web UI the owner picks a version of a template; the latest shows first and earlier ones are read-only | web, server, core | REQ-010 | |
| `pin-template-to-commit` | The owner pins one template of a project to a library commit; status names it as a commit | cli, core, library-git | REQ-010 | |
| set a draft's value | The user sets, or removes, a variable value on the project's draft and sees it in the preview | cli, core | REQ-011 | |
| apply the draft with a value | The user applies the draft with `--var`, reviewing a plan that uses the value | cli, core | REQ-011 | |
| unapply every template keeping an own part | The user takes every template out and an own part rendered from a template's default stays as rendered | cli, core | REQ-011 | |
