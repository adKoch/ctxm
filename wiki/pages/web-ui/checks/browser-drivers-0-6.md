---
covers: [agents/tester/r06m1-*, agents/tester/r06rc3-*, agents/tester/r06rc4-*, agents/tester/r06rc5-*, agents/tester/r06rc6-*, agents/tester/r06rc7-*, agents/tester/m1-lib.mjs]
reviewed: 2026-11-17
---
# Browser drivers: release 0.6 lessons

What the milestone 1 test of release 0.6 (lineage, REQ-006) taught; the drivers are in `browser-drivers.md`.

- The API is under `/api/v1` and needs `Authorization: Bearer <token>`, the token from the `#token=` fragment of the
  printed address; a raw fetch to `/templates` answers "not found".
- Lineage names in the UI are buttons (`ul.lineage button`), not anchors.
- A Chrome `--user-data-dir` under a long path (a worktree's `ctxm/tmp/<task-name>/`) hung `m1-lib.mjs` at startup; a short one
  from `mktemp` under `/tmp` worked (cause unconfirmed, perhaps the socket path length).
- Release 0.6 rc.2 (TSK-135): `node` is not on the host path; run drivers as `nix develop -c node <script>`. The
  lineage sections are `section.lineage-section` with a `button.toggle` (`aria-expanded`) each; keyboard checks work
  with `b.key("Enter", "Enter", 13, { text: "\r" })` and `b.key(" ", "Space", 32, { text: " " })` after `focus()`.
  A card with the indirect section closed lists only its title, so open every toggle before colour and contrast checks.
- TSK-136: only forked lines carry a pill; `r06m1-ui.mjs` checks each `ul.lineage li`'s badges against its
  `ancestor-<kind>` class (none for direct or indirect, "forked" for forked). The card header's `copy` badge is outside
  `ul.lineage`, so it does not count.
- rc.3: `r06rc3-setup.sh <root>` adds to a library made by `r06m1-setup.sh` a template `forklink` forked from two
  sources and linking `agents-metawork`; `r06rc3-forklink.mjs <root> <ctxm>` checks on the library card and the template
  page that the link has no pill and each forked source has its pill and a commit.
- rc.4 (DEF-006, TSK-140): `r06rc4-setup.sh <root>` adds chains, a diamond, a dangling link and a loop;
  `r06rc4-wide.mjs <root> <ctxm> <shots>` prints, per width (390, 1280, 1600, 1920, 2560) and view (List, Graph), the
  gap from the filter field to the List/Graph switch and to the sort, and whether the page scrolls sideways. Fixed:
  16 px to the switch at every wide width; at 390 px the gaps are negative (the controls wrapped under the field).
  The short `--user-data-dir` above: run it with `TMPDIR=$(mktemp -d /tmp/<name>-XXXX)` inside
  `nix develop -c bash -c '…'` (`m1-lib.mjs` takes the profile from `os.tmpdir()`), then `pgrep -f` that folder.
- rc.4 round 2 (TSK-141, TSK-142): at 1280 px the graph scrolls inside its own box (the page does not), so the fork
  lines of `forklink` are off screen; `r06rc4-scrolled.mjs <root> <ctxm> <shots>` shoots the box scrolled to the right
  end, light and dark. `r06rc4-ui.mjs` also fails when a line's path enters a box that is not its end. The setup
  scripts are run as `bash <script>` (the files are not executable).
- rc.6 (REQ-008): `r06rc6-views.mjs <root> <ctxm> <shots>` (library from the three setups above; makes `<shots>`) checks
  the four views, the outline's cases, the network's reload, reduced motion, drag and keyboard, filter and sort across
  views, both legends, the CSP and d3-force in the bundle. The network has 20 boxes there (18 templates and the
  missing `no-such-template`, `src-gone`); wait about 2 s after choosing Network for its opening animation. The
  older drivers (`r06rc4-*`) do not create their `<shots>` folder. `favicon.ico` answers 404 (not a CSP matter).
- rc.7 (TSK-149): `r06rc7-setup.sh <root>` (after the three setups) adds `kid` (links both, so it sits in two places) and
  `loop-in-1`, `loop-in-2` (both link `loop-a`); `r06rc7-outline.mjs <root> <ctxm> <shots>` checks the outline's repeated
  branches, folds per place, the filter, and that names are underlined only on hover or focus, in both themes. Its
  legend-width check also fails on 8d2d7a9 (before TSK-149), so that failure is not from this release.
