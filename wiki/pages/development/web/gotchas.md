---
covers: [flake.nix, nix/**, web/vite.config.ts, web/tsconfig.json, web/package.json, scripts/lib/web.sh]
reviewed: 2026-11-22
---
# The web toolchain: gotchas met

What setting up and using the web toolchain ran into; where the tools come from and the npm conventions:
`README.md`.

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
- **Invisible characters in source:** text written with `\u202E`-style escapes in a heredoc or an editing tool can
  arrive as the raw character (U+2028 then breaks a regular expression literal). Build such strings with
  `String.fromCodePoint` and character classes from numeric ranges, as `src/lib/visible.ts` does; check with
  `grep -nP '[^\x00-\x7F]'`.
- **TypeScript 7** (the native port) has no API `svelte-check` can use; stay on 6.x until `svelte-check` supports it.
- **Package files in the dev server:** a CSS `url("<package>/files/x.woff2")` resolves to the package's real folder
  in the Nix store, outside Vite's `server.fs.allow`: `vite build` copies it fine, but the dev server answers 403.
  `vite.config.ts` allows those folders by their `realpathSync` (TSK-068).
- **Biome's `noGlobalAssign`** flags an `{@const name = ...}` in a Svelte block when `name` is a browser global
  (TSK-086): use another name.
- **Biome and `{@attach fn}`:** Biome does not see a function used only by `{@attach}` in the markup and flags it
  unused (TSK-087); `bind:this` and an `$effect` work instead, and `bind:this` sets the variable back to `null`
  (not `undefined`) once the element is gone.
