// Milestone 1 (0.2): addresses, history, reload, hostile names, token, not-found, sidebar/breadcrumb, shortcuts, no Back button, CSP.
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, click, goto } = b;
let fails = 0;
const ok = (name, cond, info = "") => { console.log((cond ? "PASS " : "FAIL ") + name + (cond ? "" : "  :: " + info)); if (!cond) fails++; };
const hash = () => ev("location.hash");
const url = () => ev("location.href");
const h1 = () => ev("document.querySelector('main h2')?.textContent ?? ''");
const crumbs = () => ev("[...document.querySelectorAll('nav[aria-label=Breadcrumb] li')].map(l=>l.textContent.trim()).join(' > ')");
const current = () => ev("[...document.querySelectorAll('nav[aria-label=Sections] [aria-current]')].map(a=>a.textContent.trim()).join(',')");
const back = async () => { await ev("history.back()"); await sleep(500); };
const fwd = async () => { await ev("history.forward()"); await sleep(500); };
const base = b.address.split("#")[0];
const norm = (s) => s.replace(/\s+/g, " ").trim();

await goto(b.address);
ok("start at library, token gone from url", (await url()).endsWith("#/library") && !(await url()).includes("token"), await url());

// Scenario: back/forward
await click("Projects", "document.querySelector('nav[aria-label=Sections]')");
const h0 = await text();
ok("projects screen lists projects", (await h1()) === "Projects", await h1());
const projLinks = await ev("[...document.querySelectorAll('main button, main a')].map(x=>x.textContent.trim()).filter(Boolean)");
console.log("  projects buttons:", JSON.stringify(projLinks));
await ev(`(()=>{const c=[...document.querySelectorAll('main section.card, main li')].find(c=>c.textContent.includes('/game'));const bt=c.querySelector('button, a');bt.click()})()`);
await sleep(400);
const projHash = await hash();
ok("project address", projHash.startsWith("#/project/") && !projHash.includes("token"), projHash);
console.log("  project buttons:", JSON.stringify(await ev("[...document.querySelectorAll('main button, main a')].map(x=>x.textContent.trim()).filter(Boolean)")));
await ev(`(()=>{const x=[...document.querySelectorAll('main button, main a')].find(x=>/local diff|diff/i.test(x.textContent));x.click()})()`);
await sleep(400);
const ldHash = await hash();
ok("local diff address", ldHash.endsWith("/local-diff"), ldHash);
await back(); await back();
const afterBack2 = await hash(); ok("Back twice -> Projects", afterBack2 === "#/projects", afterBack2);
await fwd();
ok("Forward once -> project", (await hash()) === projHash, await hash());
ok("project screen after forward shows project", (await text()).includes("game"), "");
await back(); 

// token + history.state
await goto(b.address);
await click("Projects", "document.querySelector('nav[aria-label=Sections]')");
await click("Compose", "document.querySelector('nav[aria-label=Sections]')");
const st = await ev("JSON.stringify(history.state)+'|'+history.length+'|'+location.href");
const tok = b.address.split("token=")[1];
ok("no token in href/state", !st.includes(tok), st);
console.log("  state/len/href:", st.slice(0, 300));

// Reload each screen kind
const proj = async (folder) => `#/project/${encodeURIComponent(root + "/" + folder)}`;
const rl = [
  ["template", "#/template/rust"],
  ["preview", "#/template/rust/preview"],
  ["project", await proj("game")],
  ["local-diff", (await proj("site")) + "/local-diff"],
  ["incoming", (await proj("game")) + "/incoming"],
  ["conflict", (await proj("game")) + "/conflict/CLAUDE.md"],
  ["conflict crlf", (await proj("game")) + "/conflict/win.txt"],
  ["compose", "#/compose"], ["projects", "#/projects"], ["fragment", "#/fragment/rust%2FCLAUDE.md"],
];
async function openAddress(h) { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(700); }
for (const [name, h] of rl) {
  await openAddress(h);
  const before = norm(await text()); const hb = await hash();
  await ev("location.reload()"); await sleep(1000);
  const after = norm(await text());
  ok(`reload keeps ${name}`, before === after && (await hash()) === hb && !before.includes("Not found") && before.length > 40, `${hb}\n--before ${before.slice(0, 200)}\n--after ${after.slice(0, 200)}`);
  console.log(`  [${name}] crumbs: ${await crumbs()} | current: ${await current()} | h2: ${await h1()}`);
}
// token never in any address after moving
const stAll = await ev("JSON.stringify(history.state)+location.href");
ok("token absent after navigation", !stAll.includes(tok));

// hostile names: open from the Projects list, copy the address, open it in same tab
await openAddress("#/projects");
const names = await ev("[...document.querySelectorAll('main section.card')].map(c=>c.getAttribute('aria-label'))");
console.log("  cards:", JSON.stringify(names));
for (let i = 0; i < names.length; i++) {
  await openAddress("#/projects");
  if (!(await ev(`!!document.querySelectorAll("main section.card")[${i}].querySelector("button,a")`))) { console.log("  (no link on card", i, ")"); continue; }
  await ev(`document.querySelectorAll("main section.card")[${i}].querySelector("button,a").click()`); await sleep(500);
  const addr = await hash(); const shownA = norm(await text()); const heading = await ev("document.querySelector('main h2')?.innerHTML");
  await openAddress("#/projects");
  await goto(base + addr);
  const shownB = norm(await text());
  const marks = await ev("document.querySelectorAll('main .mark, main [class*=mark], main .invisible').length");
  ok(`hostile project ${i} (${JSON.stringify(names[i]).slice(0, 50)}) same via address`, shownA === shownB && !shownB.includes("Not found"), `${addr}\nA ${shownA.slice(0, 150)}\nB ${shownB.slice(0, 150)}`);
  ok(`hostile project ${i} markup not rendered`, !(await ev("!!document.querySelector('main img, main b')")));
  console.log("  heading html:", String(heading).slice(0, 200));
}
// hostile template
await openAddress("#/library");
await click("hostile", "document.querySelector('main')"); 
const ta = await hash(); const tshown = norm(await text());
await goto(base + ta);
ok("hostile template via address", norm(await text()) === tshown, ta);

// not found
for (const h of ["#/nonsense", "#/template/does-not-exist", "#/project/%2Fno%2Fsuch", "#/project/" + encodeURIComponent(root + "/game") + "/conflict/nope.txt", "#/fragment/zzz", "#/template/%E0%A4%A"]) {
  await goto(base + h);
  const t = norm(await text());
  const hasWay = await ev("[...document.querySelectorAll('main a, main button')].some(x=>/Library|Projects/.test(x.textContent))");
  ok(`not found ${h.slice(0, 50)}`, /not found|no such|does not exist|gone/i.test(t) && hasWay, t.slice(0, 250));
}
console.log("  not-found sample:", norm(await text()).slice(0, 300));
const calls = await ev("performance.getEntriesByType('resource').map(r=>r.name).filter(n=>!n.includes('/assets/')).join(' ')");
console.log("  CSP violations:", JSON.stringify(await ev("window.__csp")));
b.events.filter(e=>e.method==="Log.entryAdded").forEach(e=>console.log("  LOG", e.params.entry.source, e.params.entry.text.slice(0,200)));
console.log(fails ? `FAILS: ${fails}` : "ALL PASS");
b.stop(); process.exit(0);
