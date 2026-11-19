# TSK-172 status

- Branch task/TSK-172-cli-draft-words, reset to main 5f9e603b.
- Plan: core `escaped_keeping_lines` public (wrapper in library/mod.rs; paths.rs out of scope); status.rs holds
  OWN, KEPT_UNMANAGED, kept_unmanaged; porcelain record `no-longer-managed <path>`; draft show list/heading and
  apply-draft review note; SOURCE shared from apply.rs; e2e cli_draft_kept.rs.
- Porcelain.rs (re-exports) is out of scope: porcelain/draft.rs keeps its own predicate copy; proposal filed.
