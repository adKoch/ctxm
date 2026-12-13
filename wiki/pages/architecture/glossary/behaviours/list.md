---
covers: [crates/**, web/src/**]
reviewed: 2026-12-13
---
# Approved behaviours

The thirteen approved user behaviours of `ctxm` across REQ-010, REQ-011 and REQ-014, with their domains, sources and
retired names.

A behaviour is a thing a user does in one interaction. It enters this list with an approved request set, written by the
librarian with its meaning, domains, where it was defined and retired names; it is merged, split or retired only as an
approved set says. The 0.8 behaviours (REQ-010, REQ-011) are built; a plan's clash warning (`clash`, in
`../library-terms.md`) reaches the CLI, the API and the web UI from the same core function while the table keeps the
domains the owner approved. The 0.9 behaviours (REQ-014) are approved and planned.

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
| `render-target-paths` | A format-2 template renders MiniJinja variables in `entry.target` before safety checks and grouping, moving files safely on variable change | core, cli, server | REQ-014 | |
| `apply-with-presets` | The user selects one or more composable variable presets (`-p`/`--preset`) when applying, drafting, updating, or previewing a template | core, cli, library-git, server, web | REQ-014 | |
| `apply-multiple-instances` | A project applies the same template multiple times with distinct preset combinations, scoped variables, and deduplicated or merged shared targets | core, cli, server, web | REQ-014 | |

See `README.md` for the six code domains and their wiki folders.
