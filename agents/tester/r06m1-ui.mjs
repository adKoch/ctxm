import { start, sleep, CONTRAST } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(600); };
try {
  await goto(b.address);
  await open("#/library");
  const cards = await ev(`[...document.querySelectorAll('main section.card')].map(c=>c.innerText.replace(/\\s+/g,' '))`);
  for (const c of cards) console.log("  card:", c);
  const card = (n) => cards.find((c) => c.startsWith(n)) ?? "";
  ok("game-code card: metawork direct, base indirect via", /agents-metawork/.test(card("game-code")) && /agents-base/.test(card("game-code")) && /via agents-metawork/i.test(card("game-code")), card("game-code"));
  ok("both: agents-base once", (card("both").match(/agents-base/g) || []).length === 1, card("both"));
  ok("forked lists two sources", /src-a/.test(card("forked")) && /src-gone/.test(card("forked")), card("forked"));
  ok("plain has no inherits section", !/inherit|direct|forked|indirect/i.test(card("plain").replace(/^plain/, "")), card("plain"));
  const kinds = await ev(`(()=>{const m={};document.querySelectorAll('main section.card [class*=badge]').forEach(e=>{const t=e.textContent.trim();m[t]=getComputedStyle(e).backgroundColor});return m})()`);
  console.log("  kind badges:", JSON.stringify(kinds));
  const vals = ["direct","indirect","forked"].map((k)=>kinds[k]);
  ok("three kinds distinct colours", new Set(vals).size === vals.length, JSON.stringify(kinds));
  for (const n of ["game-code", "forked", "plain", "both", "broken"]) {
    await open("#/template/" + n);
    const t = (await text()).replace(/\s+/g, " ");
    console.log(`  page ${n}:`, t.slice(0, 400));
    if (n === "plain" || n === "broken") ok(`${n} page no section`, !/inherits from/i.test(t), t);
    else ok(`${n} page has Inherits from`, /inherits from/i.test(t), t);
  }
  await open("#/template/forked");
  const links = await ev(`[...document.querySelectorAll('main ul.lineage li')].map(li=>{const e=li.querySelector('button');return (e?'button:':'text:')+li.innerText.replace(/\\s+/g,' ')})`);
  console.log("  forked links:", JSON.stringify(links));
  ok("src-a is link, src-gone is not", links.some((l) => /^button:.*src-a/.test(l)) && links.some((l) => /^text:.*src-gone/.test(l)), JSON.stringify(links));
  await open("#/template/game-code");
  await ev(`[...document.querySelectorAll('main ul.lineage button')].find(a=>a.textContent.trim()==='agents-base').click()`); await sleep(600);
  ok("click indirect opens its page", (await ev("location.hash")) === "#/template/agents-base", await ev("location.hash"));
  for (const s of ["light", "dark"]) {
    await b.scheme(s); await open("#/library"); await sleep(300);
    const bad = await ev(CONTRAST);
    ok(`library contrast ${s}`, bad.length === 0, JSON.stringify(bad));
    const k = await ev(`(()=>{const m={};document.querySelectorAll('main section.card [class*=badge]').forEach(e=>{m[e.textContent.trim()]=getComputedStyle(e).backgroundColor});return m})()`);
    console.log(`  ${s} badges:`, JSON.stringify(k));
    await open("#/template/forked"); const bad2 = await ev(CONTRAST); ok(`template contrast ${s}`, bad2.length === 0, JSON.stringify(bad2));
  }
  await b.size(390, 800, true); await open("#/library");
  ok("phone width: no horizontal overflow", await ev("document.documentElement.scrollWidth<=window.innerWidth"), await ev("document.documentElement.scrollWidth"));
  ok("no CSP violations", (await ev("window.__csp")).length === 0, JSON.stringify(await ev("window.__csp")));
} finally { b.stop(); }
console.log(fails ? `${fails} FAILED` : "ALL PASS"); process.exit(fails ? 1 : 0);
