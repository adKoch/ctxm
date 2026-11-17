// rc.6 (REQ-008, TSK-145..148): the Library's four views in headless Chrome against a served build.
// Library: r06m1-setup.sh + r06rc3-setup.sh + r06rc4-setup.sh. Usage: node r06rc6-views.mjs <root> <ctxm> <shots>
// Run with a short profile folder: TMPDIR=$(mktemp -d /tmp/rc6-XXXX) (wiki browser-drivers-0-6.md).
import { writeFileSync, mkdirSync } from "node:fs";
import { start, sleep, CONTRAST } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
mkdirSync(shots, { recursive: true });
const b = await start(root, ctxm);
const { ev, goto, size, scheme, page, key, events } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const J = JSON.stringify;
let curScheme = "light";
const shot = async (name) => { const r = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(`${shots}/${name}.png`, Buffer.from(r.data, "base64")); };
const reduced = (on) => page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: on ? "reduce" : "no-preference" }, { name: "prefers-color-scheme", value: curScheme }] });
const setScheme = async (s) => { curScheme = s; await scheme(s); };
const SW = `[aria-label="Show the templates as"] button`;
const switchWords = () => ev(`[...document.querySelectorAll('${SW}')].map(x=>x.textContent.trim())`);
const pressed = () => ev(`[...document.querySelectorAll('${SW}')].filter(x=>x.getAttribute('aria-pressed')==='true').map(x=>x.textContent.trim())`);
const hasSort = () => ev(`!!document.querySelector('label.sort select')`);
const view = async (w, wait = 300) => { await ev(`[...document.querySelectorAll('${SW}')].find(x=>x.textContent.trim()===${J(w)}).click()`); await sleep(wait); };
const library = async () => { await goto(b.address); await ev(`location.hash='#/library'`); await sleep(700); };
const setFilter = async (t) => { await ev(`(()=>{const f=document.querySelector('[role=search] input');f.value=${J(t)};f.dispatchEvent(new Event('input',{bubbles:true}))})()`); await sleep(300); };
const setSort = async (v) => { await ev(`(()=>{const s=document.querySelector('label.sort select');s.value=${J(v)};s.dispatchEvent(new Event('change',{bubbles:true}))})()`); await sleep(300); };
const netPos = () => ev(`Object.fromEntries([...document.querySelectorAll('svg.network foreignObject')].map(f=>[f.querySelector('.name').textContent.trim(),[+f.getAttribute('x'),+f.getAttribute('y')]]))`);
const same = (a, c) => J(Object.keys(a).sort().map(k => [k, a[k]])) === J(Object.keys(c).sort().map(k => [k, c[k]]));
const hash = () => ev(`location.hash`);
const tabs = async (n) => { for (let i = 0; i < n; i++) await key("Tab", "Tab", 9); };
const active = () => ev(`(()=>{const a=document.activeElement;return a?a.tagName+'|'+(a.getAttribute('aria-label')||a.textContent.trim().slice(0,30))+'|'+(a.closest('foreignObject')?'node':'')+'|'+getComputedStyle(a).outlineStyle+' '+getComputedStyle(a).outlineWidth:''})()`);
const enter = () => key("Enter", "Enter", 13, { text: "\r" });
const space = () => key(" ", "Space", 32, { text: " " });
const mouse = (type, x, y) => page("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: type === "mouseMoved" ? 0 : 1 });
try {
  // ---- the switch, per theme and width
  for (const sch of ["light", "dark"]) for (const w of [390, 1280]) {
    const tag = `${sch}-${w}`;
    await setScheme(sch); await size(w, 900); await library();
    ok(`${tag} switch offers the four views`, J(await switchWords()) === J(["List", "Outline", "Graph", "Network"]), J(await switchWords()));
    ok(`${tag} List chosen at first`, J(await pressed()) === J(["List"]));
    ok(`${tag} sort with List`, await hasSort());
    const geo = await ev(`(()=>{const f=document.querySelector('[role=search] input').getBoundingClientRect(),s=document.querySelector('[aria-label="Show the templates as"]').getBoundingClientRect();return {fy:f.top,fb:f.bottom,sy:s.top,sb:s.bottom,sx:s.left,sr:s.right,fr:f.right,vw:innerWidth,sw:document.documentElement.scrollWidth}})()`);
    console.log("  ", tag, J(geo));
    if (w >= 1280) ok(`${tag} switch on the filter's row`, geo.sy < geo.fb && geo.sx >= geo.fr, J(geo)); else ok(`${tag} switch wraps under at phone width, inside the page`, geo.sr <= geo.vw && geo.sw <= geo.vw, J(geo));
    for (const v of ["List", "Outline", "Graph", "Network"]) {
      await view(v, v === "Network" ? 2200 : 400);
      ok(`${tag} ${v} chosen`, J(await pressed()) === J([v]));
      ok(`${tag} sort ${["List", "Outline"].includes(v) ? "shown" : "hidden"} with ${v}`, (await hasSort()) === ["List", "Outline"].includes(v));
      ok(`${tag} ${v} page does not scroll sideways`, await ev(`document.documentElement.scrollWidth<=innerWidth`));
      const bad = await ev(CONTRAST);
      ok(`${tag} ${v} text contrast`, bad.length === 0, J(bad));
      await shot(`${tag}-${v}`);
    }
  }

  // ---- the outline
  await setScheme("light"); await size(1280, 900); await library(); await view("Outline");
  const lines = await ev(`[...document.querySelectorAll('[aria-label="library outline"] li')].map(li=>{const l=li.querySelector(':scope>.line');const name=l.querySelector('button:not(.toggle), .name');return {name:name&&name.textContent.trim(),depth:(()=>{let d=0,e=li;while(e=e.parentElement.closest('li'))d++;return d})(),text:l.innerText.replace(/\\s+/g,' ').trim()}})`);
  console.log(lines.map(l => "  " + "  ".repeat(l.depth) + l.text).join("\n"));
  const depthOf = (n, i = 0) => lines.filter(l => l.name === n)[i];
  ok("outline: chain agents-base > agents-metawork > coding > codefork", depthOf("agents-base").depth === 0 && depthOf("agents-metawork").depth === 1 && depthOf("coding").depth === 2 && depthOf("codefork").depth === 3);
  ok("outline: codefork has forked pill", /forked/.test(depthOf("codefork").text), depthOf("codefork").text);
  const both = lines.filter(l => l.name === "both");
  ok("outline (rc.7 changed): 'both' (two parents) under both alike, no 'also under'/'also at the top'", both.length === 2 && both.every(b => !/also (under|at)/.test(b.text)) && both[0].text === both[1].text, J(both));
  ok("outline: diamond bottom under both dia-left and dia-right", lines.filter(l => l.name === "dia-bottom").length === 2);
  ok("outline: missing template shown 'not in the library'", lines.some(l => l.name === "no-such-template" && /not in the library/.test(l.text)));
  ok("outline: dangling carries a problem", /problem/.test(depthOf("dangling").text), depthOf("dangling").text);
  const loopA = lines.filter(l => l.name === "loop-a"), loopB = lines.filter(l => l.name === "loop-b");
  console.log("  loop lines:", J(loopA), J(loopB));
  ok("outline (rc.7 changed): loop ends (not endless), shows with its problem", loopA.length >= 1 && loopA.length <= 3 && loopB.length >= 1 && loopB.length <= 3 && /problem/.test(loopA[0].text + loopB[0].text));
  ok("outline: everything starts unfolded", await ev(`[...document.querySelectorAll('[aria-label="library outline"] button.toggle')].every(t=>t.getAttribute('aria-expanded')==='true')`));
  const fold = (name) => ev(`document.querySelector('[aria-label="templates under ${name}"]').click()`);
  const vis = (n) => ev(`[...document.querySelectorAll('[aria-label="library outline"] li')].some(li=>{const e=li.querySelector(':scope>.line');const n=e.querySelector('button:not(.toggle), .name');return n&&n.textContent.trim()===${J(n)}&&n.getClientRects().length>0})`);
  ok("outline: codefork visible", await vis("codefork"));
  await fold("coding"); await sleep(200);
  ok("outline: fold coding hides codefork", !(await vis("codefork")));
  ok("outline: coding toggle aria-expanded=false", await ev(`document.querySelector('[aria-label="templates under coding"]').getAttribute('aria-expanded')==='false'`));
  ok("outline: other branches still shown", await vis("game-code"));
  await fold("coding"); await sleep(200);
  ok("outline: unfold shows codefork again", await vis("codefork"));
  await ev(`document.querySelector('[aria-label="templates under coding"]').focus()`);
  await space(); await sleep(200);
  ok("outline keyboard: Space folds", !(await vis("codefork")));
  await enter(); await sleep(200);
  ok("outline keyboard: Enter unfolds", await vis("codefork"));
  await ev(`document.querySelector('[aria-label="templates under coding"]').focus()`);
  await tabs(1);
  const a1 = await active(); console.log("  tab after toggle:", a1);
  ok("outline keyboard: Tab from toggle lands on a name button with a focus ring", /^BUTTON/.test(a1) && !/none/.test(a1.split("|")[3]), a1);
  const landed = await ev(`document.activeElement.textContent.trim()`);
  await enter(); await sleep(500);
  ok("outline keyboard: Enter opens that template's page", (await hash()).includes(landed), (await hash()) + " from " + landed);
  await library(); await view("Outline");
  await ev(`[...document.querySelectorAll('[aria-label="library outline"] .line button:not(.toggle)')].find(x=>x.textContent.trim()==='coding').click()`); await sleep(500);
  ok("outline: click on a name opens its page", /coding/.test(await hash()), await hash());

  // ---- the network: same every visit, reload, reduced motion, drag, keyboard
  await library(); await view("Network", 2500);
  const p1 = await netPos(); const n1 = Object.keys(p1).length;
  const names = await ev(`[...document.querySelectorAll('svg.network foreignObject .name')].map(e=>e.textContent.trim())`);
  console.log("  network nodes:", n1, J(names));
  ok("network: every template once (18 in the library + 2 missing)", n1 === names.length && new Set(names).size === names.length && n1 === 20 && names.includes("no-such-template"), J(names));
  const lineInfo = await ev(`(()=>{const cs=getComputedStyle;const l=document.querySelector('g.edge-link path'),f=document.querySelector('g.edge-fork path');return {link:l&&[cs(l).strokeDasharray,l.getAttribute('marker-end'),cs(l).stroke],fork:f&&[cs(f).strokeDasharray,f.getAttribute('marker-end'),cs(f).stroke],labels:[...document.querySelectorAll('text.fork-label')].map(t=>t.textContent.trim()),forkEdges:document.querySelectorAll('g.edge-fork').length,linkEdges:document.querySelectorAll('g.edge-link').length}})()`);
  console.log("  lines:", J(lineInfo));
  ok("network: links solid with arrowhead", lineInfo.link[0] === "none" && /network-arrow-link/.test(lineInfo.link[1]));
  ok("network: forks dashed, labelled forked", lineInfo.fork[0] !== "none" && /network-arrow-fork/.test(lineInfo.fork[1]) && lineInfo.labels.length === lineInfo.forkEdges && lineInfo.labels.every(t => t === "forked"));
  ok("network: markers exist for the lines", await ev(`!!document.getElementById('network-arrow-link')&&!!document.getElementById('network-arrow-fork')`));
  ok("network: problem and not-in-library marked", await ev(`document.querySelectorAll('svg.network .node .note').length>=1 && [...document.querySelectorAll('svg.network button.node')].some(x=>/problem/.test(x.textContent))`));
  await goto(b.address); await ev(`location.hash='#/library'`); await sleep(700); await view("Network", 2500);
  ok("network: same positions after a reload", same(p1, await netPos()));
  await view("List"); await view("Network", 2500);
  ok("network: same positions after leaving and returning", same(p1, await netPos()));
  await reduced(true); await goto(b.address); await ev(`location.hash='#/library'`); await sleep(700); await view("Network", 100);
  ok("network reduced motion: settled picture at once (100 ms), same as the animated end", same(p1, await netPos()));
  await reduced(false); await goto(b.address); await ev(`location.hash='#/library'`); await sleep(700); await view("Network", 0); await sleep(150);
  const early = await netPos();
  ok("network normal motion: picture still moving shortly after opening", !same(p1, early));
  await sleep(2200); ok("network normal motion: ends on the settled picture", same(p1, await netPos()));
  const box = await ev(`(()=>{const f=[...document.querySelectorAll('svg.network foreignObject')].find(f=>f.querySelector('.name').textContent.trim()==='coding');const r=f.getBoundingClientRect();return {x:r.left+r.width/2,y:r.top+r.height/2}})()`);
  await mouse("mouseMoved", box.x, box.y); await mouse("mousePressed", box.x, box.y);
  for (let i = 1; i <= 10; i++) { await mouse("mouseMoved", box.x + i * 8, box.y + i * 5); await sleep(30); }
  await mouse("mouseReleased", box.x + 80, box.y + 50); await sleep(1500);
  const pd = await netPos();
  const dx = pd.coding[0] - p1.coding[0], dy = pd.coding[1] - p1.coding[1];
  const moved = Object.keys(p1).filter(k => k !== "coding" && Math.hypot(pd[k][0] - p1[k][0], pd[k][1] - p1[k][1]) > 3);
  console.log("  drag: coding moved", dx, dy, "others moved:", moved.join(","));
  ok("network drag: the box follows the pointer (~80,50)", Math.abs(dx - 80) < 12 && Math.abs(dy - 50) < 12, `${dx},${dy}`);
  ok("network drag: neighbours move with it", moved.length > 0);
  ok("network drag: ending a drag does not open the page", (await hash()) === "#/library", await hash());
  await shot("drag");
  await goto(b.address); await ev(`location.hash='#/library'`); await sleep(700); await view("Network", 2500);
  ok("network drag: reload returns to the first picture", same(p1, await netPos()));
  await ev(`[...document.querySelectorAll('svg.network button.node')].find(x=>x.querySelector('.name').textContent.trim()==='plain').click()`); await sleep(500);
  ok("network: click opens template page", /plain/.test(await hash()), await hash());
  await library(); await view("Network", 2500);
  await ev(`document.querySelector('${SW}:last-child').focus()`);
  const order = []; for (let i = 0; i < 6; i++) { await tabs(1); order.push(await active()); }
  console.log("  tab order:", order.join(" ; "));
  const nodeStops = order.filter(o => o.split("|")[2] === "node");
  ok("network keyboard: Tab reaches the boxes as buttons with a focus ring", nodeStops.length >= 4 && nodeStops.every(o => !/none/.test(o.split("|")[3])), J(order));
  const nm = nodeStops.map(o => o.split("|")[1].split(/\s/)[0]);
  ok("network keyboard: Tab order is by name", J(nm) === J([...nm].sort()), J(nm));
  const foc = await ev(`document.activeElement.querySelector('.name').textContent.trim()`);
  await enter(); await sleep(500);
  ok("network keyboard: Enter opens the focused template", (await hash()).includes(foc), (await hash()) + " vs " + foc);
  await library(); await view("Network", 2500); await setFilter("dia");
  const dim = await ev(`[...document.querySelectorAll('svg.network foreignObject')].map(f=>[f.querySelector('.name').textContent.trim(),f.classList.contains('dimmed')])`);
  ok("network filter: 4 matching undimmed, the rest dimmed", dim.filter(d => !d[1]).every(d => /dia/.test(d[0])) && dim.filter(d => !d[1]).length === 4 && dim.length === 20, J(dim));
  ok("network filter: positions unchanged", same(p1, await netPos()));
  await shot("network-filter");

  // ---- filter and sort across views
  await library();
  await setFilter("dia"); await setSort("name");
  const listNames = () => ev(`[...document.querySelectorAll('ul.templates > li')].map(li=>li.innerText.split('\\n')[0].trim())`);
  console.log("  list filtered:", J(await listNames()));
  ok("list: filter narrows to 4", (await listNames()).length === 4);
  await view("Outline");
  const outNames = () => ev(`[...document.querySelectorAll('[aria-label="library outline"] li')].map(li=>{const l=li.querySelector(':scope>.line');const e=l.querySelector('button:not(.toggle), .name');return e.textContent.trim()+(li.classList.contains('path-only')?'~':'')})`);
  console.log("  outline filtered:", J(await outNames()));
  ok("outline filter: matches with paths from their base (path-only dia-top shown)", (await outNames()).includes("dia-top") && (await outNames()).includes("dia-bottom") && !(await outNames()).includes("coding"), J(await outNames()));
  ok("filter kept in outline", await ev(`document.querySelector('[role=search] input').value`) === "dia");
  ok("sort kept in outline", await ev(`document.querySelector('label.sort select').value`) === "name");
  await view("Graph"); ok("filter kept in graph (value)", await ev(`document.querySelector('[role=search] input').value`) === "dia");
  const gd = await ev(`[...document.querySelectorAll('svg.graph .dimmed')].length`); console.log("  graph dimmed elements:", gd);
  ok("graph filter dims the others", gd > 0);
  await view("Network", 2200); ok("filter kept in network (value)", await ev(`document.querySelector('[role=search] input').value`) === "dia");
  ok("network dims the others", (await ev(`document.querySelectorAll('svg.network foreignObject.dimmed').length`)) > 0);
  await view("Outline"); ok("sort still Name A-Z after Graph/Network", await ev(`document.querySelector('label.sort select').value`) === "name");
  await setFilter("");
  const roots = () => ev(`[...document.querySelectorAll('[aria-label="library outline"] > ul > li > .line')].map(l=>l.querySelector('button:not(.toggle), .name').textContent.trim())`);
  await setSort("name"); const rName = await roots();
  const inLib = rName.filter((n) => !["no-such-template", "src-gone"].includes(n)); ok("outline name sort: roots A-Z, templates not in the library after", J(inLib) === J([...inLib].sort()) && J(rName.slice(0, inLib.length)) === J(inLib), J(rName));
  await setSort("fewest"); const rFew = await roots(); await setSort("most"); const rMost = await roots();
  console.log("  roots name/fewest/most:", J(rName), J(rFew), J(rMost));
  const childOrder = async (o) => { await setSort(o); return ev(`[...document.querySelectorAll('[aria-label="library outline"] > ul > li')].find(li=>li.querySelector(':scope>.line').innerText.includes('agents-base')).querySelectorAll(':scope > ul > li > .line')`).then(() => ev(`[...document.querySelector('[aria-label="library outline"] > ul > li:has(> .line button[aria-label="templates under agents-base"])').querySelectorAll(':scope > ul > li > .line')].map(l=>l.querySelector('button:not(.toggle), .name').textContent.trim())`)); };
  const cName = await childOrder("name"), cFew = await childOrder("fewest"), cMost = await childOrder("most");
  console.log("  agents-base children name/fewest/most:", J(cName), J(cFew), J(cMost));
  ok("outline: children follow the sort (name A-Z; fewest and most differ and mirror)", J(cName) === J([...cName].sort()) && J(cFew) !== J(cMost), J([cName, cFew, cMost]));
  await setFilter("zzzz"); ok("outline: no match says so", /No template matches/.test(await b.text()));
  await view("List"); ok("list: no match says so", /zzzz/.test(await b.text()) && !(await ev(`!!document.querySelector('ul.templates')`)));
  // keyboard on the switch, list, graph
  await library();
  await ev(`document.querySelector('${SW}:first-child').focus()`);
  await tabs(1); await enter(); await sleep(300);
  ok("switch keyboard: Tab to Outline and Enter chooses it", J(await pressed()) === J(["Outline"]), J(await pressed()));
  await tabs(1); await enter(); await sleep(300);
  ok("switch keyboard: Graph by Enter", J(await pressed()) === J(["Graph"]));
  await tabs(1); await space(); await sleep(2200);
  ok("switch keyboard: Network by Space", J(await pressed()) === J(["Network"]));
  await library();
  await ev(`document.querySelector('ul.templates button').focus()`); const ln = await ev(`document.activeElement.textContent.trim()`); await enter(); await sleep(500);
  ok("list keyboard: Enter on a name opens its page", (await hash()).includes(ln), (await hash()) + " vs " + ln);
  await library(); await view("Graph");
  await ev(`document.querySelector('svg.graph button').focus()`); const gn = await ev(`document.activeElement.textContent.trim().split(/\\s/)[0]`); await enter(); await sleep(500);
  ok("graph keyboard: Enter on a box opens its page", (await hash()).includes(gn), (await hash()) + " vs " + gn);

  // ---- legends
  for (const sch of ["light", "dark"]) for (const w of [390, 1280]) {
    await setScheme(sch); await size(w, 900); await library();
    const out = {};
    for (const v of ["Graph", "Network"]) {
      await view(v, v === "Network" ? 2200 : 500);
      out[v] = await ev(`(()=>{const g=document.querySelector('ul.legend');const cs=getComputedStyle;const li=[...g.querySelectorAll('li')];const smp=[...g.querySelectorAll('path.sample')].map(p=>({stroke:cs(p).stroke,dash:cs(p).strokeDasharray,marker:p.getAttribute('marker-end'),markerFound:!!document.querySelector(p.getAttribute('marker-end').replace(/url\\(|\\)/g,''))}));return {texts:li.map(x=>x.innerText.replace(/\\s+/g,' ').trim()),smp,box:g.getBoundingClientRect().toJSON(),fs:cs(g).fontSize,color:cs(g).color}})()`);
      await ev(`document.querySelector('ul.legend').scrollIntoView()`);
      await shot(`legend-${sch}-${w}-${v}`);
    }
    const G = out.Graph, N = out.Network;
    console.log("  ", sch, w, "graph legend:", J(G.texts), "network legend:", J(N.texts));
    ok(`${sch} ${w} legends share lines 1-4`, J(G.texts.slice(0, 4)) === J(N.texts.slice(0, 4)));
    ok(`${sch} ${w} legends have their own last line`, G.texts[4] !== N.texts[4], J([G.texts[4], N.texts[4]]));
    ok(`${sch} ${w} legend sample arrowheads resolve`, G.smp.every(s => s.markerFound) && N.smp.every(s => s.markerFound), J([G.smp, N.smp]));
    ok(`${sch} ${w} legend samples: link solid, fork dashed, same colours in both`, G.smp[0].dash === "none" && G.smp[1].dash !== "none" && G.smp[0].stroke === N.smp[0].stroke && G.smp[1].stroke === N.smp[1].stroke, J([G.smp, N.smp]));
    ok(`${sch} ${w} legend look equal (font, colour, size)`, G.fs === N.fs && G.color === N.color && Math.abs(G.box.height - N.box.height) < 1 && Math.abs(G.box.width - N.box.width) < 1, J([G.fs, N.fs, G.box, N.box]));
  }

  // ---- CSP and the bundle
  const csp = await ev(`window.__csp`);
  const errs = events.filter(e => (e.method === "Log.entryAdded" && e.params.entry.level === "error" && !/favicon\.ico/.test(e.params.entry.url)) || e.method === "Runtime.exceptionThrown");
  console.log("  csp violations:", J(csp), "console errors:", J(errs.map(e => e.params.entry?.text || e.params.exceptionDetails?.text)));
  ok("no CSP violations", csp.length === 0, J(csp));
  ok("no console errors or exceptions", errs.length === 0, J(errs.map(e => e.params)));
  const assets = await ev(`(async()=>{const h=await (await fetch('/')).text();const srcs=[...h.matchAll(/(?:src|href)="([^"]+\\.js)"/g)].map(m=>m[1]);let all='';for(const s of srcs)all+=await (await fetch(s)).text();return {srcs,len:all.length,d3:['alphaTarget','velocityDecay','forceManyBody','forceSimulation','alphaDecay'].filter(k=>all.includes(k))}})()`);
  console.log("  bundle:", J(assets));
  ok("built page includes d3-force", assets.srcs.length > 0 && assets.d3.length >= 3, J(assets));
  const blocked = await ev(`(async()=>{window.__csp.length=0;const s=document.createElement('script');s.src='https://example.com/x.js';document.head.appendChild(s);const i=document.createElement('img');i.src='https://example.com/x.png';document.body.appendChild(i);try{await fetch('https://example.com/')}catch(e){}await new Promise(r=>setTimeout(r,500));return window.__csp})()`);
  console.log("  blocked:", J(blocked));
  ok("CSP still refuses outside loads (script, image, fetch)", blocked.length >= 2, J(blocked));
} catch (e) { console.log("ERROR", e.stack); fails++; } finally { b.stop(); }
console.log(fails ? `${fails} FAILED` : "ALL PASS");
process.exit(fails ? 1 : 0);
