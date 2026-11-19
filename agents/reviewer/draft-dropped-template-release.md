# Draft: a dropped template is released, not held (TSK-171 review, 2026-11-19)

- Since TSK-171 `unapply::give_back` (the draft's `GiveBack`) only calls `given_back::release`, so a draft and
  `unapply --template` share one path: a file the restore would hold becomes `Release::Keep` (unmanaged).
- `Recording::finish` for a draft still goes through `listed_first` + `finish_taken_out`; a dropped template can
  stay listed only if a file of the history after still names it (e.g. a file held by `dropped-files.md` rules,
  a writer that stayed). Check that path if the left-out rule (`Before::left_out`) changes.
- `PreviewFile::managed` (core) is the only way to tell "kept, no longer managed" from "kept and held"; the CLI
  (`crates/cli/src/commands/draft/`, porcelain) does not read it yet.
