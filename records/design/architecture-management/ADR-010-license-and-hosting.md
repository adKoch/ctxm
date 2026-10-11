---
id: ADR-010
title: Apache-2.0 license; the repository is hosted privately on GitHub as adKoch/ctxm
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
TSK-001's worker set `license = "MIT"` in `Cargo.toml` as an assumption, left open with the owner. The repository was
local only (ADR-001 had no remote).

## Decision
1. **License: Apache-2.0.** `Cargo.toml` (`[workspace.package] license = "Apache-2.0"`) and a `LICENSE` file with the
   unmodified Apache License 2.0 text. Changed by TSK-002, whose scope includes both.
2. **Remote:** a private GitHub repository `adKoch/ctxm` (`origin`), `main` pushed. Task branches stay local unless
   the owner asks otherwise.

## Consequences
- Apache-2.0 gives an explicit patent grant; compatible with the approved crates' MIT/Apache licenses.

## Owner's words
- "let's make it apache and also let's create a private repo for ctxm in account configured for gh use" (2026-10-11)
