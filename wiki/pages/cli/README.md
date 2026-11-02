---
covers: [crates/cli/**, docs/**]
reviewed: 2026-10-12
---
# CLI

The `ctxm` command, built with clap (ADR-002, ADR-014, REQ-001 section 4). The CLI only wires adapters to the core: no
merge or library logic lives in it. Built so far (TSK-027): `templates`, `show`, `library init`, `config library`,
`-C`, `--porcelain`; `status` and `diff` (TSK-030, `../core/history/status-and-diff.md`); `apply` (TSK-031,
`apply-command.md`); `resolve` (TSK-039, `../core/history/resolve.md`); `update` and `diff --incoming` (TSK-035,
`update-command.md`); the registry and `update --all` (TSK-016, `update-all-command.md`);
`unapply` and `diff --original` (TSK-036, `unapply-command.md`); `serve` (TSK-018, `../server/local-server.md`:
it resolves the library and the registry as the other commands do and hands them to `crates/server`); `template new`
and `template add` (TSK-083, below).
Crate layout: `cli.rs` (clap definitions), `commands/` (one file per command), `environment.rs`, `location.rs`,
`config.rs`, `library_init.rs`, `output.rs`, `porcelain.rs` (and `porcelain/`), `registry.rs` (the registry file),
`exit.rs`. User-facing page: `docs/cli.md`. End-to-end
tests: `tests/e2e/tests/cli_library.rs`, `cli_templates.rs`, `cli_status.rs`, `cli_diff.rs`, `cli_resolve.rs`,
`cli_apply*.rs`, `cli_update*.rs`, `cli_unapply*.rs` and the journey `cli_journey.rs`;
all use `ctxm_e2e::cli_sandbox` (`tests/e2e/src/cli_sandbox.rs`), which builds the binary once and runs it with an
empty environment holding only a temporary HOME (and the variables a test sets), so the owner's real directories are
never touched.

| Item | What it covers |
|---|---|
| `library-and-config.md` | Where the library and the project history live; `library init`, `config` |
| `output-and-exit-codes.md` | Colours, `--porcelain`, escaping, exit codes |
| `apply-command.md` | `ctxm apply`: the flow from plan to write, `--dry-run`/`--yes`, tests |
| `apply-review.md` | The apply's review and question: marks, fixed words, streams, answers, the `d` diff |
| `update-command.md` | `ctxm update` and `diff --incoming`: up to date, conflicts, the review shared with apply |
| `unapply-command.md` | `ctxm unapply` and `--take-original`; the session shared by apply, update and unapply |
| `update-all-command.md` | `ctxm update --all`: the registry file, flags, git warning, stop at conflicts, summary |
| `registry-file.md` | The registry file: location, atomic save, apply's registration, unapply's removal |
| `porcelain.md` | The porcelain records: modules, kinds, fixed words |

## Commands in release 0.1 (ADR-014)
`apply <template> [--var k=v]`, `status`, `diff [--incoming | --local] [file]`, `update [--dry-run] [--all <template>]`,
`resolve <file>`, `unapply [file]`, `templates`, `show <template>`, `library init`, `config`; and `serve` (REQ-001
§4.8, the local web UI).

- Commands act on the current directory's project, or on `-C <dir>` (as git does).
- `templates` lists the library's templates; `show` prints a template's flattened entries
  (`../core/library/joining.md`).
- Works on a local library directly; later it can talk to a hosted server (ADR-002).
- **Rule (ADR-002):** apply, update and status run where the project lives.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation (or take an explicit flag after
  a `--dry-run`); the review step in full: `../core/history/update-and-unapply.md`.
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.

## `template new` and `template add` (TSK-083)
`commands/template*` plan with `../core/authoring.md` and store with `read_at` = the opened `HEAD`. `add` turns
the stored template into a request (fragments `Kept`) plus a `Written` entry from the named file. It refuses a
write onto an existing fragment or into a folder fragment of its entries (either would change another entry).
`new` without a description is refused: the core plans an empty `template.toml` as no change. Records are built
in `template/stored.rs`. E2e: `cli_template*.rs`.

Later: `promote` (local edit to library fragment) and pulling server proposals (REQ-001 section 5). The CLI and the
web UI share one plan and porcelain format (ADR-014).

See `../core/history/README.md`, `../security/README.md`.
