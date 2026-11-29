---
covers: [crates/cli/**, crates/library-git/src/error.rs, crates/core/src/library/paths.rs, docs/**]
reviewed: 2026-11-29
---
# Escaping in output

Every text a template or a path supplies is printed through the core's escaping functions, once, in the grammar that
fits (ADR-014; `README.md`).

- Escaping is the core's `ctxm_core::library::escaped` (`library/paths.rs`), the only escaping function in the
  workspace: control characters, tab, line breaks, double quote, backslash, invisible Unicode (Cf, line and paragraph
  separators) and non-printing characters become escapes; the apostrophe stays. The CLI calls it for porcelain fields,
  template names and error paths; `Flattened::preview` (names and variable values) and `RenderError`'s message
  call it too and are printed as is, so `show` and `--porcelain show` never disagree. To change the grammar, change it
  there and in `docs/cli.md`.
- Error messages use it too, never Rust's `{:?}` (TSK-032; for `&str` the output is the same today, but a grammar
  change would not reach `{:?}`). The git library's errors call `quoted`/`quoted_path` (`library-git/src/error.rs`:
  double quotes around `escaped`); the CLI's `shown` (`cli/src/error.rs`) does the same. A **path that is not UTF-8**
  is shown lossily: each invalid byte sequence becomes U+FFFD, then the text is escaped (`lib\xff` prints as
  `"lib�"`), never as Debug's `\xFF`. `docs/cli.md` (Output) says the same in the same words.
- Escape once. `StoreError`, `OpenError` and `CreateError` are printed as they are, so the name is escaped where the
  message is made; so is a git or io reason, which can quote a library path (`tree::failure`, `create::failed`;
  TSK-033). An `OpenError` that becomes a `CreateError` reason is already escaped and goes in as it is.
  `WriteError::Failed` and the `ProjectError` variants escape what they hold when printed, so an
  adapter puts names into them raw, in backticks; a name escaped first comes out escaped twice (`\\\"`).
- `LibraryError` (a flatten or lineage refusal, a library status) is written once and shown three ways (`Names`,
  `library/error/names.rs`): `Display` escapes each name it holds; `raw_message()` gives the same message with the names
  as they are, for a porcelain field, which `record` escapes once (the `unreadable` field of a `library-warning`);
  `Names::OneLine` is the human `unreadable` line, the reason alone (`problem_inside`) escaped whole on one line, so a
  line break shows as `\n`. A name is never escaped before it reaches the error: `Item::label` is raw and
  `InvalidEntry`'s message escapes it, so a core function that builds an error from a label passes it raw.
- File content has its own grammar beside it, `ctxm_core::library::escaped_keeping_lines` (public since TSK-172;
  quotes and backslashes stay, control and invisible characters become `\u{X}`): `diff` (in the core) and
  `draft show <file>`'s line text use it, never a copy.
- A `--yes` identifier that names no plan is echoed in the refusal through `confirmation::shown_identifier`
  (`commands/confirmation.rs`): `ctxm_core::library::escaped_within` escapes it and, past 64 printed characters, cuts it
  with `...`, so a hostile `--yes` cannot flood the `error:` line. Every refusal of one uses it: the shared
  `Confirmation` (`apply`, `update`, `unapply`, `template release`) and the draft apply's `AnotherPlan`
  (`apply/drafted/refusals.rs`). The cut counts the printed characters, an escape as what it prints, and never splits
  one.
