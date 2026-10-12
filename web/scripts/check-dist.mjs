// Checks the built page against the server's CSP (docs/api/README.md, Security): no inline script or style, nothing
// loaded from another origin, no data: URL, no network call besides the API client's, and the nonce meta element the
// server fills. Run by scripts/build.sh. Usage: node scripts/check-dist.mjs <dist folder>

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const NONCE_META = /<meta name="ctxm-csp-nonce" content="__CTXM_CSP_NONCE__"\s*\/?>/;

const dist = process.argv[2] ?? "dist";
const html = readFileSync(join(dist, "index.html"), "utf8");
const problems = [...pageProblems(html), ...assetProblems(join(dist, "assets"))];
for (const problem of problems) {
  console.error(`web/dist: ${problem}`);
}
process.exitCode = problems.length === 0 ? 0 : 1;

/** @param {string} page */
function pageProblems(page) {
  const nonce = NONCE_META.test(page)
    ? []
    : ['no <meta name="ctxm-csp-nonce" content="__CTXM_CSP_NONCE__"> for the server to fill'];
  return [...scriptProblems(page), ...urlProblems(page), ...inlineStyleProblems(page), ...nonce];
}

/** @param {string} page */
function scriptProblems(page) {
  return [...page.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/gi)]
    .filter(([, attributes = "", body = ""]) => !/\bsrc=/.test(attributes) || body.trim() !== "")
    .map(([, attributes = ""]) => `inline script: <script${attributes}>`);
}

/** @param {string} page */
function urlProblems(page) {
  return [...page.matchAll(/\s(?:src|href)="([^"]*)"/gi)]
    .map(([, url = ""]) => url)
    .filter((url) => !url.startsWith("/") || url.startsWith("//"))
    .map((url) => `a URL outside the page's origin: ${url}`);
}

/** @param {string} page */
function inlineStyleProblems(page) {
  const forbidden = { "<style> element": /<style\b/i, "style attribute": /\sstyle=/i, "event handler": /\son[a-z]+=/i };
  return Object.entries(forbidden)
    .filter(([, pattern]) => pattern.test(page))
    .map(([name]) => `inline ${name}`);
}

/** @param {string} folder */
function assetProblems(folder) {
  const problems = [];
  for (const file of readdirSync(folder)) {
    const text = readFileSync(join(folder, file), "utf8");
    if (file.endsWith(".css") && /url\(\s*['"]?(data:|https?:|\/\/)/i.test(text)) {
      problems.push(`${file}: a stylesheet URL outside the page's origin`);
    }
    // The UI's only network call is the API client's fetch (src/lib/api/client.ts).
    const otherNetwork = text.match(/XMLHttpRequest|WebSocket|EventSource|sendBeacon|importScripts/);
    if (file.endsWith(".js") && otherNetwork !== null) {
      problems.push(`${file}: a network API besides the API client's fetch: ${otherNetwork[0]}`);
    }
  }
  return problems;
}
