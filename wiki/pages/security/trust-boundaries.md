---
covers: [scripts/audit.sh, scripts/update-advisories.sh, crates/server/src/guard.rs, crates/core/src/library/paths.rs, crates/project-fs/**, crates/cli/src/environment.rs, docs/api/README.md]
reviewed: 2026-11-29
---
# Trust boundaries and inputs

Where outside data or authority enters `ctxm`, where each input is checked and how a refusal looks; the rules are
`.claude/rules/network-security.md`.

## The boundaries
| Boundary | Input | Checked in |
|---|---|---|
| Local server port | Requests from the web UI, other web pages, other local processes | `crates/server/src/guard.rs`, one middleware before every route (`../server/local-security/guard.md`) |
| Server request bodies | JSON bodies, names, paths, content | the API's request types in `crates/server/src/api/`, then the core's checks below |
| Library | Template and fragment names, paths and text; a library may hold files from other sources | `check_storable` and `escaped` in `crates/core/src/library/paths.rs` (`../core/library/templates/README.md`) |
| Project folder | Paths a template or plan wants to write | `WritePlan::new` in the core, then `crates/project-fs` (`../core/history/project-files/write-refusals.md`, `../architecture/project-fs-adapter.md`) |
| Command line, environment, stdin | Arguments, `CTXM_LIBRARY`, `HOME`, the answer to a question | clap, `crates/cli/src/environment.rs` (`../cli/library-commands/README.md`); an answer other than yes is No |
| Advisory data and locks | The two advisory repositories (data pinned in `flake.lock`), `Cargo.lock`, `web/package-lock.json`; the refresh's question to the upstream | `scripts/audit.sh`, `scripts/update-advisories.sh` (`audit/boundary.md`) |
| Terminal | Template text printed to the user | one escaping function (`../cli/output-and-exit-codes/escaping.md`) |
| Browser page | Text from templates and the library | `Shown.svelte`, the Markdown allowlist (`../web-ui/client/README.md`, `../web-ui/markdown/README.md`) |
| Version strings and tags | A version in a link, an argument or a tag; a library's tags, which any git user can make or move | `Version::parse` and `TemplateReference::parse`, a tag name only by `releases::release_named` and `write/release/naming.rs` (`../core/library/versions/README.md`, `../core/library/versions/port/git-adapter.md`) |
| Browser check | The browser, the fixture servers and their processes started by `scripts/browser-check.sh`; the pages they show | `scripts/browser/lib/guards.mjs`, `listeners.mjs`, `children.mjs`: no port, flake paths only, a profile inside `.cache/`, the listeners read again when a driver ends and a kill check at the start of every run (`../web-ui/checks/browser-drivers/boundary.md`, `kill-check.md`; the flake paths and the profile: `browser-start.md` there) |

There is no hosted server yet (`../architecture/modes.md`); every boundary above is local.

## The shared guard
The server's guard is the only place that checks Host, Origin, token and content type; no route repeats it. Names
and paths are checked in the core, never in an adapter, so the CLI and the server refuse alike (a template name
`../x` is `invalid-name` in both). Paths in a project are checked twice: the core refuses a path that is not
canonical, the adapter refuses one that passes through a symlink.

## Refusal kinds
- **CLI:** a refusal is one `error: ...` line on stderr, exit 1, nothing written
  (`../cli/output-and-exit-codes/README.md`).
- **Server:** `{ error: <word>, message, cli }` with the status and words of the table in `docs/api/README.md`
  (Errors): 400 bad request or name, 401 `unauthorized`, 403 `forbidden` (Host or Origin) and `denied-path`, 409
  state refusals (`plan-changed`, `library-changed`, `unsaved-changes`, `markers-left`, ...), 413 `too-large`, 415
  `unsupported-media-type`, 422 `plan-refused`. The words come from `crates/server/src/api/refusal.rs`.
- A refusal writes nothing and echoes no raw input: messages carry escaped text only.

See `README.md`, `verification.md`, `../server/local-security/README.md`.
