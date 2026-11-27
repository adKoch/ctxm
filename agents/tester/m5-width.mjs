// Release 0.2 round 2 (TSK-064/065/066): full width at 1900, wrapped long lines in the file viewer, long typed names (Not found, Compose, filter) at 1900/1280/400 px, light and dark.
// Usage: node m5-width.mjs <root> <ctxm> <shots>   (root made by m4-setup + m4-hostile-setup + m1-setup; adds a long-line fragment itself)
import { start, sleep } from "./m1-lib.mjs";
import { execFileSync } from "node:child_process";
import { writeFileSync, mkdirSync } from "node:fs";
const [root, ctxm, shots] = process.argv.slice(2);
const env = { PATH: process.env.PATH, HOME: root + "/home", CTXM_LIBRARY: root + "/lib", GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@t", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@t" };
const L = root + "/lib/local"; mkdirSync(L + "/templates/longl", { recursive: true }); mkdirSync(L + "/fragments/longl", { recursive: true });
const lines = ["short first line", "A".repeat(600) + " end-of-A", "word ".repeat(150) + "end-of-B", "last"];
writeFileSync(L + "/fragments/longl/long.txt", lines.join("\n"));
writeFileSync(L + "/templates/longl/template.toml", '[[entry]]\nfragment = "longl/long.txt"\ntarget = "long.txt"\nmerge-type = "replace"\n');
execFileSync("git", ["-C", root + "/lib", "add", "-A"], { env }); execFileSync("git", ["-C", root + "/lib", "commit", "-qm", "longl"], { env });
const b = await start(root, ctxm);
const { ev, goto, size, scheme } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(700); };
const long = "x".repeat(300), hostile = "<b>" + "ü".repeat(120) + "&amp;\u202E";
const pr = (f) => `#/project/${encodeURIComponent(root + "/" + f)}`;
const screens = { library: "#/library", fragment: "#/fragment/longl%2Flong.txt", template: "#/template/rust", projects: "#/projects", project: pr("game"), diff: pr("site") + "/local-diff", conflict: pr("game") + "/conflict/CLAUDE.md", compose: "#/compose",
  nfTemplate: "#/template/" + long, nfFragment: "#/fragment/" + long, nfProject: "#/project/" + encodeURIComponent("/no/" + long), nfFile: pr("game") + "/conflict/" + long, nfHostile: "#/template/" + encodeURIComponent(hostile) };
const M = `({sw:document.documentElement.scrollWidth,iw:innerWidth,side:(()=>{const r=document.querySelector('nav[aria-label=Sections]')?.getBoundingClientRect();return r?[r.left,r.width]:null})(),crumb:!!document.querySelector('nav[aria-label=Breadcrumb]'),main:(()=>{const m=document.querySelector('main')||document.querySelector('#app');const r=m.getBoundingClientRect();return [r.left,r.right]})()})`;
await goto(b.address);
for (const mode of ["light", "dark"]) {
  await scheme(mode);
  for (const w of [1900, 1280, 400]) {
    await size(w, 900, w < 500);
    for (const [n, h] of Object.entries(screens)) {
      await open(h);
      const m = await ev(M); const t = `${mode} ${w} ${n}`;
      ok(`no sideways scroll ${t}`, m.sw <= m.iw, JSON.stringify(m));
      ok(`sidebar+crumb ${t}`, !!m.side && m.crumb && m.side[0] >= 0 && m.side[0] + m.side[1] <= m.iw + 1, JSON.stringify(m));
      if (w === 1900) ok(`fills window ${t}`, m.side[0] <= 24 && m.main[1] >= m.iw - 30, JSON.stringify(m));
      if (n === "fragment") {
        const v = await ev(`(()=>{const c=document.querySelector('.cm-editor');if(!c)return null;const s=document.querySelector('.cm-scroller');const t=c.innerText;return {sw:s.scrollWidth,cw:s.clientWidth,lines:c.querySelectorAll('.cm-line').length,nums:[...c.querySelectorAll('.cm-lineNumbers .cm-gutterElement')].map(e=>e.textContent.trim()).filter(Boolean),hasA:t.includes('end-of-A'),hasB:t.includes('end-of-B'),h:[...c.querySelectorAll('.cm-line')].map(e=>e.getBoundingClientRect().height|0)}})()`);
        ok(`viewer wraps ${t}`, v && v.sw <= v.cw + 1 && v.hasA && v.hasB && v.h[1] > v.h[0], JSON.stringify(v));
        ok(`one number per real line ${t}`, v && v.nums.slice(1).join(",").startsWith("1,2,3"), JSON.stringify(v));
      }
      if (n.startsWith("nf")) { const tx = await ev("document.body.innerText"); ok(`shows Not found ${t}`, /not found/i.test(tx), tx.slice(0, 200)); }
      if (mode === "light" && n === "fragment") await b.page("Page.captureScreenshot", { format: "png" }).then((r) => writeFileSync(`${shots}/m5-${w}-fragment.png`, Buffer.from(r.data, "base64")));
    }
  }
}
// filter with long text matching nothing; compose with long hostile name
for (const w of [1280, 400]) {
  await size(w, 900, w < 500); await scheme("dark"); await open("#/library");
  const r = await ev(`(async()=>{const i=document.querySelector('input[type=search],input[type=text],input:not([type])');if(!i)return 'noinput';const set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;set.call(i,${JSON.stringify(long + hostile)});i.dispatchEvent(new Event('input',{bubbles:true}));await new Promise(r=>setTimeout(r,500));return {sw:document.documentElement.scrollWidth,iw:innerWidth,t:document.body.innerText.slice(0,300)}})()`);
  ok(`filter long no-match ${w}`, r && r.sw <= r.iw, JSON.stringify(r));
}
console.log("CSP:", JSON.stringify(await ev("window.__csp")));
console.log(fails ? "FAILS " + fails : "ALL PASS");
b.stop(); process.exit(fails ? 1 : 0);
