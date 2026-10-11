# Golden vector failure wording (TSK-009 review, 2026-10-11)

- Switching a test type from `String` to `Vec<u8>` silently changes its derived `Debug`: a `Vec<u8>` prints as a
  decimal list (`Merged([111, 110, 101, 13, 10])`), not as text. A failure message built with `{:?}` on such a type
  is no longer readable. Check it by breaking one text case on purpose, not only a binary one.
- Cheap way to see real failure reports without touching the reviewed worktree: clone the branch into
  `agents/reviewer/tmp-task/clone` (`git -c core.autocrlf=true clone --no-local -b <branch> <worktree> clone` also
  proves `.gitattributes` keeps CRLF and binary bytes: `git ls-files --eol tests/vectors`), break expected files there,
  and run `nix develop <worktree> --command env CARGO_TARGET_DIR=<worktree>/target cargo test --offline -q -p ctxm-core --test vectors`
  (about a minute).
