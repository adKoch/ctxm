// Milestone 4 browser check (node 24, no packages). Usage: node m4-browser.mjs <root> <ctxm> <outdir>
// <root> was made by m4-setup.sh. Drives headless Chrome over the DevTools protocol against `ctxm serve`.
import { spawn, execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [root, ctxm, out] = process.argv.slice(2);
const env = { PATH: process.env.PATH, HOME: join(root, "home"), CTXM_LIBRARY: join(root, "lib") };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (...a) => console.log(...a);

// --- server
const server = spawn(ctxm, ["serve", "--port", "0"], { env, stdio: ["ignore", "pipe", "pipe"] });
const address = await new Promise((resolve) => {
  let buf = "";
  server.stdout.on("data", (d) => {
    buf += d;
    const m = buf.match(/http:\/\/\S+/);
    if (m) resolve(m[0]);
  });
});
log("SERVER", address);

// --- chrome
const profile = mkdtempSync(join(tmpdir(), "m4chrome-"));
const chrome = spawn("google-chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--window-size=1400,1000", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const wsUrl = await new Promise((resolve) => {
  let buf = "";
  chrome.stderr.on("data", (d) => {
    buf += d;
    const m = buf.match(/DevTools listening on (ws:\S+)/);
    if (m) resolve(m[1]);
  });
});
const ws = new WebSocket(wsUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const pending = new Map();
const events = [];
ws.onmessage = (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && pending.has(msg.id)) {
    const { resolve, reject } = pending.get(msg.id);
    pending.delete(msg.id);
    msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result);
  } else if (msg.method) events.push(msg);
};
const send = (method, params = {}, sessionId) =>
  new Promise((resolve, reject) => {
    const i = ++id;
    pending.set(i, { resolve, reject });
    ws.send(JSON.stringify({ id: i, method, params, sessionId }));
  });
const { targetId } = await send("Target.createTarget", { url: "about:blank" });
const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
const page = (m, p) => send(m, p, sessionId);
await page("Log.enable");
await page("Runtime.enable");
await page("Page.enable");
await page("Page.addScriptToEvaluateOnNewDocument", {
  source: `window.__csp=[];document.addEventListener('securitypolicyviolation',e=>window.__csp.push(e.violatedDirective+' | '+e.blockedURI+' | '+(e.sample||'')));`,
});
const ev = async (expr) => {
  const r = await page("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails).slice(0, 400));
  return r.result.value;
};
const text = () => ev("document.body.innerText");
const waitFor = async (expr, what) => {
  for (let i = 0; i < 100; i++) {
    if (await ev(expr)) return;
    await sleep(100);
  }
  throw new Error("timeout: " + what + "\n" + (await text()));
};
const clickText = async (label, scope = "document") => {
  const js = `(()=>{const b=[...${scope}.querySelectorAll('button,a')].find(b=>b.textContent.trim()===${JSON.stringify(label)}||b.getAttribute('aria-label')===${JSON.stringify(label)});if(!b)return false;b.click();return true})()`;
  await waitFor(js, "click " + label);
  await sleep(250);
};
const key = (type, extra = {}) =>
  page("Input.dispatchKeyEvent", { type, key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, ...extra });
const typeLines = async (lines) => {
  for (let i = 0; i < lines.length; i++) {
    if (i > 0) {
      await key("keyDown", { text: "\r" });
      await key("keyUp");
    }
    if (lines[i]) await page("Input.insertText", { text: lines[i] });
  }
};
const shot = async (name) => {
  const r = await page("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(out, name + ".png"), Buffer.from(r.data, "base64"));
};
const show = async (title) => {
  log("\n=== " + title + " ===");
  log(await text());
};

if (process.env.INSERT) {
  // Repeat: select all in each conflicted file's merge view and insert multi-line text in one go (like a paste).
  try {
    for (const f of ["win.txt", "tabs.txt", "CLAUDE.md"]) {
      for (let n = 0; n < 4; n++) {
        await page("Page.navigate", { url: address });
        await waitFor("!!document.querySelector('nav')", "app");
        await clickText("Projects");
        const game = await ev("[...document.querySelectorAll('button.link')].map(b=>b.textContent.trim()).find(p=>p.endsWith('/game'))");
        await clickText(game);
        await clickText("resolve " + f);
        await waitFor("!!document.querySelector('.cm-merge-a .cm-content')", "merge view");
        await sleep(300);
        await ev("document.querySelector('.cm-merge-a .cm-content').focus()");
        await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
        await page("Input.insertText", { text: "one\ntwo\nthree\n" });
        await sleep(300);
        log(f, n, JSON.stringify(await ev("[...document.querySelectorAll('.cm-merge-a .cm-line')].map(l=>l.textContent)")));
      }
    }
  } catch (e) {
    log("FAILED", e.message);
  }
  chrome.kill();
  server.kill();
  process.exit(0);
}

try {
  await page("Page.navigate", { url: address });
  await waitFor("!!document.querySelector('nav')", "app loaded");
  await ev("document.body.setAttribute('style','color:red')");
  await sleep(200);
  log("CONTROL (expects style-src-attr):", JSON.stringify(await ev("window.__csp")));
  await ev("document.body.removeAttribute('style');window.__csp.length=0");
  const hdr = await ev("fetch(location.pathname.split('#')[0]).then(r=>[...r.headers].map(h=>h.join(': ')).join('\\n'))");
  log("HEADERS:\n" + hdr);
  await show("library");
  await shot("01-library");
  await clickText("rust");
  await show("template rust");
  const buttons = await ev("[...document.querySelectorAll('button')].map(b=>b.textContent.trim())");
  log("buttons:", JSON.stringify(buttons));
  if (buttons.includes("Preview")) {
    await clickText("Preview");
    await show("preview");
    await shot("02-preview");
  }
  // compose
  await clickText("Compose");
  await show("compose");
  // projects
  await clickText("Projects");
  await show("projects");
  await shot("03-projects");
  const projectButtons = await ev("[...document.querySelectorAll('button.link')].map(b=>b.textContent.trim())");
  log("project buttons:", JSON.stringify(projectButtons));
  const site = projectButtons.find((p) => p.endsWith("/site"));
  const game = projectButtons.find((p) => p.endsWith("/game"));
  await clickText(site);
  await show("site status");
  await clickText("Local diff");
  await show("site local diff");
  await shot("04-site-local-diff");
  await clickText("Back");
  await clickText("Incoming changes");
  await show("site incoming");
  await clickText("Projects");
  await clickText(game);
  await show("game status");
  await shot("05-game-status");
  await clickText("Incoming changes");
  await show("game incoming");
  await clickText("Back");
  await clickText("Local diff");
  await show("game local diff");
  await clickText("Back");

  // --- resolve win.txt (CRLF)
  await clickText("resolve win.txt");
  await waitFor("!!document.querySelector('.cm-merge-a .cm-content')", "merge view");
  await sleep(500);
  await shot("06-merge-win");
  log("\nMERGE VIEW win.txt text A:", JSON.stringify(await ev("document.querySelector('.cm-merge-a .cm-content').innerText")));
  log("MERGE VIEW text B:", JSON.stringify(await ev("document.querySelector('.cm-merge-b .cm-content').innerText")));
  log("layout:", JSON.stringify(await ev(`(()=>{const r=s=>{const e=document.querySelector(s);if(!e)return null;const b=e.getBoundingClientRect();return [Math.round(b.x),Math.round(b.y),Math.round(b.width),Math.round(b.height)]};return {merge:r('.merge'),a:r('.cm-merge-a'),b:r('.cm-merge-b'),gutterA:r('.cm-merge-a .cm-gutters'),spacers:document.querySelectorAll('.cm-merge-spacer,.cm-deletedChunk').length,changed:document.querySelectorAll('.cm-changedLine').length,revert:document.querySelectorAll('.cm-merge-revert button').length,tab:getComputedStyle(document.querySelector('.cm-merge-a .cm-content')).tabSize}})()`)));
  // edit: replace all with content (LF typed; the file is CRLF)
  await ev("document.querySelector('.cm-merge-a .cm-content').focus()");
  await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
  await typeLines(["one", "two RESOLVED", "three", ""]);
  await sleep(300);
  await shot("07-merge-win-edited");
  await clickText("Review the resolution");
  await show("review win.txt");
  await shot("08-review-win");
  await clickText("Confirm and resolve");
  await show("after resolve win.txt");
  await shot("09-after-win");

  // --- resolve tabs.txt with the revert arrow (template's side)
  await clickText("resolve tabs.txt");
  await waitFor("!!document.querySelector('.cm-merge-a .cm-content')", "merge view");
  await sleep(500);
  await shot("10-merge-tabs");
  log("tabs layout:", JSON.stringify(await ev(`(()=>{const c=document.querySelector('.cm-merge-a .cm-content');return {tab:getComputedStyle(c).tabSize,text:c.innerText,revert:document.querySelectorAll('.cm-merge-revert button').length,undoKey:null}})()`)));
  // take the template's side of every chunk, then remove nothing else
  const clicked = await ev(`(()=>{const bs=[...document.querySelectorAll('.cm-merge-revert button')];bs.reverse().forEach(b=>b.dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true,button:0})));return bs.length})()`);
  log("clicked revert arrows:", clicked);
  await sleep(300);
  log("A after revert:", JSON.stringify(await ev("document.querySelector('.cm-merge-a .cm-content').innerText")));
  await shot("11-merge-tabs-reverted");
  await clickText("Review the resolution");
  await show("review tabs.txt");
  await clickText("Confirm and resolve");
  await show("after resolve tabs.txt");

  // --- CLAUDE.md : first a stale review: change the file on disk between review and confirm
  await clickText("resolve CLAUDE.md");
  await waitFor("!!document.querySelector('.cm-merge-a .cm-content')", "merge view");
  await sleep(400);
  await ev("document.querySelector('.cm-merge-a .cm-content').focus()");
  await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
  await typeLines(["# Rules", "", "Be merged.", ""]);
  await sleep(200);
  await clickText("Review the resolution");
  writeFileSync(join(root, "game", "CLAUDE.md"), "changed behind the page\n");
  await clickText("Confirm and resolve");
  await show("stale confirm (file changed after review)");
  await shot("12-stale");
  log("buttons:", JSON.stringify(await ev("[...document.querySelectorAll('button')].map(b=>b.textContent.trim())")));

  await clickText("Review again");
  await show("review again");
  await clickText("Confirm and resolve");
  await show("after resolve CLAUDE.md");

  log("\nCSP VIOLATIONS:", JSON.stringify(await ev("window.__csp")));
  const entries = events.filter((e) => e.method === "Log.entryAdded").map((e) => `${e.params.entry.source}/${e.params.entry.level}: ${e.params.entry.text} ${e.params.entry.url || ""}`);
  log("LOG ENTRIES:\n" + entries.join("\n"));
} catch (e) {
  log("FAILED", e.message);
  await shot("failed").catch(() => {});
} finally {
  try { chrome.kill(); } catch {}
  try { server.kill(); } catch {}
  ws.close();
}
