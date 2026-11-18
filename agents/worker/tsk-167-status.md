# TSK-167 status

Branch task/TSK-167-draft-apply. Core `draft::plan_draft` → `DraftPlan` (preview = its files, same id). Own layer
kept in `.ctxm/own.toml` + `.ctxm/own/<target>` (`history/own/`), lock format 6 marks own files with `.` last.
`update/whole/recording.rs`: `Recording::{Update, TakenOut, Drafted}`. Every plan reads the own layer. Wiki:
`ctxm-folder/draft-apply.md` (new), lock, draft, draft-preview, update-whole updated. Proposed:
`own-layer-on-unapply.md`. Round: review 2/3 (no-template draft refused; marked file without own.toml is MissingCopy).
