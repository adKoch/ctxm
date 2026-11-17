// rc.4: the Library's controls beside the filter at every width (DEF-006), and the whole graph at once.
// Usage: node r06rc4-wide.mjs <root> <ctxm> <shots dir>
// Per width and view it prints the gap from the filter box to the List/Graph switch and to the sort (list only), and
// whether the page scrolls sideways. A gap is small and the same at every wide width; at 390 px the controls wrap
// under the field (a negative gap).
import { writeFileSync } from "node:fs";
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, goto, page } = b;
const shot = async (name) => { const r = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(`${shots}/${name}.png`, Buffer.from(r.data, "base64")); };
const view = (name) => ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='${name}').click()`);
const gaps = () => ev(`(()=>{const f=document.querySelector('[role=search] input').getBoundingClientRect();
  const gap=(e)=>e?Math.round(e.getBoundingClientRect().left-f.right):'-';
  const sw=document.querySelector('[role=search] button[aria-pressed]');
  return {switch:gap(sw),sort:gap(document.querySelector('label.sort')),sideways:document.documentElement.scrollWidth>innerWidth}})()`);
try {
  await goto(b.address);
  for (const w of [390, 1280, 1600, 1920, 2560]) {
    await b.size(w, 900, w < 500); await sleep(300);
    await ev(`location.hash='/library'`); await sleep(600);
    for (const v of ["List", "Graph"]) {
      await view(v); await sleep(400);
      console.log("width", w, v, JSON.stringify(await gaps()));
      if (w === 1920 && v === "List") await shot("lib-1920-list");
    }
    await view("List"); await sleep(200);
  }
  await b.size(2560, 1000); await sleep(300);
  await view("Graph"); await sleep(600);
  await shot("graph-2560-light");
  await b.scheme("dark"); await sleep(300);
  await shot("graph-2560-dark");
} finally { b.stop(); }
