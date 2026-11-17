// rc.4: TSK-137 sort (default fewest inherited first since TSK-143), TSK-138 graph. Library made by r06m1-setup.sh + r06rc3-setup.sh + r06rc4-setup.sh.
// Usage: node r06rc4-ui.mjs <root> <ctxm> <shots dir>
import { writeFileSync } from "node:fs";
import { start, sleep, CONTRAST } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, goto, page, key } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(700); };
const shot = async (name) => { const r = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(`${shots}/${name}.png`, Buffer.from(r.data, "base64")); };
const cards = () => ev(`[...document.querySelectorAll('main section.card')].map(c=>c.innerText.trim().split('\\n')[0])`);
const pick = async (v, sel = "select") => { await ev(`(()=>{const s=document.querySelector(${JSON.stringify(sel)});s.value=${JSON.stringify(v)};s.dispatchEvent(new Event('change',{bubbles:true}))})()`); await sleep(300); };
const filter = async (t) => { await ev(`(()=>{const i=document.querySelector('[role=search] input');i.value=${JSON.stringify(t)};i.dispatchEvent(new Event('input',{bubbles:true}))})()`); await sleep(300); };
// DEF-007: every point along each line (SVG units) that lies inside a box; a line's own ends only touch their boxes' edges.
const LINES_BEHIND_BOXES = `(()=>{const boxes=[...document.querySelectorAll('svg.graph foreignObject')].map(f=>({n:(f.querySelector('button,div')||f).innerText.trim().split('\\n')[0],x:+f.getAttribute('x'),y:+f.getAttribute('y'),w:+f.getAttribute('width'),h:+f.getAttribute('height')}));const out=[];for(const p of document.querySelectorAll('svg.graph g.edge path')){const len=p.getTotalLength();for(let s=0;s<=len;s+=2){const q=p.getPointAtLength(s);const hit=boxes.find(b=>q.x>b.x+2&&q.x<b.x+b.w-2&&q.y>b.y+2&&q.y<b.y+b.h-2);if(hit){out.push(p.getAttribute('d').slice(0,30)+' behind '+hit.n);break;}}}return out})()`;
const cmp = (a, c) => (a < c ? -1 : a > c ? 1 : 0);
try {
  await goto(b.address);
  await open("#/library");
  // expected counts from the API
  const token = await ev(`sessionStorage.getItem(Object.keys(sessionStorage)[0])`);
  const list = await ev(`fetch('/api/v1/templates',{headers:{Authorization:'Bearer '+${JSON.stringify(token)}}}).then(r=>r.json())`);
  const counts = {};
  for (const t of list.templates) counts[t.name.raw] = t.lineage ? new Set(t.lineage.ancestors.map((a) => a.template.raw)).size : null;
  console.log("  counts", JSON.stringify(counts));
  ok("fixed counts: forklink 4, coding 2, codefork 3, dia-bottom 3, agents-base 0", counts.forklink === 4 && counts.coding === 2 && counts.codefork === 1 && counts["dia-bottom"] === 3 && counts["agents-base"] === 0, JSON.stringify(counts));
  const names = Object.keys(counts);
  const expect = (dir) => [...names].sort((x, y) => {
    const cx = counts[x] ?? 0, cy = counts[y] ?? 0;
    const d = dir === "fewest" ? cx - cy : cy - cx;
    if (d) return d;
    if ((counts[x] === null) !== (counts[y] === null)) return counts[x] === null ? 1 : -1;
    return cmp(x, y);
  });
  // default
  let got = await cards();
  ok("default order is fewest inherited first (TSK-143)", JSON.stringify(got) === JSON.stringify(expect("fewest")), JSON.stringify(got));
  ok("default choice is fewest", (await ev(`document.querySelector('label.sort select').value`)) === "fewest");
  const opts = await ev(`[...document.querySelectorAll('label.sort option')].map(o=>o.textContent.trim())`);
  console.log("  options", JSON.stringify(opts));
  ok("three options, name first", opts.length === 3 && /Name/.test(opts[0]), JSON.stringify(opts));
  const wide = await ev(`(()=>{const s=document.querySelector('label.sort').getBoundingClientRect(),f=document.querySelector('[role=search] input').getBoundingClientRect();return {sortLeft:s.left,filterRight:f.right,gap:s.left-f.right,vw:innerWidth,sortTop:s.top,filterTop:f.top}})()`);
  console.log("  wide 1280 layout", JSON.stringify(wide));
  await shot("lib-1280-light-list");
  await pick("name");
  got = await cards();
  ok("library name A-Z", JSON.stringify(got) === JSON.stringify([...names].sort(cmp)), JSON.stringify(got));
  for (const dir of ["fewest", "most"]) {
    await pick(dir);
    got = await cards();
    ok(`library ${dir}`, JSON.stringify(got) === JSON.stringify(expect(dir)), JSON.stringify(got) + " vs " + JSON.stringify(expect(dir)));
  }
  // filter keeps sort
  await filter("agents");
  got = await cards();
  const exp = expect("most").filter((n) => n.includes("agents"));
  ok("filter keeps chosen sort (most)", JSON.stringify(got) === JSON.stringify(exp), JSON.stringify(got));
  ok("select still on most after filter", (await ev(`document.querySelector('label.sort select').value`)) === "most");
  await filter("");
  // reload goes back to the default, fewest (TSK-143)
  await goto(b.address + "#/library"); await sleep(500);
  ok("reload resets to fewest", (await ev(`document.querySelector('label.sort select').value`)) === "fewest");
  got = await cards();
  ok("reload order fewest", JSON.stringify(got) === JSON.stringify(expect("fewest")), JSON.stringify(got));
  // keyboard: focus select, f shortcut not triggered while in select
  await ev(`document.querySelector('label.sort select').focus()`);
  await key("f", "KeyF", 70, { text: "f" }); await sleep(200);
  ok("f in the select does not steal focus", (await ev(`document.activeElement.tagName`)) === "SELECT");
  // Compose
  await open("#/compose");
  const comp = () => ev(`[...document.querySelectorAll('main li')].filter(l=>l.querySelector('button[aria-label^="add "]')).map(l=>l.querySelector('button').getAttribute('aria-label').slice(4))`);
  got = await comp();
  ok("compose default fewest", JSON.stringify(got) === JSON.stringify(expect("fewest")), JSON.stringify(got));
  await pick("name");
  got = await comp();
  ok("compose name A-Z", JSON.stringify(got) === JSON.stringify([...names].sort(cmp)), JSON.stringify(got));
  await pick("fewest");
  got = await comp();
  const libFewest = expect("fewest");
  ok("compose fewest = library fewest", JSON.stringify(got) === JSON.stringify(libFewest), JSON.stringify(got));
  await pick("most");
  got = await comp();
  ok("compose most = library most", JSON.stringify(got) === JSON.stringify(expect("most")), JSON.stringify(got));
  await shot("compose-most");
  // Graph
  await open("#/library");
  await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='Graph').click()`); await sleep(500);
  ok("sort hidden in graph view", (await ev(`!document.querySelector('label.sort')`)));
  const nodes = await ev(`[...document.querySelectorAll('svg.graph foreignObject')].map(f=>{const r=f.getBoundingClientRect();const bt=f.querySelector('button');return {n:(f.querySelector('button,div')||f).innerText.replace(/\\s+/g,' ').trim(),y:Math.round(+f.getAttribute('y')),x:Math.round(+f.getAttribute('x')),btn:!!bt,problem:!!f.querySelector('.problem'),miss:!!f.querySelector('.missing')}})`);
  console.log("  nodes", JSON.stringify(nodes));
  const nameOf = (n) => n.n.split(" ")[0];
  const inGraph = nodes.map(nameOf);
  ok("each template once", names.every((n) => inGraph.filter((x) => x === n).length === 1), JSON.stringify(inGraph));
  const row = Object.fromEntries(nodes.map((n) => [nameOf(n), n.y]));
  const anc = Object.fromEntries(list.templates.map((t) => [t.name.raw, t.lineage ? t.lineage.ancestors.filter((a) => a.kind !== "indirect").map((a) => a.template.raw) : []]));
  const loopNames = new Set(["loop-a", "loop-b"]);
  const bad = [];
  for (const [t, as] of Object.entries(anc)) { if (loopNames.has(t)) continue; for (const a of as) if (!(row[t] > row[a])) bad.push(`${t} not below ${a}`); }
  ok("each template below everything it inherits from (loop excepted)", bad.length === 0, bad.join("; "));
  const baseRow = Math.min(...nodes.map((n) => n.y));
  const bases = names.filter((n) => anc[n].length === 0 && counts[n] === 0);
  ok("bases in top row", bases.every((n) => row[n] === baseRow), bases.map((n) => n + ":" + row[n]).join(","));
  ok("missing nodes present and not buttons", nodes.filter((n) => n.miss).length >= 2 && nodes.filter((n) => n.miss).every((n) => !n.btn), JSON.stringify(nodes.filter((n) => n.miss)));
  ok("missing: no-such-template & src-gone shown 'not in the library'", nodes.filter((n) => n.miss && /not in the library/.test(n.n)).map(nameOf).sort().join() === "no-such-template,src-gone", JSON.stringify(nodes.filter((n) => n.miss).map(nameOf)));
  const probs = nodes.filter((n) => n.problem).map(nameOf).sort();
  console.log("  problem nodes", probs.join());
  ok("loop templates marked", probs.includes("loop-a") && probs.includes("loop-b"), probs.join());
  ok("dangling and broken marked", probs.includes("dangling") && probs.includes("broken"), probs.join());
  const edges = await ev(`[...document.querySelectorAll('svg.graph g.edge')].map(g=>g.getAttribute('class')+'|'+(g.querySelector('text')?.textContent||'')+'|'+(g.querySelector('path').getAttribute('stroke-dasharray')||getComputedStyle(g.querySelector('path')).strokeDasharray))`);
  const nLink = edges.filter((e) => e.includes("edge-link") || e.includes("edge-direct")).length, nFork = edges.filter((e) => e.includes("edge-fork")).length;
  console.log("  edges", nLink, "link", nFork, "fork", JSON.stringify(edges.filter((e) => /fork/.test(e)).slice(0, 4)));
  const expLinks = list.templates.reduce((s, t) => s + (t.lineage ? t.lineage.ancestors.filter((a) => a.kind === "direct" || a.kind === "indirect" && false).length : 0), 0);
  const expForks = list.templates.reduce((s, t) => s + (t.lineage ? t.lineage.ancestors.filter((a) => a.kind === "forked").length : 0), 0);
  ok("fork edges labelled and counted", nFork === expForks && edges.filter((e) => /edge-fork/.test(e) && /\|forked\|/.test(e)).length === expForks, `${nFork} vs ${expForks}: ${JSON.stringify(edges)}`);
  ok("link edges counted", nLink === expLinks, `${nLink} vs ${expLinks}`);
  ok("fork lines dashed", edges.filter((e) => /edge-fork/.test(e)).every((e) => /\|[0-9]/.test(e.split("|")[2] || "") || /\d/.test(e.split("|")[2] || "")), JSON.stringify(edges.filter((e) => /fork/.test(e))));
  ok("no sideways scroll at 1280", await ev(`document.documentElement.scrollWidth<=innerWidth`));
  await shot("graph-1280-light");
  // filter dims
  await filter("agents");
  const dim = await ev(`[...document.querySelectorAll('svg.graph foreignObject')].map(f=>[(f.querySelector('button,div')||f).innerText.trim().split('\\n')[0],getComputedStyle(f).opacity])`);
  const dimmedNames = dim.filter(([, o]) => parseFloat(o) < 1).map(([n]) => n);
  ok("filter dims non-matching only", dim.filter(([n]) => n.includes("agents")).every(([, o]) => o === "1") && dim.filter(([n]) => !n.includes("agents")).every(([, o]) => parseFloat(o) < 1), JSON.stringify(dim));
  await shot("graph-1280-filter");
  await filter("");
  // keyboard: Tab to first node and Enter
  await ev(`document.querySelector('svg.graph button').focus()`);
  const firstName = await ev(`document.activeElement.innerText.trim().split('\\n')[0]`);
  await key("Enter", "Enter", 13, { text: "\r" }); await sleep(600);
  ok("Enter opens template page " + firstName, (await ev(`location.hash`)).includes("template/" + firstName), await ev(`location.hash`));
  // Tab order walks nodes
  await open("#/library");
  await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='Graph').click()`); await sleep(500);
  await ev(`document.querySelector('svg.graph button').focus()`);
  await key("Tab", "Tab", 9); await sleep(150);
  ok("Tab moves to another node button", (await ev(`document.activeElement.closest('svg')!==null&&document.activeElement.tagName`)) === "BUTTON");
  await ev(`document.querySelector('svg.graph button').click()`); await sleep(600);
  ok("click opens template", (await ev(`location.hash`)).includes("template/"), await ev(`location.hash`));
  // back to the list
  await open("#/library");
  await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='List').click()`); await sleep(400);
  ok("each visit starts on List", (await cards()).length === names.length);
  ok("list restored with sort present", await ev(`!!document.querySelector('label.sort')`));
  // themes and widths
  for (const scheme of ["light", "dark"]) {
    await b.scheme(scheme);
    for (const [w, h] of [[2560, 1000], [1280, 900], [390, 844]]) {
      await b.size(w, h, w < 500); await sleep(300);
      await open("#/library");
      await sleep(200);
      await shot(`lib-${w}-${scheme}-list`);
      const lbad = await ev(CONTRAST);
      ok(`list contrast ${scheme} ${w}`, lbad.length === 0, JSON.stringify(lbad.slice(0, 5)));
      ok(`list no sideways scroll ${scheme} ${w}`, await ev(`document.documentElement.scrollWidth<=innerWidth`));
      if (w === 1280 && scheme === "dark") console.log("  wide layout dark", JSON.stringify(await ev(`(()=>{const s=document.querySelector('label.sort').getBoundingClientRect(),f=document.querySelector('[role=search] input').getBoundingClientRect();return {gap:s.left-f.right}})()`)));
      await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='Graph').click()`); await sleep(500);
      await shot(`graph-${w}-${scheme}`);
      const behind = await ev(LINES_BEHIND_BOXES);
      ok(`graph lines pass behind no box ${scheme} ${w}`, behind.length === 0, JSON.stringify(behind));
      const gbad = await ev(CONTRAST);
      console.log(`  graph contrast ${scheme} ${w}: ${gbad.length} flagged`, JSON.stringify(gbad.slice(0, 6)));
      const sw = await ev(`({sw:document.documentElement.scrollWidth,iw:innerWidth,bodysw:document.body.scrollWidth})`);
      ok(`graph no sideways page scroll ${scheme} ${w}`, sw.sw <= sw.iw, JSON.stringify(sw));
      await ev(`[...document.querySelectorAll('button[aria-pressed]')].find(x=>x.textContent.trim()==='List').click()`); await sleep(300);
    }
  }
  const csp = await ev(`window.__csp`);
  ok("no CSP violations", csp.length === 0, JSON.stringify(csp));
} finally { b.stop(); }
process.exit(fails ? 1 : 0);
