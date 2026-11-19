# Matching and usage (batch after milestone 1, 2026-10-12)

- Always read (TSK-001..004, every agent): core/formats/README.md, core/library/templates.md,
  development/golden-vectors.md; format work also its format page; development/rust-workspace.md for crate tasks.
- Used without being assigned: core/formats/text-and-whole-file.md, core/history/update-and-unapply.md (merge
  semantics), testing/golden-vectors.md. Assign them to handler tasks.
- Assigned but not read: none seen. Not read lately: architecture/modes.md, ports-and-adapters.md, security,
  e2e.md, tiers.md (except TSK-001), glossary.
- Agents write `Wiki: missing` for edge cases; check for them in Logs of handler tasks. Handler tasks should get
  core/formats/handler-pitfalls.md as a must-read.
- Wiki lines in pages run past 120 characters when edited by hand: run `awk 'length>120'` on touched pages.
- Pages edited by many tasks (markdown.md, toml.md) stay near 440 words; plan a split before 570.

# References batch for TSK-009/010 (2026-10-11)
- Task scopes that include `wiki/pages/**` write new pages: put the nearest existing page (joining.md, templates.md)
  first in Must read. Vector-harness tasks: development/golden-vectors.md first, handler-pitfalls.md for byte cases.
- `Wiki: missing` lines stay in the finished task's Log (records are not mine to edit); the note is the thing removed.

# References batch for TSK-011/012 (2026-10-11)
- Closest model for adapter and render tasks is core/library/template-toml.md (port as built, flatten result with
  `render`/variables); ports-and-adapters.md for adapter tasks.
- Reviewer notes on path probes now live in testing/library-path-probes.md; assign it to tasks reading paths.
- Tasks renamed by the Leader (join by copy: TSK-012 -> TSK-022): grep `wiki/` for stale task numbers each batch.
- Do not `git add agents` blindly: other agents leave untracked notes there.

# References batch for TSK-023 (2026-10-11)
- Reviewer probe notes (minijinja, line endings, unreadable content) now live in core/rendering/README.md and
  testing/probe-matrices.md; assign probe-matrices.md to handler and rendering review tasks.
- References for TSK-024 (2026-10-11): closest model is handler-pitfalls.md (TSK-006 edit plan); markdown.md is at the word limit, so TSK-024 may split it.

# Maintenance batch after milestone 2 (2026-10-11)
- Most read (TSK-005..024 Logs): development/working-in-worktrees.md, core/library/template-toml.md,
  development/golden-vectors.md, core/formats/handler-pitfalls.md, markdown pages, ports-and-adapters.md.
  Assigned and read: probe-matrices.md, git-adapter-probes.md, library-path-probes.md, rendering/README.md.
