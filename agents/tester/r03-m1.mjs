// 0.3 milestone 1 browser test: fonts (TSK-068) and Markdown preview (TSK-071). Usage: node r03-m1.mjs <root> <ctxm> <shots>
import { start, sleep } from "./m1-lib.mjs";
import { writeFileSync } from "node:fs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto, page, click, key, events } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : "  :: " + i)); if (!c) fails++; };
const frag = (n) => `#/fragment/${encodeURIComponent("mdt/" + n)}`;
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(700); };
const shot = async (n) => writeFileSync(`${shots}/${n}.png`, Buffer.from((await page("Page.captureScreenshot", { format: "png" })).data, "base64"));
// network log
const reqs = [];
await page("Network.enable");
await goto(b.address);
const origin = new URL(b.address).origin;
const seen = () => events.filter((e) => e.method === "Network.requestWillBeSent").map((e) => e.params.request.url);
await open("#/library"); await sleep(500);
const urls = seen();
console.log("  requests:", JSON.stringify(urls.map((u) => u.replace(origin, ""))));
ok("all requests same-origin", urls.every((u) => u.startsWith(origin) || u.startsWith("data:") || u === "about:blank"), urls.join());
const fontReqs = urls.filter((u) => /\.woff2?|font/i.test(u));
ok("font requests exist and are own origin", fontReqs.length > 0 && fontReqs.every((u) => u.startsWith(origin)), fontReqs.join());
for (const mode of ["light", "dark"]) {
  await b.scheme(mode); await b.size(1280, 900);
  await open("#/library");
  const fam = await ev(`(()=>{const f=[...document.fonts].filter(x=>x.status==='loaded').map(x=>x.family);return JSON.stringify(f)})()`);
  console.log(`  ${mode} loaded fonts:`, fam);
  const css = await ev(`getComputedStyle(document.body).fontFamily`);
  ok(`${mode} body font Geist`, /Geist/.test(css) && !/Geist Mono/.test(css.split(",")[0]), css);
  await open(frag("rich.md"));
  const mono = await ev(`[...document.querySelectorAll('.cm-content, code, pre')].map(e=>getComputedStyle(e).fontFamily.split(',')[0]).join('|')`);
  ok(`${mode} fragment code mono`, /Geist Mono/.test(mono), mono);
  const checks = await ev(`Promise.all([document.fonts.check('16px Geist'),document.fonts.check('16px "Geist Mono"')])`);
  ok(`${mode} Geist+Mono usable`, checks[0] && checks[1], JSON.stringify(checks));
  const rendered = await ev(`(async()=>{await document.fonts.ready;const el=document.body;return [...document.fonts].map(f=>f.family+':'+f.status).join(',')})()`);
  console.log("  fonts:", rendered);
  await shot(`${mode}-orig`);
}
ok("no CSP violation (fonts)", (await ev("window.__csp")).length === 0, JSON.stringify(await ev("window.__csp")));
// TSK-071
for (const mode of ["light", "dark"]) {
  await b.scheme(mode); await b.size(1280, 900);
  await open(frag("rich.md"));
  const sw = await ev(`[...document.querySelectorAll('button')].map(b=>b.textContent.trim()+':'+b.getAttribute('aria-pressed')).filter(x=>/Original|Preview/.test(x)).join()`);
  ok(`${mode} switch present, opens on Original`, sw === "Original:true,Preview:false", sw);
  const lines = await ev(`document.querySelectorAll('.cm-lineNumbers .cm-gutterElement').length`);
  ok(`${mode} original has line numbers`, lines >= 10, lines);
  const wrap = await ev(`!!document.querySelector('.cm-lineWrapping')`);
  ok(`${mode} original wraps`, wrap);
  await click("Preview");
  const r = await ev(`(()=>{const root=document.querySelector('article[aria-label^="preview"]');const q=s=>root.querySelectorAll(s).length;return JSON.stringify({root:!!root,h1:q('.md-h1'),h2:q('.md-h2'),ul:q('ul ul ul'),ol:q('ol'),pre:q('pre'),table:q('table'),a:q('a[href^="https://example.com"]'),blank:[...document.querySelectorAll('a[href^="https"]')].map(a=>a.target+'/'+a.rel).join(),cm:q('.cm-content')})})()`);
  console.log("  preview:", r); const j = JSON.parse(r);
  ok(`${mode} preview rendered`, j.root && j.h1 === 1 && j.h2 === 1 && j.ul >= 1 && j.ol === 1 && j.pre >= 1 && j.table === 1 && j.a === 1 && j.cm === 0, r);
  ok(`${mode} links new tab`, /_blank\/\S*noopener/.test(j.blank), j.blank);
  await shot(`${mode}-preview`);
  await click("Original");
  ok(`${mode} back to original`, (await ev(`document.querySelectorAll('.cm-content').length`)) === 1);
  // plain
  await open(frag("plain.txt"));
  ok(`${mode} no switch for .txt`, !/Preview/.test(await text()) && (await ev(`document.querySelectorAll('.cm-content').length`)) === 1);
  await open(frag("long.markdown"));
  ok(`${mode} .markdown has switch`, /Preview/.test(await text()));
  await click("Preview");
  const ov = await ev(`({sw:document.documentElement.scrollWidth,iw:innerWidth})`);
  ok(`${mode} long word 1280 no overflow`, ov.sw <= ov.iw, JSON.stringify(ov));
  // hostile
  await open(frag("hostile.md")); await click("Preview");
  const h = await ev(`(()=>{const v=document.querySelector('[aria-label^="preview"]');return JSON.stringify({pwn:window.__pwn??null,scripts:v.querySelectorAll('script,img,iframe,b,object,style').length,imgs:document.querySelectorAll('img').length,hrefs:[...v.querySelectorAll('a')].map(a=>a.getAttribute('href')),text:v.innerText})})()`);
  console.log("  hostile:", h); const hj = JSON.parse(h);
  ok(`${mode} hostile: nothing ran`, hj.pwn === null);
  ok(`${mode} hostile: no live elements`, hj.scripts === 0 && hj.imgs === 0, h);
  ok(`${mode} hostile: only safe hrefs`, hj.hrefs.every((x) => /^(https?:|mailto:)/.test(x)), JSON.stringify(hj.hrefs));
  ok(`${mode} hostile: alt shown`, /the alt text/.test(hj.text));
  ok(`${mode} hostile: raw html as text`, /<script>/.test(hj.text) && /\\u\{202e\}/.test(hj.text), hj.text);
  ok(`${mode} hostile: no outside request`, seen().every((u) => !/evil\.example/.test(u)));
  await shot(`${mode}-hostile`);
}
ok("no CSP violation (all)", (await ev("window.__csp")).length === 0, JSON.stringify(await ev("window.__csp")));
// keyboard
await b.size(1280, 900); await open(frag("rich.md"));
await ev(`document.activeElement.blur(); document.body.focus()`);
let found = false;
for (let i = 0; i < 40 && !found; i++) { await key("Tab", "Tab", 9); found = await ev(`document.activeElement?.textContent?.trim()==='Preview'`); }
ok("Tab reaches Preview", found);
await key("Enter", "Enter", 13, { text: "\r" }); await sleep(300);
ok("Enter switches to preview", (await ev(`document.querySelectorAll('article .md-h1').length`)) >= 1 && (await ev(`document.querySelectorAll('.cm-content').length`)) === 0);
await key(" ", "Space", 32, { text: " " }); await sleep(100);
await ev(`document.activeElement.textContent.trim()==='Preview'`);
await key("Tab", "Tab", 9, { modifiers: 8 }); // shift-tab to Original
const act = await ev(`document.activeElement?.textContent?.trim()`);
if (act === "Original") { await key(" ", "Space", 32, { text: " " }); await sleep(300); ok("Space switches back", (await ev(`document.querySelectorAll('.cm-content').length`)) === 1); } else ok("shift-tab reaches Original", false, act);
// 400px
for (const mode of ["light", "dark"]) {
  await b.scheme(mode); await b.size(400, 800, true);
  for (const f of ["rich.md", "hostile.md", "long.markdown"]) {
    await open(frag(f));
    for (const m of ["Original", "Preview"]) {
      await click(m);
      const o = await ev(`({sw:document.documentElement.scrollWidth,bw:document.body.scrollWidth,iw:innerWidth})`);
      ok(`400px ${mode} ${f} ${m} no sideways scroll`, o.sw <= o.iw && o.bw <= o.iw, JSON.stringify(o));
      if (f === "rich.md") await shot(`400-${mode}-${m}`);
    }
  }
}
ok("no CSP violation (final)", (await ev("window.__csp")).length === 0);
console.log("  console:", JSON.stringify(events.filter((e) => e.method === "Runtime.exceptionThrown" || (e.method === "Log.entryAdded" && e.params.entry.level === "error")).map((e) => JSON.stringify(e.params).slice(0, 200))));
b.stop(); console.log(fails ? `FAILED ${fails}` : "ALL PASS"); process.exit(fails ? 1 : 0);
