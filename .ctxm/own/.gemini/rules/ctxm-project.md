---
paths:
  - "crates/**/*.rs"
  - "web/src/**/*.ts"
  - "web/src/**/*.svelte"
  - "tests/**"
  - "scripts/**/*.sh"
---
# ctxm project rules
On top of `.claude/rules/clean-code.md` and the language rules. Owner rules carried over from before the templates.

1. The core (model, format handlers, rendering, merging, history) never knows the adapters (filesystem, git, HTTP,
   terminal, web UI); the wiki's architecture pages name them.
2. A change to a merge or format handler comes with golden vectors in `tests/vectors/<format>/`: inputs, operation
   and `merge-type`, then `expected` or `expected-conflict`. The harness and the operation list
   (`tests/vectors/README.md`) change with a new operation.
3. Rust unit tests always live in a child module in its own file (`mod tests;` → `<module>/tests.rs`), never inline.
4. Other agents run on the same host at the same time: stop only processes you started, by their PID or handle, never
   by name (`pkill`, `killall`), and clean them up before you finish.
5. The glossary is `wiki/pages/architecture/glossary/`; it names the concepts code and docs use.
