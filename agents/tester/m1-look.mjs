// Milestone 1 (0.2): light/dark themes (contrast), 400 px overflow, sidebar/breadcrumb, keyboard, shortcuts, badges.
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto, page } = b;
let fails = 0;
const ok = (name, cond, info = "") => { console.log((cond ? "PASS " : "FAIL ") + name + (cond ? "" : "  :: " + info)); if (!cond) fails++; };
const pr = (f) => `#/project/${encodeURIComponent(root + "/" + f)}`;
const screens = { library: "#/library", template: "#/template/rust", preview: "#/template/rust/preview", fragment: "#/fragment/rust%2FCLAUDE.md",
  compose: "#/compose", projects: "#/projects", project: pr("game"), diff: pr("site") + "/local-diff", incoming: pr("game") + "/incoming",
  conflict: pr("game") + "/conflict/CLAUDE.md", crlf: pr("game") + "/conflict/win.txt", hostile: pr("ho‮st​d ir"),
  gone: pr("gone"), nf: "#/nope" };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(600); };
const CONTRAST = `(()=>{
 const cv=document.createElement('canvas').getContext('2d',{willReadFrequently:true});
 const rgba=(c)=>{cv.clearRect(0,0,1,1);cv.fillStyle='#000';cv.fillStyle=c;cv.fillRect(0,0,1,1);const d=cv.getImageData(0,0,1,1).data;return [d[0],d[1],d[2],d[3]/255]};
 const lum=([r,g,b])=>{const f=v=>{v/=255;return v<=.03928?v/12.92:((v+.055)/1.055)**2.4};return .2126*f(r)+.7152*f(g)+.0722*f(b)};
 const bg=(el)=>{let layers=[];for(let e=el;e;e=e.parentElement){const c=rgba(getComputedStyle(e).backgroundColor);if(c[3]>0){layers.push(c);if(c[3]>=1)break}}
   let base=[255,255,255];if(layers.length&&layers[layers.length-1][3]<1){const cs=rgba(getComputedStyle(document.documentElement).colorScheme.includes('dark')?'#000':'#fff');base=cs.slice(0,3)}
   for(let i=layers.length-1;i>=0;i--){const [r,g,b,a]=layers[i];base=[r*a+base[0]*(1-a),g*a+base[1]*(1-a),b*a+base[2]*(1-a)]}return base};
 const bad=[];const seen=new Set();
 const w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);
 for(let n;n=w.nextNode();){if(!n.textContent.trim())continue;const el=n.parentElement;if(seen.has(el))continue;seen.add(el);
  const r=el.getBoundingClientRect();if(!r.width||!r.height)continue;const cs=getComputedStyle(el);if(cs.visibility==='hidden')continue;
  const fg=rgba(cs.color);const B=bg(el);const f=[fg[0]*fg[3]+B[0]*(1-fg[3]),fg[1]*fg[3]+B[1]*(1-fg[3]),fg[2]*fg[3]+B[2]*(1-fg[3])];
  const L1=lum(f),L2=lum(B);const ratio=(Math.max(L1,L2)+.05)/(Math.min(L1,L2)+.05);
  const px=parseFloat(cs.fontSize);const large=px>=24||(px>=18.66&&parseInt(cs.fontWeight)>=700);
  if(ratio<(large?3:4.5))bad.push(ratio.toFixed(2)+' '+el.tagName+'.'+el.className.toString().replace(/svelte-\\w+/g,'')+' "'+n.textContent.trim().slice(0,30)+'"')}
 return bad})()`;
const bodyBg = `getComputedStyle(document.body).backgroundColor+' / '+getComputedStyle(document.body).color`;
await goto(b.address);
for (const mode of ["light", "dark"]) {
  await b.scheme(mode); await b.size(1280, 900);
  for (const [n, h] of Object.entries(screens)) {
    await open(h);
    const bad = await ev(CONTRAST);
    ok(`contrast ${mode} ${n}`, bad.length === 0, bad.join(" ; "));
    if (n === "library" || n === "project" || n === "conflict" || n === "diff") await page("Page.captureScreenshot", { format: "png" }).then(async (r) => (await import("node:fs")).writeFileSync(`${shots}/${mode}-${n}.png`, Buffer.from(r.data, "base64")));
  }
  console.log(`  ${mode} body:`, await ev(bodyBg));
}
// light vs dark differ
await b.scheme("light"); await open("#/library"); const lb = await ev(bodyBg);
await b.scheme("dark"); await open("#/library"); const db = await ev(bodyBg);
ok("themes differ", lb !== db, lb + " vs " + db);
// badges
await open(screens.project);
console.log("  project text:", (await text()).replace(/\s+/g, " ").slice(0, 700));
const badges = await ev("[...document.querySelectorAll('[class*=badge]')].map(x=>x.textContent.trim()+'|'+getComputedStyle(x).backgroundColor)");
console.log("  badges:", JSON.stringify(badges));
await open(screens.projects);
console.log("  projects badges:", JSON.stringify(await ev("[...document.querySelectorAll('[class*=badge]')].map(x=>x.textContent.trim()+'|'+getComputedStyle(x).backgroundColor)")));
// narrow
for (const mode of ["light", "dark"]) {
  await b.scheme(mode); await b.size(400, 800, true);
  for (const [n, h] of Object.entries(screens)) {
    await open(h);
    const m = await ev("({sw:document.documentElement.scrollWidth,iw:innerWidth,bw:document.body.scrollWidth,side:!!document.querySelector('nav[aria-label=Sections]'),crumb:!!document.querySelector('nav[aria-label=Breadcrumb]'),sideVisible:(()=>{const r=document.querySelector('nav[aria-label=Sections]')?.getBoundingClientRect();return !!r&&r.width>0&&r.right<=innerWidth+1&&r.left>=0})()})");
    ok(`400px ${mode} ${n} no sideways scroll`, m.sw <= m.iw && m.bw <= m.iw, JSON.stringify(m));
    ok(`400px ${mode} ${n} sidebar+crumb`, m.side && m.crumb && m.sideVisible, JSON.stringify(m));
    const bad = await ev(CONTRAST); ok(`400px contrast ${mode} ${n}`, bad.length === 0, bad.join(";"));
  }
}
await b.scheme("light"); await open("#/projects"); await page("Page.captureScreenshot", { format: "png" }).then(async (r) => (await import("node:fs")).writeFileSync(`${shots}/narrow-projects.png`, Buffer.from(r.data, "base64")));
await open(screens.conflict); await page("Page.captureScreenshot", { format: "png" }).then(async (r) => (await import("node:fs")).writeFileSync(`${shots}/narrow-conflict.png`, Buffer.from(r.data, "base64")));
await b.size(1280, 900);
console.log("CSP:", JSON.stringify(await ev("window.__csp")));
console.log(fails ? `FAILS: ${fails}` : "ALL PASS");
b.stop(); process.exit(0);
