// rc.3 TSK-136: a template both forked and linked: the link has no pill, each forked source has its pill and commit.
// Usage: node r06rc3-forklink.mjs <root made by r06m1-setup.sh plus a "forklink" template> <ctxm>
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, goto } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
try {
  await goto(b.address);
  for (const h of ["#/library", "#/template/forklink"]) {
    await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(600);
    await ev(`document.querySelectorAll('main button.toggle[aria-expanded=false]').forEach(x=>x.click())`); await sleep(300);
    const scope = h === "#/library"
      ? `[...document.querySelectorAll('main section.card')].find(c=>c.innerText.trim().startsWith('forklink'))`
      : `document.querySelector('main')`;
    const li = await ev(`[...${scope}.querySelectorAll('ul.lineage li')].map(l=>[l.innerText.replace(/\\s+/g,' '),[...l.querySelectorAll('[class*=badge]')].map(x=>x.textContent.trim())])`);
    console.log(" ", h, JSON.stringify(li));
    const meta = li.find(([t]) => /agents-metawork/.test(t) && !/forked/.test(t));
    ok(h + " linked metawork has no pill", !!meta && meta[1].length === 0, JSON.stringify(li));
    ok(h + " both forked sources have pill and commit", li.filter(([t, p]) => p.includes("forked") && /[0-9a-f]{7}/.test(t)).length === 2, JSON.stringify(li));
  }
} finally { await b.close?.(); }
process.exit(fails ? 1 : 0);
