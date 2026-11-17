# Reviewing a branch that merged main (TSK-147, 2026-11-17)
- `git diff main...HEAD` shows only the task's own changes even after a merge of main; `git show <merge> -- <file>`
  prints the combined diff (`diff --cc`) of how a conflict was resolved: lines with two columns of marks show which
  side each row came from.
- Check word counts (`wc -w`) of conflicted wiki pages after the merge, not before: both sides may have grown them.
