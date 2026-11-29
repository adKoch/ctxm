---
covers: [crates/server/**, crates/cli/src/commands/serve.rs]
reviewed: 2026-10-13
---
# Probing `ctxm serve`

From the TSK-018 review. The server itself: `../../server/local-server.md`; its guard:
`../../server/local-security/README.md`.

- **Setup without the e2e crate:** `ctxm library init` on a temporary `CTXM_LIBRARY`; write
  `local/templates/<t>/template.toml` and `local/fragments/...`; commit; `apply` in a temporary project with `HOME` set
  (the registry is `$HOME/.local/share/ctxm/registry.toml`); change the library and `update` to get a conflict.
- **Start:** `env -i PATH=$PATH HOME=... CTXM_LIBRARY=... ctxm serve --port 0 &`. The first stdout line is the address
with the token. Do not start it with `setsid` inside a budgeted run (it leaves the budget's group;
  `scripts/browser/lib/server.mjs` starts it without); if `$!` is not the server, find it with `ss -ltnp | grep <port>`
  and stop
  it by that PID (never by name).
- **curl:** `--path-as-is` keeps `..` and `./` in the request target; `-H "Host:"` drops the Host header. The host has
  no python3: percent-encode a path with
  `printf %s "$p" | od -An -tx1 -v | tr -d ' \n' | sed 's/../%&/g'`.
- **Snapshot around refusals:** `sha256sum` of every file of the project, the library worktree and the home, plus
  `git rev-parse HEAD` and `git status --porcelain` of the library; nothing may differ after a refusal.
- **One header per refusal test:** the guard checks Host, then Origin, then OPTIONS, then the token. An OPTIONS test
  with a foreign Origin passes on the Origin check and proves nothing about OPTIONS; the same holds for any test that
  adds a second wrong header.
- **Binary size:** `nix develop -c cargo build --release -p ctxm-cli` in both checkouts (about 2 minutes each); main
  6.37 MB, with the server and its 0.27 MB UI 8.60 MB.
