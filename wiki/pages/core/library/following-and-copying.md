---
covers: [crates/core/src/library/copy/**]
reviewed: 2026-11-01
---
# Following some sources, copying others

ADR-017 (built in TSK-069): each source of a composed template is followed (joined by link) or copied (joined by
copy), mixed in one template; the UI calls following "Follow source template changes". Join by link and by copy
alone: `joining.md`.

- **Composing:** `compose(store, &ComposeRequest { name, sources: [ComposeSource { template, follow }], commit,
  description })` gives a `CopyPlan`. A followed source is a `link` entry at its place; a copied source's entries are
  owned entries (fragments under `<name>/`, as a copy) at its place. `forked-from` lists only the copied sources, in
  order; `[variables]` holds only what copied sources set (a followed one's come by link). `description` (any
  Markdown, `None` = no key) goes into `[template]` and reads back exactly (`Manifest::description`), written as a
  save writes it, hidden characters escaped (`writes/editing-descriptions.md`).
- **Same result as linking all:** the stored template flattens to what linking every source in order gives. It holds
  because copied entries are stored as `<name>/<fragment>` (never the key of a followed one), no copied and followed key
  or variable overlaps (the clashes below), `seen` dedup in source order keeps the first place, and settings come from
  the joined flatten (later wins). A shared template with no entries and no variables reached by a copied and a
  followed source is no clash. Probe diamonds between two copied sources and copied-across-followed overrides. A copied
  source owns the entries it brings first (in its own flattened order) with the settings the joined result gives
  them, so a later copied source still overrides an earlier one across a followed source between them.
- **Clashes (`ComposeError`):** a copied and a followed source that set the same variable (`VariableClash`) or use the
  same source fragment for the same target (`EntryClash`) are refused, naming both sources; otherwise the own-beats-
  linked rule could change the result. Each source is flattened on its own to find them, so a template both reach
  (a diamond through `claude-base`) is a clash too. Every other refusal is `ComposeError::Refused(CopyError)`, as
  `compose_copy` gives it. Nothing is returned, so nothing is written.
- **Message:** `Link …` if all are followed, `Copy …` if all are copied, else `Link <followed> and copy <copied> into
  template <name>`.
- **Earlier joins:** `compose_link` and `compose_copy` are unchanged (the server still calls them). `compose` with
  every source copied gives the same plan as `compose_copy`; with every source followed the same manifest (parsed)
  and message as `compose_link`, though its text has a blank line between entries.
- **Storing:** `LibraryWriter::store_copy` stores the plan as one commit, like a copy (`writes/writing-copies.md`).
- Tests: `crates/core/src/library/tests/copy_modes.rs`, clashes in `copy_refusals.rs`, the equivalences in
  `linking.rs`; git: `crates/library-git/src/tests/link_commit.rs`; e2e: `tests/e2e/tests/join_mixed.rs`.
