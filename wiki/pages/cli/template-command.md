---
covers: [crates/cli/src/commands/template.rs, crates/cli/src/commands/template/**, tests/e2e/tests/cli_template*.rs]
reviewed: 2026-11-02
---
# `ctxm template new` and `ctxm template add`

The two commands that write a local template into the library, planned by the core and stored by the git library as
one commit (TSK-083, TSK-091, TSK-092; REQ-004, ADR-019).

- `template new <name> [--description TEXT]` stores a template with no entries. Without a description it stores an
  empty `template.toml` (TSK-091), so the template exists.
- `template add <template> <file> --target PATH --merge-type TYPE [--render] [--as PATH]` turns the stored template
  into a request (its fragments `Kept`) plus one `Written` entry whose content is the named file (the only file the
  command reads; its execute bit is kept). The fragment path is `--as`, or the file's name.
- Both plan with `../core/library/writes/authoring.md` and store with `read_at` = the opened `HEAD`
  (`../core/library/writes/storing-authored-templates.md`); a library that moved on or has uncommitted work on the
  files is refused there.
- `add` also refuses a write onto an existing fragment or into a folder fragment of the template's entries: either
  would change another entry, and the directory entry would deliver the new file too (`--as skills/x.sh` into a
  `notes/skills` directory fragment). It prints the new entry's code marks.
- Records: `porcelain.md` (`authored.rs`, the shared code-mark line). E2e: `cli_template*.rs`.
