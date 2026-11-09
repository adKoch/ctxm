# Running scripts/check-wiki.sh on a copy of the wiki (TSK-111 review, 2026-11-09)
- REPO_ROOT comes from the script's own path (`scripts/lib/common.sh`), so copy `scripts/` and `wiki/` together into
  a temp folder and run the copy's script.
- Run it as `nix develop -c bash <copy>/scripts/check-wiki.sh` from the worktree: called directly, `ensure_devshell`
  tries to enter the flake of the copy and fails (it asks to `git add` the copied flake.nix).
- To probe the summary rule alone, extract `opens_with_summary` with `sed -n '/^opens_with_summary/,/^}/p'` and run
  it on small sample pages; no devshell needed.
