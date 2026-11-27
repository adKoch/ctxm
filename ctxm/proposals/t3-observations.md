# t3-observations
Proposed by: release-tester, task `v0.8-T-3` (2026-11-27; observations, not defects; placed by main).

1. The `unapply` refusal lists `team` even when the own part only tests `team is defined` (the unfilled list is a superset).
2. `--yes <very long text>` is echoed whole in the refusal (a 100 KB line for `template release`, and for `apply`); escaped, but versions are cut at 64 characters.
3. A release that fails on a held lock leaves unreferenced tag objects (`git fsck --strict` shows `dangling tag` notices).
4. `library status` with 3000 loose tags and 100 templates takes 5 s on the debug build, 1 s after `pack-refs` (joins `tags-single-pass`).
5. `apply coding` onto a project already holding coding@2.0 through game plans `unchanged` (two versions side by side is milestone 4).
