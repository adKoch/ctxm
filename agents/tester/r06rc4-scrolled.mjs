// rc.4 round 2: the graph at 1280 px scrolls inside its box; shoot it scrolled to the right end, light and dark.
// Usage: node r06rc4-scrolled.mjs <root> <ctxm> <shots dir>
import { writeFileSync } from "node:fs";
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, goto, page } = b;
const shot = async (n) => { const r = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(`${shots}/${n}.png`, Buffer.from(r.data, "base64")); };
try {
  await goto(b.address); await b.size(1280, 900); await sleep(300);
  await ev(`location.hash='/library'`); await sleep(600);
  await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='Graph').click()`); await sleep(500);
  for (const s of ["light", "dark"]) {
    await b.scheme(s); await sleep(300);
    console.log(s, JSON.stringify(await ev(`(()=>{const e=document.querySelector('svg.graph').parentElement;e.scrollLeft=e.scrollWidth;return {sw:e.scrollWidth,cw:e.clientWidth,page:document.documentElement.scrollWidth}})()`)));
    await sleep(200); await shot(`graph-1280-${s}-scrolled`);
  }
} finally { b.stop(); }
