import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vitest/config";
import { contractStubMiddleware } from "./stub/middleware.ts";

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
