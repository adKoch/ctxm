import { start, sleep, git, tools, assert, failed } from "./m2-lib.mjs";
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
const [root, ctxm, shots] = process.argv.slice(2);
mkdirSync(shots, { recursive: true });
const b = await start(root, ctxm, 1280); const t = tools(b);
const count = () => Number(git(root, "rev-list", "--count", "HEAD").trim());
const label = () => b.ev(`(()=>{const e=document.activeElement;return e.tagName+'|'+(e.getAttribute('aria-label')||e.name||e.textContent.trim().slice(0,30))+'|cm='+!!e.closest('.cm-editor')})()`);
const tabTo = async (re, max = 60, shift = false) => { for (let i = 0; i < max; i++) { const l = await label(); if (re.test(l)) return l; await b.press("Tab", shift ? { modifiers: 8 } : {}); } throw new Error("tab never reached " + re + " last " + await label()); };
const theme = (dark) => b.page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: dark ? "dark" : "light" }] });
const long = "L".repeat(70);
try {
  await b.goto("");
  // build a rich template with the mouse-free helper
  await b.click("New template");
  await t.setField("input[name=name]", "wide-" + long);
  await t.setCM("content of the description", ["# D " + long, "", "text " + "w".repeat(90)]);
  for (let i = 1; i <= 2; i++) { await b.click("Add a variable"); await t.setField(`[aria-label='name of variable ${i}']`, "v" + i + "_" + "n".repeat(60)); await t.setField(`[aria-label='default of variable ${i}']`, "d".repeat(80)); }
  const targets = ["docs/" + "a".repeat(70) + ".md", ".claude/hooks/pre.sh", "x/" + "b".repeat(70) + ".toml"];
  for (let i = 1; i <= 3; i++) { await b.click("Add a file"); await t.setField(`[aria-label='target of file ${i}']`, targets[i-1]); await t.setCM(`content of file ${i}`, i === 2 ? ["#!/bin/sh", "echo " + "z".repeat(100)] : ["line " + "q".repeat(120), "# H1", "- item"]); }
  await b.click("Add a variable"); await t.setField("[aria-label='name of variable 3']", "bad-name");
  await sleep(900);
  const res = [];
  for (const dark of [false, true]) {
    await theme(dark);
    for (const w of [400, 1280, 1900]) {
      await b.setSize(w, 900); await sleep(400);
      const o = JSON.parse(await b.ev(`JSON.stringify({sw:document.documentElement.scrollWidth,cw:document.documentElement.clientWidth,wide:[...document.querySelectorAll('main *')].filter(e=>e.getBoundingClientRect().right>document.documentElement.clientWidth+1&&!e.closest('.cm-scroller,.scroll,table')).slice(0,5).map(e=>e.tagName+'.'+e.className)})`));
      const name = `${shots}/edit-${w}-${dark ? "dark" : "light"}.png`;
      await b.page("Page.captureScreenshot", {}).then(async (r) => { const fs = await import("node:fs"); const full = await b.page("Page.captureScreenshot", { format: "png", captureBeyondViewport: true }); fs.writeFileSync(name, Buffer.from(full.data, "base64")); });
      console.log(name.split("/").pop(), JSON.stringify(o));
      assert(o.sw <= o.cw && o.wide.length === 0, `O: no sideways scroll ${w} ${dark ? "dark" : "light"}`);
    }
  }
  // fix the bad var to be able to save, via keyboard-only at 400
  await theme(false); await b.setSize(400, 800); await sleep(300);
  await t.setField("[aria-label='name of variable 3']", "ok3");
  await b.click("Save"); await sleep(900);
  console.log("saved hash", (await b.ev("location.hash")).slice(0, 40));
  for (const dark of [false, true]) for (const w of [400, 1900]) { await theme(dark); await b.setSize(w, 900); await sleep(300);
    const o = JSON.parse(await b.ev(`JSON.stringify({sw:document.documentElement.scrollWidth,cw:document.documentElement.clientWidth})`));
    const fs = await import("node:fs"); const full = await b.page("Page.captureScreenshot", { format: "png", captureBeyondViewport: true }); fs.writeFileSync(`${shots}/screen-${w}-${dark ? "dark" : "light"}.png`, Buffer.from(full.data, "base64"));
    assert(o.sw <= o.cw, `O: template screen no sideways scroll ${w} ${dark}`); }
  // ---- DEF-004: the Variables card wraps a long name and default (no clipping inside the card)
  for (const dark of [false, true]) for (const w of [400, 1280, 1900]) { await theme(dark); await b.setSize(w, 900); await sleep(300);
    const v = JSON.parse(await b.ev(`JSON.stringify({n:document.querySelectorAll('dl.variables dt').length,bad:[...document.querySelectorAll('dl.variables dt,dl.variables dd')].filter(e=>{const r=e.getBoundingClientRect();const c=e.closest('dl').getBoundingClientRect();return r.width<100||r.right>c.right+1||r.right>document.documentElement.clientWidth+1||e.scrollWidth>e.clientWidth+1}).length,h:document.documentElement.scrollHeight})`));
    console.log("vars", w, dark, JSON.stringify(v));
    assert(v.n >= 2 && v.bad === 0 && v.h < 4000, `DEF-004: variables card readable ${w} ${dark ? "dark" : "light"} ${JSON.stringify(v)}`); }
  // ---- keyboard only at 400: create template
  await theme(false); await b.setSize(400, 800);
  await b.goto("#/library"); await sleep(300);
  const c0 = count();
  await b.ev("document.activeElement.blur(); window.scrollTo(0,0)");
  const nt = await tabTo(/New template/); console.log("reached", nt); await b.press("Enter"); await sleep(500);
  console.log("on", await b.ev("location.hash"));
  await tabTo(/name/); await b.type("kbd"); 
  await tabTo(/cm=true/); await b.type("typed by keyboard");
  await b.press("Tab"); // leaves CM?
  console.log("after Tab out of description CM:", await label());
  await tabTo(/Add a variable/); await b.press(" "); await sleep(300);
  console.log("after add var:", await label());
  await tabTo(/name of variable 1/); await b.type("kv");
  await b.press("Tab"); console.log("next:", await label()); await b.type("kval");
  await tabTo(/Add a file/); await b.press("Enter"); await sleep(300);
  await tabTo(/target of file 1/); await b.type("kbd.md");
  await tabTo(/merge type of file 1/); for (const k of ["ArrowDown"]) await b.press(k);
  console.log("select now:", await b.ev("document.querySelector('[aria-label=\"merge type of file 1\"]').value"));
  await tabTo(/render file 1/); await b.press(" ");
  await tabTo(/content of file 1/); await b.type("# kbd {{ kv }}");
  const tabs = []; for (let i = 0; i < 8; i++) { await b.press("Tab"); tabs.push(await label()); } console.log("tab order after content:", tabs.join(" -> "));
  { let found = false; try { await tabTo(/^BUTTON\|(Write|Preview)/, 40, true); found = true; } catch {} assert(found, "P: Write/Preview reachable by Shift+Tab from the .md content (they sit above it)"); }
  await tabTo(/^BUTTON\|Save/, 40); await b.press("Enter"); await sleep(900);
  console.log("kbd saved:", await b.ev("location.hash"), "commits +", count() - c0);
  assert(count() === c0 + 1, "P: keyboard-only create = one commit");
  console.log(git(root, "show", "HEAD:local/templates/kbd/template.toml"));
  console.log("CSP:", JSON.stringify(await b.csp()));
} catch (e) { console.log("ERR", e.message.slice(0,600)); await b.shot(shots + "/err5.png").catch(()=>{}); } finally { b.close(); console.log("FAILS", failed()); process.exit(0); }
