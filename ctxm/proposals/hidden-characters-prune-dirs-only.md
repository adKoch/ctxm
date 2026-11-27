# hidden-characters-prune-dirs-only
Proposed by: inspector, task `v0.8-archive-hidden-characters` (round 2, on b363d88c). For the group's sorting (5S scripts follow-ups).

1. (nit) `scripts/check-hidden-characters.sh:71`, the prune group `\( -path "$AGENTS_SCRATCH_PATH" ! -path "$BELOW_AGENTS_SCRATCH_LEVEL" \) -prune` has no `-type d`.
   - `.gitignore:17` is `/agents/*/tmp-task/`. The trailing slash means it ignores only a directory with that name.
   - The find group matches any entry. A regular file at `agents/<role>/tmp-task` would match: `-prune` returns true, so the `-o -type f -print0` branch never runs and the file is never read.
   - Git does not ignore such a file, so it could be committed unchecked. That is slightly more than `.gitignore` ignores.
   - Unlikely in practice. Adding `-type d` inside the group would make the two match exactly.


Also from the fix report and this inspection: "Docs: missing in `wiki/pages/development/scripts.md` / `wiki/pages/testing/script-tests.md`: a checked place can hold git-ignored scratch that exists only in the main checkout, so a run in a worktree cannot show it." For W3.
