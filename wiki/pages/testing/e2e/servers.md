---
covers: [tests/e2e/src/server_sandbox.rs, tests/e2e/src/server_sandbox/**, tests/e2e/src/served_machine.rs]
reviewed: 2026-11-28
---
# Server sandboxes

The sandboxes the server tests run `ctxm serve` in.

- The local server: `server_sandbox::Served` starts `ctxm serve --port 0` and sends raw HTTP;
  `Served::start_porcelain` runs `ctxm --porcelain serve` and returns its `library` and `serving` records too
  (`cli_serve.rs`); `served_machine::ServedMachine` is two registered projects (one conflicted, one with an update
  incoming). The server's own contract tests are in `crates/server/tests/contract/` (`../../server/local-server.md`);
  probing by hand: `../probes/server-probes.md`.
