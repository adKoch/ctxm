# Reading a trial merge without touching any worktree

`git merge-tree --write-tree <main> <task-commit>` prints the merged tree's id (first line; conflicts follow if any).
`git show <tree>:<path>` then shows a merged file, e.g. a wiki page two tasks both edited. Nothing is checked out or
committed, so it is safe for a reviewer (TSK-062: look.md edited by TSK-061 and TSK-062).

When a task inserts a new `##` section into a wiki page, read the merged page: paragraphs that followed the insertion
point now sit under the new heading (TSK-062, look.md's colour paragraph).
