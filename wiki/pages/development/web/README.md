---
covers: [flake.nix, nix/**, web/package.json, web/package-lock.json, web/tsconfig.json, web/biome.json, web/vite.config.ts, scripts/lib/web.sh]
reviewed: 2026-11-27
---
# The web toolchain

Set up in TSK-019 (ADR-002: the flake's Node toolchain). Commands: `docs/web-ui.md`, `docs/scripts.md`.

## Where the tools come from
- From nixpkgs: `nodejs` (24) and `biome` (lint and format, one binary, no npm package).
- From npm, pinned by `web/package-lock.json`: Svelte, CodeMirror (`@codemirror/state`, `@codemirror/view`), Vite,
  `@sveltejs/vite-plugin-svelte`, TypeScript, `svelte-check`, Vitest, happy-dom, `yaml` (the stub reads the
  contract), `@types/node`. The owner accepted this set (ADR-012 decision 3, 2026-10-12; TSK-019 Log).
  TSK-020 added the merge view: `@codemirror/merge` (runtime) with `@codemirror/language`, `@codemirror/streamparser`,
  `@lezer/common`, `@lezer/highlight` and `@lezer/lr` (MIT, no install scripts), accepted by its reviewer (TSK-020 Log;
  not an owner decision: first-party CodeMirror, no new maintainer). TSK-049 added `@codemirror/commands` (runtime,
  MIT, the merge view's undo history; its dependencies were in the lock already). TSK-068 added
  `@fontsource-variable/geist` and `@fontsource-variable/geist-mono` (runtime, OFL-1.1, font files only, no
  dependencies, no install scripts; ADR-018). TSK-071 added `markdown-it` (runtime, MIT; ADR-018) with
  `entities` (BSD-2-Clause), `linkify-it`, `mdurl`, `punycode.js`, `uc.micro` (MIT) and `argparse` (Python-2.0,
  used only by markdown-it's command line, never bundled), and `@types/markdown-it` (dev). TSK-146 added `d3-force`
  3.0.0 (runtime, ISC, exact version; ADR-021) with `d3-dispatch`, `d3-quadtree`, `d3-timer` (ISC), no install
  scripts; its types are a local declaration (`../../web-ui/lineage/network.md`), not `@types/d3-force`.
- `nix/product.nix` builds them with `pkgs.importNpmLock.buildNodeModules`: one Nix fetch per lock entry, checked by its
  `integrity`, then an offline `npm install` in the build sandbox. Every platform's optional binaries in the lock are
  fetched too (rolldown, lightningcss); only the host's are installed.
- The shell exports `CTXM_WEB_NODE_MODULES` (the store copy) and `CTXM_WEB_LOCK_SHA256` (the lock it came from).
  `scripts/lib/web.sh` links each entry of the store copy into a real `web/node_modules/` folder, and stops when the
  lock's hash differs (a shell entered before the lock changed).
- The release build (`nix build`) builds `web/dist/` from the same store copy in the sandbox (`webDist`,
  `../packaging/README.md`); `scripts/build.sh` stays the way for development.

## npm conventions
- No `npm install` in `web/`; change the lock with `npm install --package-lock-only` (`docs/web-ui.md`). A
  `web/node_modules/` entry that is not a link into the store makes the scripts stop.
- Prefer a package from nixpkgs for a tool that needs no Node API (Biome); runtime code takes npm packages only for
  what the bundle ships (Svelte, CodeMirror).
- A new tool's binary is `web/node_modules/.bin/<tool>`; scripts call it through `web_tool` in `scripts/lib/web.sh`.

## Gotchas met
The read-only store, files the flake cannot see, `import.meta.url` under Vite, Svelte in Vitest, `.ts` imports,
invisible characters in source, TypeScript 7: `gotchas.md`.

Lint and format of the scripts' own files (`.mjs`, stand-ins, shell): `script-checks.md`.


## Reviewing the lock (ADR-012)
Node is not on the host: run `nix develop -c node <script> <abs path of web/package-lock.json>`. One pass over its
`packages` gives the count, `dev` and `optional` counts, a `license` tally, `hasInstallScript` entries, the `resolved`
hosts (only `registry.npmjs.org` expected) and entries without `integrity` (none expected). The non-dev entries are
what the bundle can ship. Look at `web/dist/index.html` after `scripts/check.sh` for the nonce placeholder and
same-origin `/assets/` URLs.

## Pages here
| Item | What it covers |
|---|---|
| `script-checks.md` | Lint, format and type check of `scripts/` itself: Biome, `tsc`, the stand-ins |
| `gotchas.md` | What the web toolchain ran into: read-only store, Vite and Vitest traps, invisible characters |
