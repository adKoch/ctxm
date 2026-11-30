# AD-F2 r3 nits
Proposed by: inspector, task `AD-REQ-009-F2-library-check-tidy` r3 (0 blocking).

In the library's `docs/draft-showing-a-library-change.md`:
- `:20` "Step 6 runs `ctxm draft add`" is stale (now step 7)
- `:62` the `git add -A` line has no `-c core.hooksPath=/dev/null` (a `post-index-change` hook in the store would run)
- `:44-45, 55-57, 84` placeholders unquoted in `rm -rf` and `mkdir` lines
- `:29-31` `<context-manager>` not among the placeholders; `env` not in the toolchain list
- `:49-53` step 2 does not look at a lower `.git` pointer file or `.git/objects/info/alternates`
- Docs (context-manager `docs/cli.md`): whether the `library:` note shows the path as given or resolved through links
