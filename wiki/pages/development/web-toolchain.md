---
covers: [flake.nix, web/package.json, web/package-lock.json, web/tsconfig.json, web/biome.json, web/vite.config.ts, scripts/lib/web.sh]
reviewed: 2026-10-13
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
  MIT, the merge view's undo history; its dependencies were in the lock already).
- `flake.nix` builds them with `pkgs.importNpmLock.buildNodeModules`: one Nix fetch per lock entry, checked by its
  `integrity`, then an offline `npm install` in the build sandbox. Every platform's optional binaries in the lock are
  fetched too (rolldown, lightningcss); only the host's are installed.
- The shell exports `CTXM_WEB_NODE_MODULES` (the store copy) and `CTXM_WEB_LOCK_SHA256` (the lock it came from).
  `scripts/lib/web.sh` links each entry of the store copy into a real `web/node_modules/` folder, and stops when the
  lock's hash differs (a shell entered before the lock changed).
- The release build (`nix build`) builds `web/dist/` from the same store copy in the sandbox (`webDist`,
  `packaging.md`); `scripts/build.sh` stays the way for development.

## npm conventions
- No `npm install` in `web/`; change the lock with `npm install --package-lock-only` (`docs/web-ui.md`). A
  `web/node_modules/` entry that is not a link into the store makes the scripts stop.
- Prefer a package from nixpkgs for a tool that needs no Node API (Biome); runtime code takes npm packages only for
  what the bundle ships (Svelte, CodeMirror).
- A new tool's binary is `web/node_modules/.bin/<tool>`; scripts call it through `web_tool` in `scripts/lib/web.sh`.

## Gotchas met
- **Read-only store:** Vite writes its bundled config to `node_modules/.vite-temp`, so `web/node_modules/` must be a
  real folder of links, not one link to the store. Caches go to `.cache/web/vite` (`cacheDir`).
- **Flake sees tracked files only:** a new `web/package.json` or lock must be `git add`ed before `nix develop` can
  read it; changes to tracked files are seen without staging.
- **`new URL("x", import.meta.url)`** is rewritten by Vite into an asset URL, also under Vitest, and `readFileSync`
  then refuses it. Resolve paths with `fileURLToPath(import.meta.url)` and `node:path`.
- **Svelte in Vitest** needs `resolve.conditions: ["browser"]`, or `mount` fails with
  `lifecycle_function_unavailable` (the server build is picked).
- **Native config loading:** import TypeScript files from `vite.config.ts` with their `.ts` extension
  (`allowImportingTsExtensions`); Vite 8 warns otherwise.
- **Invisible characters in source:** text written with `‮`-style escapes in a heredoc or an editing tool can
  arrive as the raw character (U+2028 then breaks a regular expression literal). Build such strings with
  `String.fromCodePoint` and character classes from numeric ranges, as `src/lib/visible.ts` does; check with
  `grep -nP '[^\x00-\x7F]'`.
- **TypeScript 7** (the native port) has no API `svelte-check` can use; stay on 6.x until `svelte-check` supports it.

## Reviewing the lock (ADR-012)
Node is not on the host: run `nix develop -c node <script> <abs path of web/package-lock.json>`. One pass over its
`packages` gives the count, `dev` and `optional` counts, a `license` tally, `hasInstallScript` entries, the `resolved`
hosts (only `registry.npmjs.org` expected) and entries without `integrity` (none expected). The non-dev entries are
what the bundle can ship. Look at `web/dist/index.html` after `scripts/check.sh` for the nonce placeholder and
same-origin `/assets/` URLs.
