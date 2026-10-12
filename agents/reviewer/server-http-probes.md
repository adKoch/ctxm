# Probing `ctxm serve` (TSK-018 review, 2026-10-12)

- Setup without the e2e crate: `ctxm library init` on a temp `CTXM_LIBRARY`, write `local/templates/<t>/template.toml`
  and `local/fragments/...`, git commit, `apply` in a temp project with `HOME` set (registry under
  `$HOME/.local/share/ctxm/registry.toml`), change the library, `update` to get a conflict.
- Start: `env -i PATH=$PATH HOME=... CTXM_LIBRARY=... ctxm serve --port 0 &`; the first stdout line is the address
  with the token. `setsid` forks, so the `$!` PID is wrong: find the real one with `ss -ltnp | grep <port>` and
  stop it by that PID.
- The host has no python3: percent-encode a path with
  `printf %s "$p" | od -An -tx1 -v | tr -d ' \n' | sed 's/../%&/g'`.
- `curl --path-as-is` keeps `..` and `//` in the request target; `-H "Host:"` drops the Host header.
- Snapshot before and after refusals: `sha256sum` of every file of the project, library worktree and home, plus
  `git rev-parse HEAD` and `git status --porcelain` of the library.
- The guard checks Host, then Origin, then OPTIONS, then the token: a test sending OPTIONS with a foreign Origin
  passes on the Origin check and proves nothing about OPTIONS. Same for any refusal test that adds a second header.
- Release binary size (main 6.37 MB to 8.60 MB with the server and its 0.27 MB UI): `nix develop -c cargo build
  --release -p ctxm-cli` in both checkouts, about 2 minutes each.
