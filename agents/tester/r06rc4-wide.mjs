// rc.4: sort control position at wide windows, and the whole graph at once. Usage: node r06rc4-wide.mjs <root> <ctxm> <shots dir>
import { writeFileSync } from "node:fs";
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, goto, page } = b;
const shot = async (name) => { const r = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(`${shots}/${name}.png`, Buffer.from(r.data, "base64")); };
try {
  await goto(b.address);
  for (const w of [1600, 1920, 2560]) {
    await b.size(w, 900); await sleep(300);
    await ev(`location.hash='/library'`); await sleep(600);
    const g = await ev(`(()=>{const s=document.querySelector('label.sort').getBoundingClientRect(),f=document.querySelector('[role=search] input').getBoundingClientRect();return Math.round(s.left-f.right)})()`);
    console.log("width", w, "gap between filter box and sort:", g);
    if (w === 1920) await shot("lib-1920-list");
  }
  await b.size(2560, 1000); await sleep(300);
  await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='Graph').click()`); await sleep(600);
  await shot("graph-2560-light");
  await b.scheme("dark"); await sleep(300);
  await shot("graph-2560-dark");
} finally { b.stop(); }
