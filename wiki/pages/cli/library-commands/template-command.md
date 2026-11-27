---
covers: [crates/cli/src/commands/template.rs, crates/cli/src/commands/template/add.rs, crates/cli/src/commands/template/add/**, crates/cli/src/commands/template/stored.rs, crates/cli/src/commands/template/stored/**, tests/e2e/tests/cli_template.rs, tests/e2e/tests/cli_template_compose_source.rs, tests/e2e/tests/cli_template_folder*.rs, tests/e2e/tests/cli_template_refusals.rs]
reviewed: 2026-11-27
---
# `ctxm template new` and `ctxm template add`

The two commands that write a local template into the library, planned by the core and stored by the git library as
one commit (TSK-083, TSK-091, TSK-092, TSK-109; REQ-004, REQ-005 §2.3, ADR-019).

- `template new <name> [--description TEXT]` stores a template with no entries. Without a description it stores an
  empty `template.toml` (TSK-091), so the template exists.
- `template add <template> <file> --target PATH --merge-type TYPE [--render] [--as PATH]` turns the stored template
  into a request (its fragments `Kept`) plus one `Written` entry whose content is the named file (the only file the
  command reads; its execute bit is kept). The fragment path is `--as`, or the file's name. `--target` and
  `--merge-type` are optional for clap (a folder needs neither), so the command itself refuses a file without them:
  "adding a file needs --target and --merge-type; nothing was written", exit code 1 as for every usage error
  (`../output-and-exit-codes/README.md`).
- `template add <template> <folder> [--merge-type TYPE] [--render]` (TSK-109) appends one `Written` entry per file of
  the folder, sorted by path; fragment path and target are both the path in the folder. The merge type is
  `AuthoredFile::format_merge_type(target)` (the core's, the same default an apply uses: Markdown, TOML, JSON),
  else `--merge-type`, else `replace`; it is always written into the entry. `--target`/`--as` are refused.
- A named path that does not exist (`Path::try_exists` is `Ok(false)`, a dangling link too) is refused first,
  before any option check: `"./x" does not exist; nothing was written`, exit 1 (TSK-117). A path whose existence
  cannot be checked (no permission) goes on to the read, whose error says why.
- Which one: `fs::metadata` (follows a link) on the named path; a folder is walked with `symlink_metadata`, and a
  symbolic link or a special file inside refuses the whole folder (ctxm never follows links; the named path is the
  user's own choice). A non-UTF-8 name and an empty folder are refused too.
- All entries go into one `plan_template_edit` request, so every rule of the core (path rules, merge types, code
  marks, flattening) holds per file and a refusal of one leaves the library unchanged. The plan is stored with
  `read_at` = the opened `HEAD` (`../../core/library/writes/storing-authored-templates.md`); a library that moved on or
  has uncommitted work on the files is refused there.
- `add` also refuses a write onto an existing fragment or into a folder fragment of the template's entries: either
  would change another entry, and the directory entry would deliver the new file too (`--as skills/x.sh` into a
  `notes/skills` directory fragment). It checks every added path, not only the plan's `writes`: a file with the
  same bytes as the stored one is not a write, but would still share another entry's fragment. It prints each new
  entry's code marks, then one `Changed template` line (porcelain: `added` + `mark`s per entry, one `stored`).
- Modules: `add.rs` (the flow), `add/addition.rs` (file or folder → entries), `add/file.rs`, `add/folder.rs` (the
  walk), `add/stored_request.rs`, `add/changed.rs` (the refusal above), `stored.rs` (output).
- Records: `../output-and-exit-codes/porcelain.md` (`authored.rs`, the shared code-mark line). E2e: `cli_template*.rs`
  (`cli_template_folder.rs` for folders).