- Never in a Log: testing/e2e.md, tiers.md, architecture/modes.md, development/scripts.md, history/* (ctxm-folder,
  registry), glossary process/project terms. History pages become must-read from milestone 3.
- Logs of finished tasks still name `core/formats/markdown.md` (now `markdown/`): history, do not edit.
- Task numbers in prose pages drift: grep `wiki/` for `TSK-` each batch; keep them only where a page says who built it.
- Reviewers' `Wiki: missing` lines named notes in `agents/reviewer/`; clear them each batch. A page with a
  `testing/` probe topic that outgrows 600 words gets a sibling page (git-writer-probes.md), not a split folder.
- Pages at 570+ words: core/library/joining.md (599), template-toml.md (598), rendering/README.md (582),
  handler-pitfalls.md (571). Split before the next task edits them.

# References batch for TSK-025 (2026-10-11)
- Closest models: writing-copies.md (TSK-022 write side), storage-and-pins.md (TSK-012 read side). Reviewer note on
  probing one construct per case now lives in testing/probing-refusals.md; rendering/README.md `debug()` line checked true.

# References batch for TSK-026/013/027 (2026-10-11)
- History pages are now real (ctxm-folder.md, project-files.md); cli/ has library-and-config.md and
  output-and-exit-codes.md. TSK-025 owns core/library/ edits until merged; recheck ports-and-adapters.md after it.
- Word limits: handler-pitfalls.md 573, rendering/README.md 597 (TSK-013 edits its `.j2` line: split first),
  merge-and-replace.md 480. Run `awk 'length>120'` on touched pages.

# References batch for TSK-028/029 and notes after wave 1 (2026-10-12)
- Reviewer notes moved into `testing/probes/` (testing/ root was at 9 of 10 items; new probe pages go there).
  Must read for write-adapter tasks: project-files.md + writing-copies.md; reviewers also the probes pages.
- Word limits: core/history/project-files.md 581 (TSK-028 edits it: split or trim first), probe-matrices.md ~585.
- No python in the environment: use sed/awk for edits.

# References batch for TSK-014/030/031/032 and notes (2026-10-12)
- Split core/history/project-files.md (593 -> 377 words): symlink, executable-bit, rollback and `Remove` detail now in
  write-refusals.md. A task whose scope names project-files.md for rollback text must also list write-refusals.md.
- Reviewer notes cleared (escaping equivalence -> cli-binary-probes.md, rollback naming -> project-write-probes.md,
  `git archive` probe -> working-in-worktrees.md). Pages near the limit: probe-matrices.md ~585, handler-pitfalls.md.
- No python or sed multi-line tricks needed: perl is available for editing task items.

# References batch for TSK-031/033 and maintenance after wave 3 (2026-10-11)
- Closest model for command tasks: cli/output-and-exit-codes.md, then history/status-and-diff.md. Apply-related tasks:
  core/history/apply-plan.md first. Reviewer notes cleared into testing/probes/ (apply-plan-probes.md is new).
- Page dates: never write a `reviewed:` after today's date (a batch had 2026-10-12 by mistake; fixed).
- apply-plan.md is 572 words (TSK-031 may edit it); status-and-diff.md and apply-plan.md still say the doubles are
  loaded by `#[path]` — TSK-033 removes that; its scope lacks core/history pages, so check them next batch.

# References for TSK-015/037 and maintenance after wave 4 (2026-10-11)
- TSK-015 spans history, apply, formats, merge and vectors: flagged as wide. Closest model apply-plan.md.
  TSK-037 (CLI e2e/porcelain): apply-command.md first.
- Usage (TSK-031/033 Logs): read and useful: output-and-exit-codes.md, apply-plan.md, update-and-unapply.md,
  status-and-diff.md, write-refusals.md, cli-binary-probes.md, probing-refusals.md. Not read: tiers.md, e2e.md lately.
- Reviewer notes cleared into mutation-and-mode-probes.md and cli-binary-probes.md. testing/ is at 10 items: new
  probe pages go in testing/probes/. e2e.md still says cli_support is loaded by `#[path]`: TSK-037 changes it.
- Long-line fix recipe: perl wrap at 118 columns per list item; front-matter `covers:` lines may exceed 120.

# References for TSK-034/035 and maintenance after wave 5 (2026-10-11)
- TSK-034 (unapply plan) closest model update-plan.md; TSK-035 (commands) apply-command.md. TSK-034 adds a page to
  core/history/ (now 9 items; 10 is the limit: a further page needs a merge or subfolder).
- update-plan.md is 581 words and TSK-035 edits it: trim before adding. TSK-015 Log: its 8 assigned pages were read.
- Reviewer notes cleared: base copies of dropped files -> testing/probes/update-probes.md, `od -c` -> development/golden-vectors.md.

# References for TSK-040/041/016/042 and maintenance after wave 6 (2026-10-12)
- Usage (TSK-034/039/035 Logs): read and useful: update-plan.md, status-and-diff.md, output-and-exit-codes.md,
  apply-command.md, e2e.md, cli-binary-probes.md, update-probes.md (the Held pattern). Assigned but not read: none seen.
  Not read lately: tiers.md, security, modes.md, glossary. Task Logs name the old `core/history/update-plan.md`
  paths (before the plans/ move): history, do not edit.
- Reviewer notes cleared: hand-made git library for probing update -> testing/probes/update-probes.md; diffy glued
  markers -> new core/formats/conflict-markers.md (TSK-041 owns correcting it); unapply restore merge note was
  already in update-and-unapply.md.
- Word limits: update-plan.md 579, cli/output-and-exit-codes.md 600 (TSK-016 edits its porcelain text: split first),
  handler-pitfalls.md 588, text-and-whole-file.md 592, toml.md 592 (TSK-041 may edit them: trim first), ctxm-folder.md
  514 (TSK-040 adds the lock version 3), probe-matrices.md 586. History folder holds 9 items, plans/ 4.
- Shared-line merges (TSK-040/016 struct literals) are the Leader's; Must read put the closest model first.

# References for TSK-043 and maintenance after wave 7 (2026-10-12)
- TSK-043 (CLI corrections): closest model update-all-command.md, then apply-command.md. Its scope owns wiki/pages/cli/**:
  it must rewrite the "Untracked files are left out" line in update-all-command.md and the pathspec text.
- Reviewer note on update --all and the registry cleared (set_current_dir line added to update-all-command.md).
- TSK-042 owns unapply-plan.md (573 words, one line over 120 columns at line 50), original-flag.md, markdown/**.
  Pages near the limit: update-plan.md 588, apply-plan.md 586, text-and-whole-file.md 583, toml.md 582, ctxm-folder.md 562.
- Open: project-fs-adapter.md and write-refusals.md say the adapter ignores clears_executable (proposed correction
  adapter-clears-executable-on-restore.md); recheck when that is built.

# TSK-044 references, TSK-043 note (2026-10-12)
- git2 pathspec note moved to update-probes.md; update-all-command.md split (590 -> 478 words): new cli/registry-file.md (cli holds 9 items).
- TSK-044 closest model project-fs-adapter.md; its scope shares original-flag.md with TSK-042.

# References for TSK-036 and maintenance after TSK-043/044 (2026-10-12)
- TSK-036 closest model apply-command.md; its scope lacks core/history/registry.md (needs `unregister`), crates/core/src/registry,
  update-and-unapply.md, original-flag.md, status-and-diff.md (diff --original), testing/e2e.md: a worker editing them will
  leave stale wiki text (registry.md says "no unregister yet"). Recheck these pages after the merge.
- Recheck after TSK-042 merges: markdown/restore.md (new) should be in wiki: of Markdown-touching tasks; unapply-plan.md line 50
  is over 120 columns (left to TSK-042); unapply-plan.md 566 words, original-flag.md 317.
- TSK-043/044 workers updated their pages correctly; long lines fixed in cli/apply-command.md and update-all-command.md.

# Maintenance batch after milestone 3 (2026-10-12)
- Usage (TSK-042/044/036 Logs): read and useful: unapply-plan.md, original-flag.md, markdown/update.md, markdown/README.md,
  cli/apply-command.md (the shared session), status-and-diff.md, project-fs-adapter.md, write-refusals.md,
  cli-binary-probes.md, project-write-probes.md, mutation-and-mode-probes.md, update-probes.md. Assigned but not read: none.
  Never in a Log this milestone: tiers.md, modes.md, security, glossary, storage-and-pins.md, library pages.
- Reviewer notes cleared: heading-edit probes -> testing/probes/section-merge-probes.md; unapply probes -> unapply-probes.md
  (testing/probes/ is now at 10 items: new probe pages need a subfolder or a merge).
- Assign section-merge-probes.md to Markdown merge/restore review tasks, unapply-probes.md to unapply tasks.
- Word limits: storage-and-pins.md 593, update-plan.md 588, handler-pitfalls.md 588, probe-matrices.md 586,
  apply-plan.md 586, apply-command.md 585, text-and-whole-file.md 583, toml.md 582, restore.md 576, unapply-plan.md 567.
- `crates/core/src/formats` no longer exists (covers fixed: text, markdown, toml, whole_file).

# References batch for TSK-017..020 and maintenance after milestone 3 (2026-10-12)
- server/ and web-ui/ hold one planned README each; TSK-017 (contract) rewrites both, so TSK-018..020 Must read
  starts with them. Provisional Must read on outlines: revise when the Leader writes them in full.
- Contract tasks: closest model is cli/porcelain.md (fixed words), then status-and-diff.md and output-and-exit-codes.md.
- Reviewer probe note (NixOS harness) now in testing/probes/unapply-probes.md (probes/ is at 10 items).
- Never use `cat > file` without a heredoc in a command chain: it waits on stdin. Export vars used by perl.

# References for TSK-018 and maintenance after TSK-046/019 (2026-10-12)
- TSK-018 (server): Must read api-contract.md, local-security.md, web-ui/README.md first; 16 pages in `wiki:` (it spans
  server, core, cli, web, build: wide but one adapter). No finished server exists, so the contract page is the model.
- Usage (TSK-046/019 Logs): read and useful: resolve.md, joining.md, registry.md, apply-plan.md, api-contract.md,
  local-security.md, web-ui/README.md, mutation-and-mode-probes.md. Never in a Log: tiers.md (now lists the web checks),
  modes.md, glossary, security/README.md.
- Split apply-plan.md (600 -> 568): identifier now in plans/apply-identifier.md (plans/ holds 6 items). Reviewer notes
  cleared into web-toolchain.md (lock review) and apply-identifier.md. Hand-wrapped lines run over 120: check with awk.
- After TSK-018 merges: api-contract.md still lists "openapi.yaml still calls compose_link added by TSK-018" as out of date;
  remove that bullet if the docs were fixed. Recheck server/README.md covers and web-toolchain (embedding the UI).

# References for TSK-020/047 and notes after TSK-018 (2026-10-13)
- TSK-020 (web project views) closest model web-ui/structure.md; TSK-047 (corrections) local-server.md. Both run in parallel.
- Reviewer note on probing `ctxm serve` moved to testing/probes/server-probes.md; apply-plan-probes.md merged into
  history-lock-probes.md to free a slot (testing/probes/ is at 10 items again: merge before adding).
- rust-workspace.md, architecture/workspace.md and e2e.md updated for crates/server. After TSK-047 merges, recheck
  local-server.md ("repeated in the server" paragraph, 594 words: trim) and api-contract.md (compose_link bullet).

# Maintenance batch after milestone 4 (2026-10-13)
- Usage (TSK-017/046/019/018/047/020 Logs): read and useful: api-contract.md, local-security.md, cli/porcelain.md, status-and-diff.md,
  output-and-exit-codes.md, web-toolchain.md. Used without being assigned (TSK-020): core/formats/conflict-markers.md and
  text-and-whole-file.md: assign them to web-ui tasks that write file content. Never in a Log: modes.md, glossary, security/README.md.
- Split: local-security.md (596 -> 422) with new server/guard.md; web-ui/structure.md (591 -> 357) with new web-ui/testing.md.
  Reviewer notes cleared: line endings in CodeMirror -> web-ui/testing.md; moved-helpers grep -> development/wiki-pages.md.
- Proposed web-toolchain-package-list.md was a wiki change: done by the librarian (web-toolchain.md lists the merge view's packages).
- testing/probes/ holds 9 pages + README (10): a new probe page needs a merge or subfolder.
- Near the limit: web-ui/README.md 576, probe-matrices.md 587, local-server.md 558.

# References batch for TSK-021/048/049 (2026-10-13)
- Web-ui tasks writing file content: conflict-markers.md and text-and-whole-file.md (assigned to TSK-049). Pages over 570
  words: web-ui/browser-check.md (600), core/formats/handler-pitfalls.md (588), text-and-whole-file.md (583),
  toml.md (582), web-ui/README.md (576); TSK-048 and TSK-049 edit some: split first.
- No page covers packaging (nix build, notices); TSK-021 writes it under development/.

# References for TSK-050 (2026-10-13)
- TOML mixed line endings: Must read conflict-markers.md + toml.md (both in scope; toml.md 582 words, trim before editing),
  worker also handler-pitfalls.md (588). After the merge, conflict-markers.md "TOML per-key block" bullets and the
  "one exception" sentence, and toml.md's CRLF line, must be rewritten.

# References batch for TSK-051/052 (2026-10-13)
- Notices task: packaging.md is the model. Vector-gap task: toml.md + handler-pitfalls.md; the doc-comment convention is in no wiki page (gap).

# References batch for TSK-053 (2026-10-13)
- Packaging wording: packaging.md only (the model and the page in scope; 502 words). Shares THIRD-PARTY-NOTICES with TSK-051.

# Maintenance batch after milestone 5 and release 0.1 review (2026-10-13)
- Usage (TSK-021/048..053 Logs): read and useful: conflict-markers.md, toml.md, handler-pitfalls.md, golden-vectors.md,
  packaging.md, web-ui/README.md, browser-check.md, web-ui/testing.md, web-ui/merge-view.md. Assigned but not read: none.
  Never in a Log this milestone: modes.md, glossary, security/README.md, tiers.md.
- Reviewer notes cleared: CodeMirror invertedEffects and Svelte specificity -> merge-view.md; stale branch base ->
  working-in-worktrees.md; TOML final break -> toml.md; markdown section style and diffy probe already in
  conflict-markers.md / working-in-worktrees.md. Relink probe recipe (TSK-021 gap) -> working-in-worktrees.md.
- Hand-wrapped lines still run over 120 columns: use the scratchpad perl wrap (118 columns) on touched pages only.
- Word limits: toml.md ~585, packaging.md 576, web-ui/README.md 588, handler-pitfalls.md 588, working-in-worktrees.md 513.

# References batch for TSK-054..060, release 0.2 (2026-10-31)
- Web UI tasks: closest model web-ui/structure.md, plus README.md (rules) and testing.md (stub). TSK-056 splits web-ui/README.md (588) and web-toolchain.md: recheck the `wiki:` of TSK-057..060 after it merges.
- web-ui/browser-check.md is 588 words: tasks adding browser-check text (TSK-055/057) may need to split it.
- Recheck 2026-10-31 (TSK-057..060): web-ui README 567 words, folder at 10 items; new pages there need a subfolder split first.

# References for TSK-063 (2026-10-31)
- Correction to routes-history.ts: addresses.md is the only page to change (its `routes-history.ts` bullet and the "guesses its depth" bullet of the not-found entries); TSK-062 does not edit it.

# Maintenance batch after 0.2 milestone 1 (2026-10-31)
- Web UI pages sit near 600 words (look.md, shell.md ~580): next task adding to them should add a sibling page
  (the screens folder has 9 of 10 items), not a section.
- `covers:` of sibling pages must not overlap: list files, not `views/**`, when two pages split one folder.
- Reviewer notes moved: restyle and hash notes into screens pages, split and merge-tree tips into development/.
- Page width: only table rows and front matter run past 120 characters on purpose.
- Only Wiki: missing lines in 0.2 m1 Logs were TSK-054 (server serves `/` only, already in structure.md) and
  TSK-059 (block component in `<p>`, now in structure.md).

# Maintenance batch and release review, release 0.2 (2026-10-31)
- Split look.md (598 -> 537; wrapping.md new, screens/ is now at 10 items), shell.md (589 -> 511; its Chrome-check
  bullets now in checks/browser-check.md), toml.md (576 -> 417; toml-update.md new). Tasks touching look or wrapping
  rules: wrapping.md first. Pages near 570: unapply-plan.md, working-in-worktrees.md, apply-plan.md.
- Tester's "inline style violates CSP" Log entry is the CSP control (browser-check.md now says so).
- Further splits in screens/ need a sub-folder: merge or nest before adding a page.

# References batch, release 0.3 (2026-10-31)
- TSK-068..075 assigned. Closest models: screens-0-2.md (all library screens incl. Fragment, Compose, Template),
  joining.md / writing-copies.md (core), api-contract.md + local-server.md (API). No python/node on the host: edit
  task files with perl.
- Version files and `info.version` of the API: section "Versions" in development/packaging.md (development/ is at 10 items,
  web-ui/screens/ at 10: a new page there needs a merge).
- Gaps left for later batches: Markdown renderer (ADR-018 §1), fonts, drag-reorder, description UI: pages come with
  TSK-068/071/073/074 (their scopes include wiki/pages/web-ui/**).

# Maintenance batch after 0.3 milestone 2 (2026-11-01)
- TSK-079 (name check once, stub split) touches api-contract.md (598), local-server.md (600), stub-and-tests.md (598): all three
  must be trimmed before adding. Its Must read carries the TSK-078 reviewer's dropped facts. Recheck all three after the merge, and
  remove agents/reviewer/server-template-name-checks.md (the one note left) once local-server.md says which check each operation uses.
- Reviewer notes moved: mixed-compose equivalence -> following-and-copying.md; scratch probe crate -> git-adapter-probes.md;
  Markdown safety review -> markdown.md; drag/keys -> screens/shortcuts.md; web description review -> description.md.
- Tester drivers of 0.3 -> checks/browser-drivers-0-3.md (checks/ holds 6 items). m4-browser.mjs `MORE=1` compose is stale.
- Pages near 600: stub-and-tests.md 598, compose.md 598, markdown.md 588, browser-drivers.md 546.
- Usage: description.md, markdown.md, editing-descriptions.md, api-contract.md, local-server.md, stub-and-tests.md read in 0.3 Logs;
  screens/ pages rarely. Testers read only the heads of long must-read pages: keep the first lines of a page a summary.

# Release 0.4 start (2026-11-01)
- Rule adopted (guidelines.md, Limits): one-sentence summary under the title; split at the limit before trimming facts.
  Splits: compose.md -> + compose-moving.md; stub-and-tests.md -> + ui-testing.md (happy-dom/CodeMirror); api-contract.md -> + api-writes.md
  (core pieces, descriptions, CLI-only). TSK-084 adds its authoring section to api-writes.md (209 words), not api-contract.md.
- References TSK-081..088 set. Recheck TSK-086/087 `wiki:` after TSK-085 merges: its new editor page should be their first Must read.
- Edit task files with perl (apply.pl in the scratchpad pattern: replace `^wiki:\n` and `## Must read\n\n`).

# References batch for TSK-091/092 (2026-11-02)
- cli/README.md (561 words) and core/authoring.md (594) are at/over the limit and both tasks edit them: trim or split in milestone 1 maintenance. cli/ is at 10 items.

# Maintenance batch after 0.4 milestone 1, references TSK-095 and recheck TSK-085..087 (2026-11-02)
- Moves: core/library/writes/ (README, writing-copies, editing-descriptions, authoring, storing-authored-templates; library/ is at 9);
  cli/update-all/ (README = update-all-command, registry-file; cli/ is at 10 again, template-command.md is new). Finished tasks'
  `wiki:` keep old paths. `crates/core/src/library/author/mod.rs` doc comment still names `wiki/pages/core/authoring.md`
  (code: filed as a proposed correction).
- check-wiki warnings are now 0 (one-sentence summaries added to 12 pages). Heuristic: a paragraph opening with `**` counts as a list.
- Usage (TSK-081..094 Logs): read and useful: authoring.md, writing-copies.md, editing-descriptions.md, git-writer-probes.md,
  cli/README.md, template-editor-api.md, server-tests.md, guard.md, local-server.md, stub-and-tests.md, scripts.md,
  wiki-pages.md, mutation-and-mode-probes.md. Used without being assigned: working-in-worktrees.md, wiki-pages.md (TSK-083).
  Never in a Log: tiers.md, modes.md, glossary, web-ui/screens/*.
- The Leader extends scopes for page moves; a task that adds a page needs the target folder's count checked first (TSK-081, 083 lost time).
- Pages near the limit: authoring.md 572, storing-authored-templates.md 561, editing-descriptions.md 557, git-writer-probes.md ~597
  (split before the next edit), template-editor-api.md ~540.
- TSK-085 Must read: template-editor-api.md first (max 4 per role: structure.md went to `wiki:`). TSK-086 got it too; TSK-087 needs no API page.
  After TSK-085 merges, its editor page should lead TSK-086/087 Must read.

# Maintenance batch and release review, release 0.4 (2026-11-05)
- Splits: authoring.md -> + authoring-plan.md; template-editor-api.md -> + template-editor-stub.md; git-writer-probes.md -> folder
  (README, copies, descriptions); markdown.md -> + checks/markdown-checks.md; browser-check.md -> + checks/browser-frame-checks.md.
  New core/formats/merge-types.md (which handler offers which merge type; `check_merge_type` the one rule).
- Full folders (10 items): web-ui/, web-ui/screens/, testing/, testing/probes/. New pages there need a nest first.
- Pages at 560+: look.md 592, screens-0-2.md 583, cli-binary-probes 580, packaging 579, mutation-and-mode-probes 575, addresses 571.
- A link check (backticked `*.md` resolved against the page's folder) found 8 wrong relative paths after earlier moves: run it each batch.
- Usage (TSK-085..101 Logs): read and useful: template-editor-api.md, stub-and-tests.md, ui-testing.md, addresses.md, shortcuts.md,
  screens-0-2.md, wrapping.md, description.md, markdown.md, template-editor/*, authoring.md, text-and-whole-file.md. Never in a Log:
  tiers.md, modes.md, glossary, editor/merge-view.md. Reviewer/worker `Wiki: missing` lines all moved; agents/reviewer/ is empty.

# Release 0.5 start (2026-11-09)
- Freed full folders by nesting (folder README = the old page): web-ui/compose/, web-ui/markdown/ (+ description.md), screens/{look,addresses,screens-0-2}/,
  testing/library-probes/, testing/probes/{history,cli-binary-probes,mutation-and-mode-probes}/, development/packaging/ (+ versions.md, gotchas.md),
  core/formats/{toml,line-merge}/, plans/unapply-restore.md. Finished tasks' `wiki:` keep old paths. The relink recipe (perl over backticked paths, a
  map file of old -> new) works: run a backtick link check after every move; the noise baseline is example names (a.md, rust/CLAUDE.md).
- Still at 10 items: core/history, cli, wiki/pages root (README + 9 areas = 10). TSK-106/107/108 may add pages there: nest first.
- References TSK-105..111 set. TSK-105 models: formats/toml/README.md, merge-types.md; TSK-106 toml/update.md; TSK-107 plans/unapply-restore.md + markdown/restore.md;
  TSK-109 cli/template-command.md; TSK-110 packaging/README.md. TSK-111 scope lacks wiki-pages.md (says "warns").
- After TSK-105 merges: formats/README.md "Later" line (JSON) and merge-types.md table need the json row; TSK-106/107 Must read should then add the JSON page.

# References TSK-114/115 and maintenance after 0.5 milestone 2 (2026-11-09)
- TSK-114 closest model cli/porcelain.md + template-command.md; TSK-115 json/update.md (TSK-113 splits it: recheck its Must read) and
  testing/probes/json-probes.md (new; the reproduction stays in agents/reviewer/json-silent-clean-repro/ until TSK-115 merges, then remove it
  and the link in json-probes.md).
- Usage (TSK-105..111 Logs): read and useful: toml/README.md, toml/update.md, merge-types.md, handler-pitfalls.md, golden-vectors.md,
  json/README.md, line-merge/conflict-markers.md, unapply-restore.md, markdown/restore.md, template-command.md, authoring.md,
  authoring-plan.md, packaging/README.md, scripts.md, wiki-pages.md, working-in-worktrees.md. Never in a Log: tiers.md, modes.md, glossary.
- Split: working-in-worktrees.md (568) -> + merge-and-check-recipes.md (development/ now holds 10 items: nest before adding).
  Reviewer notes cleared: JSON probes -> testing/probes/json-probes.md; fixed-word surfaces -> merge-types.md; folder-add probe ->
  cli-binary-probes/more-probes.md; stub-nix probe -> packaging/gotchas.md. A TSK-111 reviewer note (wiki-check-on-a-copy.md) sits only in a
  worktree: run check-wiki on a copy through `nix develop -c`.
- Long lines: tables and front matter may pass 120; hand-edited bullets did (golden-vectors.md, merge-types.md): run awk each batch.

# References for TSK-119 and maintenance after TSK-113..117 (2026-11-10)
- Closest model for a handler "never silently clean" fix: json/update/conflicts.md (TSK-115); probe: testing/probes/json-triple-probes/ (a folder)
  (source in `agents/librarian/probes/json-random-triple/`, copy to a role's tmp-task/probe/; reusable, should live in tests/ or scripts/).
- Usage (TSK-113..117 Logs): read and useful: json/update/conflicts.md, handler-pitfalls.md (diffy entry, saved ~10 min), working-in-worktrees.md
  (probe crate recipe), golden-vectors.md, cli/template-command.md, packaging/gotchas.md (stub-nix). Not read: glossary, tiers.md.
- Split: json-probes.md -> json-triple-probes/; handler-pitfalls.md -> edit-plan-pitfalls.md (offset-based plans);
  conflict-markers.md -> line-merge/marker-line-endings.md. formats/ holds 10 items: split it into a folder before adding another page.
- Tasks' Goal/Testing notes may still name `testing/probes/json-probes.md` for the triple probe: it is now the folder json-triple-probes/.

# References TSK-120/121 and maintenance after TSK-118/119 (2026-11-10)
- TSK-120 closest model toml/update.md + toml-triple-probes.md; TSK-121 json/update/conflicts.md + toml/update.md. Both edit toml/update.md (text may be shared).
- Moved handler-pitfalls.md, edit-plan-pitfalls.md, edge-shapes.md into core/formats/pitfalls/ (formats/ now 8 items). Source comments name `handler-pitfalls.md` bare: still true.
- Reviewer note on the TOML probe cleared into toml-triple-probes.md. Probe sources (agents/worker/probes/toml-random-triple, agents/librarian/probes/json-random-triple) stay: a permanent home (tests/probes/) is a layout proposal for the owner.
- Usage (TSK-118/119 Logs not re-read in full): toml/update.md, toml-triple-probes.md, packaging/README.md were the pages touched.

# References TSK-122 and maintenance after TSK-120/121 (2026-11-10)
- TSK-122 closest model toml/update.md + toml-triple-probes.md. Fixed now (not left to TSK-122) the "comment-only changes dropped" wording in toml/update.md. Rewrap long lines with a heredoc rewrite of the paragraph; when using `head -N` on a page, count the front matter (4 lines) so the title is not doubled.
- Reviewer wiki notes in Logs were all non-blocking form fixes; agents/reviewer/ was empty.

# Maintenance after TSK-122 and 0.5 release review (2026-11-10)
- Reviewer note on VECTOR-mode probing cleared into toml-triple-probes.md (554 words). Split development/packaging/README.md (587) -> + install.md and development/golden-vectors.md (577) -> golden-vectors/{README,runner}.md; links relinked (grep `golden-vectors` in wiki after a move; code and docs did not name it).
- Folders at 10 items: wiki/pages, development, cli, core/history, testing/probes (nest before adding). Pages reviewed before 2026-10-14 with covered code changed since: ~49 (list by the loop in the release-review investigation task).
- Line width over 120 is not in the guidelines (only in my habit): ~40 hand-edited lines in ~30 pages pass it; fix a page's lines when touching it.
- Usage (TSK-118..122 Logs): read and useful: toml/update.md, toml-triple-probes.md, handler-pitfalls.md, working-in-worktrees.md. Not read: glossary, tiers.md, modes.md.

# Maintenance batch after 0.6 milestone 1 (2026-11-16)
- TSK-131/132 read as assigned: template-toml.md, api-contract.md, joining.md, screens-0-2/README.md, look/README.md,
  flattening.md (used, not assigned: add it for walk tasks), server-tests.md, browser-drivers.md.
- Lineage pages: core/library/lineage.md (543 words), web-ui/lineage/ (README, sections, tests; split by TSK-135 from lineage.md).
- Tester/driver notes go to web-ui/checks/browser-drivers.md (now split into browser-drivers-0-6.md).

# Maintenance batch and release review, release 0.6 (2026-11-16)
- Checked after TSK-133: no page still describes the *Copied from* card; web-ui/lineage/, screens-0-2/README.md and
  browser-drivers-0-6.md are true. Tester `Wiki: missing` lines of milestone 1 were already in browser-drivers-0-6.md.
- Usage (TSK-131..133 Logs): read and useful: lineage pages, compose/README.md. Used without assignment: flattening.md.
  Not read lately: glossary, tiers.md, modes.md. lineage.md pages: core 543 words (split core before it grows).
- development/packaging/versions.md left alone (TSK-134 owns it).

# Maintenance batch and release review after TSK-135 (2026-11-16, before rc.2)
- TSK-135 split web-ui/lineage.md into web-ui/lineage/{README,sections,tests}.md; all wiki links were relinked and the
  pages match web/src/lib/lineage. Task Logs of TSK-132/133/135 still name the old path (records, left as they are).
- Usage (TSK-135 Log): must-reads read and useful: lineage (web), screens-0-2/README.md, look/README.md; used without
  assignment: core/library/lineage.md, library-gotchas.md, shortcuts.md, browser-drivers-0-6.md, ui-testing.md. For
  web-UI tasks assign ui-testing.md and browser-drivers-0-6.md. Not read lately: glossary, tiers.md, modes.md.
- core/library/lineage.md is 543 words: split before the next growth. Table rows in web-ui/lineage pages pass 120
  characters (tables cannot wrap).

# Maintenance batch and release review, 0.6 before rc.5 (2026-11-17)
- TSK-143/144 pages true against code. Reviewer notes fixed: GraphLegend.svelte added to graph-gotchas covers; look
  and compose READMEs' reviewed dates set. Rule: when a task edits a page, check its `covers:` lists every file the
  new text describes. Usage: sorting.md, graph.md, look/README.md, browser-drivers-0-6.md read as assigned.

# Maintenance batch and release review, 0.6 before rc.6 (2026-11-17)
- TSK-145..148: split outline.md into outline/{README,shape}.md (lineage/ stays at 9 items); card/page bullets moved
  from lineage/README.md to sections.md. Code paths in wiki tables are written `src/lib/...`, never `../lineage/...`.
- Rule line for the 200-line limit now in web-ui/README.md; d3-force facts in network-gotchas.md.
- Over 570 words: lineage/graph.md (578), screens/shortcuts.md (590): split before the next edit. Folders at 10:
  wiki/pages, development, cli, testing/probes, web-ui/checks, core/library, core/history (nest before adding).
- Usage: lineage graph.md, README.md, sorting.md read by all four tasks; graph-gotchas, browser-drivers-0-6,
  packaging/README.md by TSK-146. For web-UI view tasks assign also the 200-line rule (web-ui/README.md).

# Maintenance batch after 0.7 milestone 2 core (2026-11-18)
- Splits: update-command.md, status-and-diff.md, unapply-plan.md are folders now (links updated, finished tasks'
  `wiki:` left alone). Still 560-590 words: update-whole.md, apply-plan.md, lock.md (584), unapply-command/README.md,
  draft-apply.md, attribution.md; split before the next task edits them. core/history/ is at 10 items.
- Most read (Logs): plans/update-whole.md, update-plan.md, apply-plan.md, apply-identifier.md, ctxm-folder/lock.md,
  library/flattening.md, cli/apply-command.md, unapply-restore.md. Assign update-whole.md and lock.md to any
  several-templates task; draft tasks: draft*.md, attribution.md, flattening.md.
- Testers did not read their Must read pages in full: put at most 1-2 pages in a tester group and name the section.
- Notes in agents/reviewer/ left by reviewers each time repeat what a Log says; move them in the next batch.
- Pages named by Wiki: lines as costly to find: which e2e test asserts apply refusals (grep `cli_apply_refusals.rs`).

# References TSK-169/161 (2026-11-18)
- Split before the tasks: unapply-command/README.md -> + session.md; draft-apply.md -> + ctxm-folder/own-layer.md (new);
  cli/apply-command.md + apply-review.md nested into cli/apply-command/{README,review}.md (cli/ 9 items; draft-command/ makes 10).
  Finished tasks' `wiki:` keep old paths. TSK-169 scope names the old `unapply-plan.md` (now the folder unapply-plan/) and lacks own-layer.md.
- Closest models: TSK-169 unapply-plan/several.md; TSK-161 template-command.md. Pages near the limit: lock.md 584, update-whole.md 581,
  unapply-restore.md 558, cli/README.md 537.

# Maintenance batch and release review, 0.7 before rc.1 (2026-11-19)
- Splits: cli/output-and-exit-codes.md -> folder (README + escaping.md); server/local-security.md -> folder (README +
  writes.md). Folders now at 10: pages root, cli, server, development, core/library, core/history, core/history/plans,
  testing/probes, web-ui/checks, web-ui/screens. Nest before adding to any.
- Pages at 579-595 words (split before the next edit): browser-drivers-0-6, unapply-restore, screens/structure,
  porcelain, lock, update-whole, apply-plan. Assign none of them to a task whose scope edits them without a split first.
- Reviewer notes of 0.7 moved: draft/own-layer notes -> draft-apply.md, own-layer.md; CLI module visibility ->
  cli/README.md; guard walk-through -> testing/probing-refusals.md; mutation check -> merge-and-check-recipes.md;
  phone/dark checks -> browser-frame-checks.md; denylist test rule -> server/local-security/writes.md; list-item
  hazard -> development/wiki-pages.md. "Which files match on a new case": rust-workspace.md (variants) and
  web-ui/screens/addresses/README.md (screen kind). Put these two first in Must read of tasks adding a kind/word.
- Usage (0.7 Logs): most read draft-preview.md (6 of 9 tasks), cli/draft-command/README.md, unapply-plan/several.md,
  own-layer.md, draft-apply.md, porcelain.md, packaging/versions.md. Assigned, not read: none seen. Not read lately:
  architecture/*, security/README.md, glossary, testing/tiers.md.
- Testers open Must read pages only when the dispatch quotes the section; keep a tester group to 1-2 pages and name the
  heading in the reason.
- Staleness check by `covers:` dates is noise (crate-wide globs). Check named files exist instead (script in this batch:
  backticked `*.rs|ts|svelte|sh|md` of the new pages against `git ls-files`).
