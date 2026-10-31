---
title: Split wiki pages near the 600-word limit
status: folded into TSK-056
release: 0.2
found_by: [v0.1 release review (librarian)]
---
Investigation task returned by the librarian's v0.1 release review (2026-10-13), verbatim in the release plan's
source report. Wiki upkeep with no requirement; for 0.2 planning (owner).

Goal (librarian's words): Every page of the 13 listed holds at most about 540 words, so the next task that edits one
does not have to split first. Folders that would pass 10 items get subfolders, and every README and link stays true.

Scope proposed: wiki/pages/core/rendering/README.md, wiki/pages/cli/apply-command.md,
wiki/pages/core/library/storage-and-pins.md, wiki/pages/web-ui/README.md, wiki/pages/core/history/plans/update-plan.md,
wiki/pages/core/formats/handler-pitfalls.md, wiki/pages/testing/probe-matrices.md,
wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/development/web-toolchain.md,
wiki/pages/development/packaging.md, wiki/pages/core/formats/markdown/restore.md, wiki/pages/core/history/ctxm-folder.md,
wiki/pages/core/history/project-files.md, their folder READMEs, wiki/archive.md.

Acceptance (librarian's words): no listed page over 560 words (`wc -w`); `scripts/check-wiki.sh` passes and no link or
README line is false. Constraints: rules only moved or reworded, never changed; testing/, testing/probes/ and
core/history/ are at 10 items already. Out of scope: rule changes, source code.
Open gaps to place during the split: diffy full-line alignment (handler-pitfalls.md); the doc-comment convention.
