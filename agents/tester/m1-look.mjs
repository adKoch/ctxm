// Milestone 1 (0.2): light/dark themes (contrast), 400 px overflow, sidebar/breadcrumb, keyboard, shortcuts, badges.
import { start, sleep, CONTRAST } from "./m1-lib.mjs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto, page } = b;
let fails = 0;
const ok = (name, cond, info = "") => { console.log((cond ? "PASS " : "FAIL ") + name + (cond ? "" : "  :: " + info)); if (!cond) fails++; };
const pr = (f) => `#/project/${encodeURIComponent(root + "/" + f)}`;
const screens = { library: "#/library", template: "#/template/rust", preview: "#/template/rust/preview", fragment: "#/fragment/rust%2FCLAUDE.md",
  compose: "#/compose", projects: "#/projects", project: pr("game"), diff: pr("site") + "/local-diff", incoming: pr("game") + "/incoming",
  conflict: pr("game") + "/conflict/CLAUDE.md", crlf: pr("game") + "/conflict/win.txt", hostile: pr("ho\u202Est\u200Bd ir"),
  gone: pr("gone"), nf: "#/nope" };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(600); };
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
