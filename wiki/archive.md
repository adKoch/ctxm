# Archive

Pages taken out of `wiki/pages/`: path, reason, and the last commit that has it. Git keeps their text.

| Page | Reason | Last commit |
|---|---|---|
| `pages/core/history/ctxm-folder.md` | Split into the folder `pages/core/history/ctxm-folder/` (`README.md`, `lock.md`), TSK-056 | dd01639 |
| `pages/web-ui/structure.md`, `addresses.md`, `look.md`, `operations.md` | Moved to `pages/web-ui/screens/` (restructure before TSK-057) | 3c29159 |
| `pages/web-ui/merge-view.md`, `line-endings.md` | Moved to `pages/web-ui/editor/` | 3c29159 |
| `pages/web-ui/testing.md`, `browser-check.md`, `browser-drivers.md` | Moved to `pages/web-ui/checks/` (`testing.md` is now `stub-and-tests.md`) | 3c29159 |
| `pages/testing/git-writer-probes.md` | Split into the folder `pages/testing/git-writer-probes/` (`README.md`, `copies.md`, `descriptions.md`), 0.4 maintenance | 08d9398 |
| `pages/web-ui/lineage.md` | Split into the folder `pages/web-ui/lineage/` (`README.md`, `sections.md`, `tests.md`), TSK-135 | 03ded68^ |
| `pages/web-ui/checks/browser-drivers.md`, `browser-drivers-0-3.md`, `browser-drivers-0-6.md` | Folded into the folder `pages/web-ui/checks/browser-drivers/` (`README.md`, `compose-and-markdown.md`, `lineage.md`); release-numbered names dropped; lessons that no longer hold (the `fakevite.sh` wrapper that is not in the repo, TSK-073's radios, a failure of an old commit) left out, the CSS clean-up proof moved to `browser-frame-checks.md`; W0 of 0.8 | 19d8baf0 |
| Pages moved into subfolders to free full folders (W0 of release 0.8; list in the librarian's report, e.g. `pages/development/web-toolchain.md` is `pages/development/web/README.md`, `pages/cli/porcelain.md` is `pages/cli/output-and-exit-codes/porcelain.md`) | Folders at 10 items; no text lost, links rewritten | 19d8baf0 |
| `pages/glossary/` | Moved to `pages/architecture/glossary/` (the root of `pages/` was at its item limit; owner: "Nest an area"), W1 of release 0.8; no text lost | 63588ca8 |
| `pages/architecture/toolchain/README.md` sections "Updating" and "Setup" | Moved to `pages/architecture/toolchain/updating.md`; the npm advisory database section of `shells.md` to `npm-advisories.md`, W1 of release 0.8 | 63588ca8 |
| `pages/security/audit/README.md` boundary table, `extending.md` "The refresh" | Moved to `pages/security/audit/boundary.md` and `refresh.md`, W1 of release 0.8 | 63588ca8 |
| `pages/web-ui/checks/browser-drivers/README.md` "Hostile names" and "Driving tricks" | Moved to `pages/web-ui/checks/browser-drivers/driving.md`, W1 of release 0.8 | 63588ca8 |
| `pages/security/audit/accepted-advisories.md` | Split into the folder `pages/security/audit/accepted-advisories/` (`README.md`, `judging.md`, `must-not-change.md`, `adding.md`), `v0.8-W2-docs-followups`; no text lost | 0a219ab9 |
| `pages/development/scripts.md` | Split into the folder `pages/development/scripts/` (`README.md`, `when-to-run.md`, `helpers.md`; `focused-tests.md` added with it), `REQ-012-7L-test-entry`; no text lost | 8d25cba5 |
| `pages/testing/helper-tools.md` | Split into the folder `pages/testing/helper-tools/` (`README.md`, `tools.md`, `probes.md`), `REQ-012-7M-code-point-writer`; no text lost | daa5b076 |
| `pages/development/wiki-pages.md`, `wiki-checks.md` | Moved into the folder `pages/development/wiki-pages/` (`README.md`, `checks.md`, `reviewing.md`; reviewing split out of `README.md`), to free `pages/development/`; `v0.8.1-docs-maintenance`; no text lost | a6e537b9 |
| `pages/testing/script-tests.md` | Split into the folder `pages/testing/script-tests/` (`README.md`, `adding.md`), `v0.8.1-docs-maintenance`; no text lost | a6e537b9 |
| `pages/web-ui/checks/browser-drivers/boundary.md` "What the start gives the browser" | Moved to `pages/web-ui/checks/browser-drivers/browser-start.md`, `REQ-012-7N-browser-check-nits`; no text lost | 5ffb5d9f^ |
| `pages/web-ui/checks/browser-drivers/screens-tour/README.md` "Seeded breaks they failed on" | Moved to `pages/web-ui/checks/browser-drivers/screens-tour/seeded-breaks.md`, `REQ-012-7N-browser-check-nits`; no text lost | 5ffb5d9f^ |
| `pages/architecture/glossary/behaviours.md` | Split into the folder `pages/architecture/glossary/behaviours/` (`README.md`, `list.md`) when adding REQ-014's behaviours (`REQ-014-W0-glossary`); no text lost | fcf929b4 |
