# A mutation probe script that guards against a silent no-op (TSK-033 review)

- One function per case: `git archive <commit> crates Cargo.toml Cargo.lock tests | tar -x` into its own folder,
  one `sed -i`, then compare the mutated file with the worktree's (`git diff --no-index --quiet a b`): when they are
  equal the `sed` did not match and the case is reported "not applied" instead of a false "no test caught it".
- Own `CARGO_TARGET_DIR` per case, `cargo test -q --offline -p <crate>`, then grep the failed test names
  (`^    [a-z_:]+$` lines of the summary). Seven cases over core, project-fs and library-git took about 4 minutes
  inside `nix develop <worktree> --command bash <script>`.
- An error variant whose `Display` escapes with `escaped` can be probed by swapping to `{:?}` when the test input
  holds a quote: Debug adds outer quotes, so the test fails even for a `&str`.
