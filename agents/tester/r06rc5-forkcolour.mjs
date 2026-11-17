// rc.5 TSK-144: computed fork colours in the graph vs the forked pill; link colour neutral; contrast >= 3:1 against the graph box background.
// Usage: node r06rc5-forkcolour.mjs <root> <ctxm>
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, goto, size, scheme } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const lum = (s) => { const m = s.match(/[\d.]+/g).map(Number).slice(0, 3).map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * m[0] + 0.7152 * m[1] + 0.0722 * m[2]; };
const ratio = (a, c) => { const x = lum(a), y = lum(c); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
try {
  for (const sch of ["light", "dark"]) for (const w of [1280, 2560]) {
    await goto(b.address); await scheme(sch); await size(w, 900);
    await ev(`location.hash='#/library'`); await sleep(700);
    const pill = await ev(`(()=>{const e=[...document.querySelectorAll('ul.lineage li *')].find(x=>x.textContent.trim()==='forked'&&x.children.length===0);if(!e)return null;return {color:getComputedStyle(e).color}})()`);
    await ev(`[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Graph').click()`); await sleep(700);
    const g = await ev(`(()=>{const cs=(e)=>getComputedStyle(e);const f=document.querySelector('svg.graph g.edge-fork path');const l=document.querySelector('svg.graph g.edge-link path');const t=document.querySelector('svg.graph g.edge-fork text');const ms=[...document.querySelectorAll('svg.graph marker')].map(m=>{const p=m.querySelector('path,polygon');return {id:m.id,fill:cs(p).fill,stroke:cs(p).stroke}});let bgEl=document.querySelector('svg.graph');let bg='rgba(0, 0, 0, 0)';while(bgEl&&bg==='rgba(0, 0, 0, 0)'){bg=cs(bgEl).backgroundColor;bgEl=bgEl.parentElement}return {fork:f&&cs(f).stroke,link:l&&cs(l).stroke,label:t&&cs(t).fill,ms,bg,mk:f&&f.getAttribute('marker-end')}})()`);
    console.log(" ", sch, w, JSON.stringify({ pill, g }));
    ok(`${sch} ${w} fork line = pill colour`, pill && g.fork === pill.color, g.fork + " vs " + JSON.stringify(pill));
    ok(`${sch} ${w} fork label = pill colour`, pill && g.label === pill.color, g.label);
    ok(`${sch} ${w} link line differs from fork`, g.link !== g.fork);
    console.log("   contrast fork/bg", ratio(g.fork, g.bg).toFixed(2), "link/bg", ratio(g.link, g.bg).toFixed(2));
    ok(`${sch} ${w} fork contrast >= 3`, ratio(g.fork, g.bg) >= 3);
  }
} finally { b.stop(); }
process.exit(fails ? 1 : 0);
