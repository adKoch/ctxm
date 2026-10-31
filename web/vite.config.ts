import { realpathSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { searchForWorkspaceRoot } from "vite";
import { defineConfig } from "vitest/config";
import { contractStubMiddleware } from "./stub/middleware.ts";

const HERE = dirname(fileURLToPath(import.meta.url));
// The font files (src/lib/ui/fonts/fonts.css) are served from their packages' folders, which are links into the Nix
// store: the dev server may read those folders besides the workspace.
const FONT_PACKAGES = ["@fontsource-variable/geist", "@fontsource-variable/geist-mono"];
const fontFolders = FONT_PACKAGES.map((name) => realpathSync(join(HERE, "node_modules", name)));

// The build is static files in dist/ for the local server to serve (docs/web-ui.md). Nothing is inlined: the page's
// CSP allows scripts and styles from its own origin only, styles with the nonce (docs/api/README.md, Security).
export default defineConfig({
  plugins: [
    svelte(),
    {
      // `npm run dev` (vite) answers /api/v1 from the contract's examples, for a manual check in a browser.
      name: "ctxm-contract-stub",
      configureServer(server) {
        server.middlewares.use("/api/v1", contractStubMiddleware());
      },
    },
  ],
  base: "/",
  server: { fs: { allow: [searchForWorkspaceRoot(HERE), ...fontFolders] } },
  // node_modules is a read-only link into the Nix store; caches go to the repository's .cache/.
  cacheDir: "../.cache/web/vite",
  build: {
    outDir: "dist",
    emptyOutDir: true,
    assetsInlineLimit: 0,
    modulePreload: { polyfill: false },
    sourcemap: false,
  },
  // Tests mount components in happy-dom, so Svelte must resolve to its browser build, not the server one.
  resolve: process.env.VITEST ? { conditions: ["browser"] } : {},
  test: {
    environment: "happy-dom",
    include: ["tests/**/*.test.ts"],
  },
});
