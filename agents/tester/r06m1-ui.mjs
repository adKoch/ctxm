// Release 0.6 lineage UI (REQ-006, TSK-132/133, amended by TSK-135 in rc.2): two sections per card and page; only
// forked lines carry a pill (TSK-136).
// Usage: node r06m1-ui.mjs <root made by r06m1-setup.sh> <ctxm>
import { start, sleep, CONTRAST } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(600); };
const secs = (scope) => ev(`[...${scope}.querySelectorAll('section.lineage-section')].map(s=>{const b=s.querySelector('button.toggle');return {t:b.textContent.trim(),exp:b.getAttribute('aria-expanded'),txt:s.innerText.replace(/\\s+/g,' ')}})`);
const cardSel = (n) => `[...document.querySelectorAll('main section.card')].find(c=>c.innerText.trim().startsWith(${JSON.stringify(n)}))`;
const toggle = async (scope, i) => { await ev(`${scope}.querySelectorAll('button.toggle')[${i}].click()`); await sleep(300); };
const openAll = async () => { await ev(`document.querySelectorAll('main button.toggle[aria-expanded=false]').forEach(b=>b.click())`); await sleep(300); };
try {
  await goto(b.address);
  await open("#/library");
  const cards = await ev(`[...document.querySelectorAll('main section.card')].map(c=>c.innerText.replace(/\\s+/g,' '))`);
  for (const c of cards) console.log("  card:", c);
  const card = (n) => cards.find((c) => c.startsWith(n)) ?? "";
  const gc = cardSel("game-code");
  let s = await secs(gc);
  console.log("  game-code sections:", JSON.stringify(s));
  ok("game-code: direct open, indirect closed, in order", s.length === 2 && s[0].t === "Inherits directly from" && s[0].exp === "true" && s[1].t === "Inherits indirectly from" && s[1].exp === "false", JSON.stringify(s));
  ok("game-code: metawork shown, base not shown", /agents-metawork/.test(card("game-code")) && !/agents-base/.test(card("game-code")), card("game-code"));
  await toggle(gc, 1); s = await secs(gc);
  ok("click indirect: base via metawork shown", s[1].exp === "true" && /agents-base/.test(s[1].txt) && /via agents-metawork/i.test(s[1].txt), JSON.stringify(s));
  await toggle(gc, 1); s = await secs(gc);
  ok("click indirect again hides base", s[1].exp === "false" && !/agents-base/.test(s[1].txt), JSON.stringify(s));
  await toggle(gc, 0); s = await secs(gc);
  ok("click direct hides its list", s[0].exp === "false" && !/agents-metawork/.test(s[0].txt), JSON.stringify(s));
  await toggle(gc, 0); s = await secs(gc);
  ok("click direct again shows list", s[0].exp === "true" && /agents-metawork/.test(s[0].txt), JSON.stringify(s));
  // keyboard
  await ev(`${gc}.querySelectorAll('button.toggle')[0].focus()`);
  await b.key("Enter", "Enter", 13, { text: "\r" }); await sleep(300); s = await secs(gc);
  ok("keyboard Enter closes direct", s[0].exp === "false", JSON.stringify(s));
  await b.key(" ", "Space", 32, { text: " " }); await sleep(300); s = await secs(gc);
  ok("keyboard Space opens direct", s[0].exp === "true", JSON.stringify(s));
  await b.key("Tab", "Tab", 9); await sleep(150);
  const foc = await ev(`document.activeElement.textContent.trim()`);
  ok("Tab reaches the indirect toggle", foc === "Inherits indirectly from", foc);
  await b.key("Enter", "Enter", 13, { text: "\r" }); await sleep(300); s = await secs(gc);
  ok("keyboard opens indirect", s[1].exp === "true" && /agents-base/.test(s[1].txt), JSON.stringify(s));
  // reset on reload: indirect open, direct closed, then reload
  await toggle(gc, 0);
  s = await secs(gc);
  ok("before reload: direct closed, indirect open", s[0].exp === "false" && s[1].exp === "true", JSON.stringify(s));
  await goto(b.address); await open("#/library");
  s = await secs(cardSel("game-code"));
  ok("reload resets: direct open, indirect closed", s.length === 2 && s[0].exp === "true" && s[1].exp === "false", JSON.stringify(s));
  // other cards
  const bo = await secs(cardSel("both"));
  ok("both: agents-base once, in direct section", (card("both").match(/agents-base/g) || []).length === 1 && bo[0].t === "Inherits directly from" && /agents-base/.test(bo[0].txt), card("both") + JSON.stringify(bo));
  const sf = await secs(cardSel("forked"));
  console.log("  forked sections:", JSON.stringify(sf));
  ok("forked: only direct section, open, both sources, marked forked", sf.length === 1 && sf[0].t === "Inherits directly from" && sf[0].exp === "true" && /src-a/.test(sf[0].txt) && /src-gone/.test(sf[0].txt) && /forked/i.test(sf[0].txt), JSON.stringify(sf));
  ok("plain card: no section", (await secs(cardSel("plain"))).length === 0 && !/inherit|forked/i.test(card("plain").replace(/^plain/, "")), card("plain"));
  ok("metawork card: direct section only (no empty indirect)", (await secs(cardSel("agents-metawork"))).length === 1, card("agents-metawork"));
  ok("broken card: no section", (await secs(cardSel("broken"))).length === 0, card("broken"));
  // pills, with every section open (TSK-136: only forked lines carry one)
  await openAll();
  const pills = await ev(`[...document.querySelectorAll('main ul.lineage li')].map(li=>[li.className,[...li.querySelectorAll('[class*=badge]')].map(e=>e.textContent.trim()).join(',')])`);
  console.log("  lineage pills:", JSON.stringify(pills));
  ok("no direct or indirect pill, every forked line has its pill", pills.length > 0 && pills.every(([k, p]) => (/forked/.test(k) ? p === "forked" : p === "")), JSON.stringify(pills));
  // pages
  for (const n of ["game-code", "forked", "plain", "both", "broken", "agents-metawork"]) {
    await open("#/template/" + n);
    const t = (await text()).replace(/\s+/g, " ");
    const ps = await secs("document");
    console.log(`  page ${n}:`, JSON.stringify(ps.map((x) => [x.t, x.exp])));
    if (n === "plain" || n === "broken") ok(`${n} page: no section`, ps.length === 0 && !/inherits (directly |indirectly )?from/i.test(t), t);
    else if (n === "game-code") ok(`${n} page: direct open, indirect closed`, ps.length === 2 && ps[0].exp === "true" && ps[1].exp === "false" && !/agents-base/.test(ps[0].txt + ps[1].txt), JSON.stringify(ps));
    else ok(`${n} page: direct section only, open`, ps.length === 1 && ps[0].t === "Inherits directly from" && ps[0].exp === "true", JSON.stringify(ps));
  }
  await open("#/template/forked");
  const links = await ev(`[...document.querySelectorAll('main ul.lineage li')].map(li=>{const e=li.querySelector('button');return (e?'button:':'text:')+li.innerText.replace(/\\s+/g,' ')})`);
  console.log("  forked links:", JSON.stringify(links));
  ok("src-a is a link, src-gone plain text, each once (TSK-132/133)", links.length === 2 && links.some((l) => /^button:.*src-a/.test(l)) && links.some((l) => /^text:.*src-gone/.test(l)) && links.every((l) => /forked/i.test(l)), JSON.stringify(links));
  await open("#/template/game-code");
  await toggle("document.querySelector('main')", 1);
  await ev(`[...document.querySelectorAll('main ul.lineage button')].find(a=>a.textContent.trim()==='agents-base').click()`); await sleep(600);
  ok("page: opened indirect name opens its page", (await ev("location.hash")) === "#/template/agents-base", await ev("location.hash"));
  await open("#/template/game-code");
  await toggle("document.querySelector('main')", 1);
  await goto(b.address); await open("#/template/game-code");
  s = await secs("document");
  ok("page reload: direct open, indirect closed again", s.length === 2 && s[0].exp === "true" && s[1].exp === "false", JSON.stringify(s));
  // themes, with every section open
  for (const th of ["light", "dark"]) {
    await b.scheme(th); await open("#/library"); await openAll();
    const bad = await ev(CONTRAST);
    ok(`library contrast ${th} (sections open)`, bad.length === 0, JSON.stringify(bad));
    const k = await ev(`(()=>{const m={};document.querySelectorAll('main section.card [class*=badge]').forEach(e=>{m[e.textContent.trim()]=getComputedStyle(e).backgroundColor});return m})()`);
    console.log(`  ${th} badges:`, JSON.stringify(k));
    await open("#/template/game-code"); await openAll();
    const bad3 = await ev(CONTRAST); ok(`game-code page contrast ${th}`, bad3.length === 0, JSON.stringify(bad3));
    await open("#/template/forked"); const bad2 = await ev(CONTRAST); ok(`forked page contrast ${th}`, bad2.length === 0, JSON.stringify(bad2));
    // the toggle itself: visible focus ring, text readable (contrast covers text)
    await open("#/library"); await ev(`${cardSel("game-code")}.querySelector('button.toggle').focus()`);
    const ring = await ev(`getComputedStyle(document.activeElement).outlineStyle+' '+getComputedStyle(document.activeElement).outlineWidth`);
    ok(`toggle focus ring visible ${th}`, !/^none/.test(ring) && !/ 0px$/.test(ring), ring);
  }
  await b.size(390, 800, true);
  for (const h of ["#/library", "#/template/game-code"]) {
    await open(h); await openAll();
    ok(`phone width ${h}: no horizontal overflow`, await ev("document.documentElement.scrollWidth<=window.innerWidth"), await ev("document.documentElement.scrollWidth"));
    const small = await ev(`[...document.querySelectorAll('main button.toggle')].filter(e=>e.getBoundingClientRect().height<28).length`);
    ok(`phone width ${h}: toggles at least 28px tall`, small === 0, String(small));
  }
  ok("no CSP violations", (await ev("window.__csp")).length === 0, JSON.stringify(await ev("window.__csp")));
} finally { b.stop(); }
console.log(fails ? `${fails} FAILED` : "ALL PASS"); process.exit(fails ? 1 : 0);
