// rc.7 (TSK-149): outline with repeated branches, folds per place, filter, underline on hover/focus, both themes.
// Library: r06m1 + rc3 + rc4 + rc7 setups. Usage: node r06rc7-outline.mjs <root> <ctxm> <shots>
import { writeFileSync, mkdirSync } from "node:fs";
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
mkdirSync(shots, { recursive: true });
const b = await start(root, ctxm);
const { ev, goto, size, scheme, page, key } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const J = JSON.stringify;
const OUT = `[aria-label="library outline"]`;
const lines = () => ev(`[...document.querySelectorAll('${OUT} li')].map(li=>{const l=li.querySelector(':scope>.line');const n=l.querySelector('button:not(.toggle), .name');const t=li.querySelector(':scope>.line button.toggle');return {name:n&&n.textContent.trim(),depth:(()=>{let d=0,e=li;while(e=e.parentElement.closest('li'))d++;return d})(),text:l.innerText.replace(/\\s+/g,' ').trim(),ctl:t&&t.getAttribute('aria-controls'),exp:t&&t.getAttribute('aria-expanded'),vis:n&&n.getClientRects().length>0}})`);
const open = async (sch) => { await scheme(sch); await size(1280, 900); await goto(b.address); await ev(`location.hash='#/library'`); await sleep(700);
  await ev(`[...document.querySelectorAll('[aria-label="Show the templates as"] button')].find(x=>x.textContent.trim()==='Outline').click()`); await sleep(400); };
const mouse = (type, x, y) => page("Input.dispatchMouseEvent", { type, x, y, button: "none" });
const ul = (sel) => ev(`getComputedStyle(${sel}).textDecorationLine`);
try {
  await open("light");
  let L = await lines();
  console.log(L.map(l => "  ".repeat(l.depth + 1) + l.text).join("\n"));
  ok("no 'also under' / 'also at the top' anywhere", !(await ev(`/also (under|at the top)/i.test(document.querySelector('${OUT}').innerText)`)));
  const kids = L.filter(l => l.name === "kid");
  ok("kid appears at both places of both, alike", kids.length === 2 && kids[0].text === kids[1].text, J(kids));
  const both = L.filter(l => l.name === "both");
  ok("both appears twice (under agents-base and agents-metawork)", both.length === 2);
  const ids = L.map(l => l.ctl).filter(Boolean);
  ok("every toggle names a unique list id that exists", new Set(ids).size === ids.length, "");
  const exist = await ev(`[...document.querySelectorAll('${OUT} button.toggle')].every(t=>document.getElementById(t.getAttribute('aria-controls')))`);
  ok("each aria-controls id exists in the page", exist);
  // fold one place of both
  const idx = await ev(`[...document.querySelectorAll('${OUT} button.toggle[aria-label="templates under both"]')].length`);
  ok("two toggles for both", idx === 2, idx);
  await ev(`document.querySelectorAll('${OUT} button.toggle[aria-label="templates under both"]')[0].click()`); await sleep(200);
  L = await lines();
  const kv = L.filter(l => l.name === "kid").map(l => l.vis);
  const ex = await ev(`[...document.querySelectorAll('${OUT} button.toggle[aria-label="templates under both"]')].map(t=>t.getAttribute('aria-expanded'))`);
  ok("fold first place: only one kid visible, toggles false/true", kv.filter(Boolean).length === 1 && J(ex) === J(["false", "true"]), J([kv, ex]));
  await ev(`document.querySelectorAll('${OUT} button.toggle[aria-label="templates under both"]')[0].click()`); await sleep(200);
  // loops
  L = await lines();
  console.log("  loop lines:", J(L.filter(l => /loop/.test(l.name || "")).map(l => [l.depth, l.text])));
  ok("loops end and carry a problem; link-in templates show", L.length < 200 && L.some(l => l.name === "loop-a" && /problem/.test(l.text)) && L.some(l => l.name === "loop-in-1") && L.some(l => l.name === "loop-in-2"));
  ok("fork pill kept on codefork", L.some(l => l.name === "codefork" && /forked/.test(l.text)));
  // filter
  await ev(`(()=>{const f=document.querySelector('[role=search] input');f.value='kid';f.dispatchEvent(new Event('input',{bubbles:true}))})()`); await sleep(300);
  L = await lines(); console.log(L.map(l => "  ".repeat(l.depth + 1) + l.text).join("\n"));
  const fk = L.filter(l => l.name === "kid");
  ok("filter 'kid': kid at both places with its path", fk.length === 2 && L.filter(l => l.name === "both").length === 2 && L.some(l => l.name === "agents-base") && L.some(l => l.name === "agents-metawork"), J(L.map(l => l.name)));
  await ev(`(()=>{const f=document.querySelector('[role=search] input');f.value='';f.dispatchEvent(new Event('input',{bubbles:true}))})()`); await sleep(300);
  // underline
  for (const sch of ["light", "dark"]) {
    await open(sch);
    const sel = `[...document.querySelectorAll('${OUT} .line button:not(.toggle)')].find(x=>x.textContent.trim()==='coding')`;
    ok(`${sch}: name not underlined at rest`, (await ul(sel)) === "none", await ul(sel));
    const r = await ev(`(()=>{const e=${sel};e.scrollIntoView({block:'center'});const q=e.getBoundingClientRect();return {x:q.left+q.width/2,y:q.top+q.height/2}})()`);
    await mouse("mouseMoved", r.x, r.y); await sleep(200);
    ok(`${sch}: underlined under the pointer`, /underline/.test(await ul(sel)), await ul(sel));
    await mouse("mouseMoved", 5, 5); await sleep(200);
    ok(`${sch}: not underlined after the pointer leaves`, (await ul(sel)) === "none");
    await ev(`${sel}.focus()`); await sleep(100);
    ok(`${sch}: underlined with focus`, /underline/.test(await ul(sel)), await ul(sel));
    const nm = await ev(`${sel}.textContent.trim()`);
    await key("Enter", "Enter", 13, { text: "\r" }); await sleep(500);
    ok(`${sch}: Enter opens the page`, (await ev(`location.hash`)).includes(nm), await ev(`location.hash`));
    await open(sch);
    await ev(`${sel}.click()`); await sleep(500);
    ok(`${sch}: click opens the page`, (await ev(`location.hash`)).includes("coding"));
    await open(sch);
    const shot = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(`${shots}/rc7-${sch}.png`, Buffer.from(shot.data, "base64"));
    const unl = await ev(`[...document.querySelectorAll('${OUT} .line button:not(.toggle)')].filter(x=>getComputedStyle(x).textDecorationLine!=='none').length`);
    ok(`${sch}: no name underlined at rest anywhere`, unl === 0, unl);
  }
} catch (e) { console.log("ERR", e.stack); fails++; } finally { b.stop(); }
console.log(fails ? `${fails} FAILED` : "ALL PASS"); process.exit(fails ? 1 : 0);
