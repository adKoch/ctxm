# Where a fixed word (merge type, warning) is repeated — review probe (TSK-108, 2026-11-09)

A new core word (`crates/core/src/words.rs`, `merge_type.rs`) must appear in: `docs/api/openapi.yaml` enums
(`MergeType`, `Warning`), `docs/cli.md` (porcelain table, `template add --merge-type`), `web/src/lib/api/types.ts`
and `project-types.ts`, `web/src/lib/template-editor/draft.ts` `MERGE_TYPES`, `web/stub/author-checks.ts`
`MERGE_TYPES`. Since TSK-108 `web/tests/template-editor-json.test.ts` pins the contract enums equal to the client
types, the editor list and the stub list. Not pinned: `crates/cli/src/cli.rs` help text ("such as ...").
Quick probe: `grep -rln toml-override` / `grep -rln fragment-invalid-toml` outside `records/` and compare.
No web code maps warning words to sentences (only the types), so no UI text change is needed for a new warning.
