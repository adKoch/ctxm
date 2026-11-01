// 0.3 milestone 2 on the Vite dev server with the stub (TSK-077, 078, 073, 074). Usage: node r03-m2-stub.mjs <root> <fakevite.sh> <shots>
// <fakevite.sh> is a wrapper that starts `vite --port 5391 --strictPort` in web/ and prints its address.
import { start, sleep } from "./m1-lib.mjs";
const [root, vite] = process.argv.slice(2);
const b = await start(root, vite);
const { ev, text, goto, click, waitFor, page, events } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : "  :: " + i)); if (!c) fails++; };
const url = new URL(b.address).origin + "/#token=" + "a".repeat(64);
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h)}`); await sleep(600); };
await goto(url);
for (const [file, hostile] of [["markdown/RULES.md", false], ["markdown/HOSTILE.md", true]]) {
  await open(`/fragment/${encodeURIComponent(file)}`);
  const t0 = await text();
  ok(file + " opens with content", t0.length > 200 && !/not found|template-not-found/i.test(t0), t0.slice(0, 300));
  await click("Preview"); await sleep(300);
  const art = await ev("document.querySelector('article')?.innerText||''");
  ok(file + " preview renders", art.length > 20, art);
  if (hostile) ok("hostile preview inert", await ev("!document.querySelector('article script,article img,article [onerror],article a[href^=javascript],article a[href^=data]') && window.__pwn===undefined"));
  else ok("rich preview has table, list, code", await ev("!!document.querySelector('article table') && !!document.querySelector('article ul,article ol') && !!document.querySelector('article pre')"));
}
// heading outline on a description (stub rust template) and file preview heading as before
await open("/template/markdown"); const hs = await ev("[...document.querySelectorAll('h2,h3,h4,h5,h6')].map(h=>h.tagName+':'+h.textContent.trim())"); console.log("  markdown template headings", JSON.stringify(hs));
// name checks through the stub
for (const n of ["a/.git", ".GIT/x"]) {
  const r = await ev(`fetch('/api/v1/templates/detail?name='+encodeURIComponent(${JSON.stringify(n)}),{headers:{Authorization:'Bearer ${"a".repeat(64)}'}}).then(async r=>r.status+' '+(await r.text()))`).catch((e) => String(e));
  ok("stub detail " + n + " invalid-name", /^400 .*invalid-name/.test(r), r);
  const p = await ev(`fetch('/api/v1/templates/preview?name='+encodeURIComponent(${JSON.stringify(n)}),{headers:{Authorization:'Bearer ${"a".repeat(64)}'}}).then(async r=>r.status+' '+(await r.text()))`);
  ok("stub preview " + n + " invalid-name", /^400 .*invalid-name/.test(p), p);
  const d = await ev(`fetch('/api/v1/templates/description',{method:'POST',headers:{Authorization:'Bearer ${"a".repeat(64)}','Content-Type':'application/json'},body:JSON.stringify({name:${JSON.stringify(n)},readAt:'a'.repeat(40),description:'x'})}).then(async r=>r.status+' '+(await r.text()))`);
  ok("stub describe " + n + " invalid-name", /^400 .*invalid-name/.test(d), d);
}
// compose page on the stub: drag handles and follow toggles exist, clash refusal shown
await open("/compose"); await waitFor("!!document.querySelector('input[name=name]')", "compose");
await ev(`document.querySelector('input[name=name]').focus()`); await page("Input.insertText", { text: "stubt" });
const names = await ev("[...document.querySelectorAll('button[aria-label^=\"add \"]')].map(x=>x.getAttribute('aria-label').slice(4))");
console.log("  templates", JSON.stringify(names));
await click("add " + names[0]); await click("add " + names[1]);
ok("stub compose has handles and toggles", (await ev("document.querySelectorAll('[aria-label^=\"move \"]').length")) === 2 && (await ev("document.querySelectorAll('input[type=checkbox]').length")) === 2);
const csp = await ev("window.__csp"); ok("no CSP violation", csp.length === 0, JSON.stringify(csp));
console.log(fails ? "FAILED " + fails : "ALL PASS"); b.stop(); process.exit(fails ? 1 : 0);
