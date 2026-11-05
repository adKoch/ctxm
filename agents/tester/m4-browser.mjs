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
  } else if (msg.method) { events.push(msg); if (msg.method === "Page.javascriptDialogOpening") send("Page.handleJavaScriptDialog", { accept: true }, sessionId); }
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
  if (label === "Back") { await ev("history.back()"); await sleep(300); await ev("(()=>{const d=document.querySelector('dialog[open]');const b=d&&[...d.querySelectorAll('button')].find(x=>x.textContent.trim()==='Leave without saving');if(b)b.click()})()"); await sleep(300); return; } // 0.2: the UI has no Back button of its own
  const js = `(()=>{const b=[...${scope}.querySelectorAll('button,a')].find(b=>b.textContent.trim()===${JSON.stringify(label)}||b.getAttribute('aria-label')===${JSON.stringify(label)});if(!b)return false;b.click();return true})()`;
  await waitFor(js, "click " + label);
  await sleep(250);
  await ev("(()=>{const d=document.querySelector('dialog[open]');const b=d&&[...d.querySelectorAll('button')].find(x=>x.textContent.trim()==='Leave without saving');if(b)b.click()})()"); await sleep(150); // 0.4: leaving a dirty screen asks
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
      for (let n = 0; n < Number(process.env.REPEAT || 4); n++) {
        await page("Page.navigate", { url: address });
        await waitFor("!!document.querySelector('nav')", "app");
        await clickText("Projects");
        const game = await ev("[...document.querySelectorAll('main section.card button, main section.card a')].map(b=>b.textContent.trim()).find(p=>p.endsWith('/game'))");
        await clickText(game);
        await clickText("resolve " + f);
        await waitFor("!!document.querySelector('.cm-merge-a .cm-content')", "merge view");
        await sleep(300);
        await ev("document.querySelector('.cm-merge-a .cm-content').focus()");
        await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
        if (process.env.INSERT === "paste") {
          await ev(`(()=>{const dt=new DataTransfer();dt.setData('text/plain','one\\ntwo\\nthree\\n');document.querySelector('.cm-merge-a .cm-content').dispatchEvent(new ClipboardEvent('paste',{clipboardData:dt,bubbles:true,cancelable:true}))})()`);
        } else if (process.env.INSERT === "native") {
          // the real clipboard and the browser's own paste command
          await page("Browser.grantPermissions", { permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"], origin: new URL(address).origin }).catch(() => {});
          await ev("navigator.clipboard.writeText('one\\ntwo\\nthree\\n').then(()=>true)");
          await page("Input.dispatchKeyEvent", { type: "keyDown", key: "v", code: "KeyV", commands: ["paste"] });
        } else {
          await page("Input.insertText", { text: "one\ntwo\nthree\n" });
        }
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

if (process.env.MORE) {
  const raw = /[‮​]/;
  const nbsp = / /;
  const buttonsText = () => ev("[...document.querySelectorAll('button')].map(b=>b.textContent.trim()+'|'+(b.getAttribute('aria-label')||''))");
  try {
    await page("Page.navigate", { url: address });
    await waitFor("!!document.querySelector('nav')", "app loaded");
    // 1. preview flattened
    await clickText("rust");
    await clickText("Preview flattened");
    await show("preview flattened rust");
    await shot("20-preview");
    // 2. compose: link, copy, refusals
    const compose = async (name, join, sources) => {
      await clickText("Compose");
      await ev(`document.querySelector('input[name=name]').focus()`);
      await page("Input.insertText", { text: name });
      for (const s of sources) await clickText("add " + s);
      // TSK-073: "link" now means every source's own Follow toggle on; "copy" leaves them off (the default)
      if (join === "link") await ev(`[...document.querySelectorAll('input[type=checkbox]')].forEach(c=>c.click())`);
      await clickText("Review");
      await show(`compose ${join} ${JSON.stringify(name)} review`);
      await clickText("Store the template");
      await sleep(400);
      await show(`compose ${join} ${JSON.stringify(name)} result`);
    };
    await compose("combo-link", "link", ["rust", "hostile"]);
    await shot("21-compose-link");
    await compose("combo-copy", "copy", ["hostile", "rust"]);
    await compose(".git", "copy", ["rust"]);
    await clickText("Compose");
    await compose("rust", "link", ["hostile"]);
    await compose("a b/../c", "link", ["rust"]);
    await clickText("Library");
    await show("library after composing");
    // 3. hostile names
    await clickText("Projects");
    await show("projects (hostile path)");
    const text1 = await text();
    log("RAW hostile characters in the projects page text:", raw.test(text1));
    const links = await ev("[...document.querySelectorAll('main section.card button, main section.card a')].map(b=>b.textContent.trim())");
    const hostile = links.find((p) => !p.endsWith("/game") && !p.endsWith("/site"));
    log("project links:", JSON.stringify(links), "-> picked", JSON.stringify(hostile));
    await shot("22-projects-hostile");
    await clickText(hostile);
    await show("hostile project status");
    log("RAW RLO/ZWSP in status:", raw.test(await text()), "| NBSP present:", nbsp.test(await text()));
    await shot("23-hostile-status");
    const resolveLabel = await ev("[...document.querySelectorAll('button')].map(b=>b.getAttribute('aria-label')||'').find(l=>l.startsWith('resolve '))");
    log("resolve button label:", JSON.stringify(resolveLabel));
    await clickText("Local diff");
    await show("hostile local diff");
    await clickText("Back");
    await clickText("Incoming changes");
    await show("hostile incoming");
    await clickText("Back");
    await clickText(resolveLabel);
    await waitFor("!!document.querySelector('.cm-merge-a .cm-content')", "merge view");
    await sleep(500);
    await shot("24-hostile-merge");
    log("heading:", JSON.stringify(await ev("document.querySelector('h2').innerText")), "RAW:", raw.test(await ev("document.querySelector('h2').innerText")));
    log("editor A raw chars present in DOM text:", raw.test(await ev("document.querySelector('.cm-merge-a .cm-content').textContent")),
      "| special-char placeholders:", await ev("document.querySelectorAll('.cm-specialChar').length"));
    log("A lines:", JSON.stringify(await ev("[...document.querySelectorAll('.cm-merge-a .cm-line')].map(l=>l.textContent)")));
    await ev("document.querySelector('.cm-merge-a .cm-content').focus()");
    await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
    await typeLines(["line", "fixed", ""]);
    await clickText("Review the resolution");
    await show("hostile review");
    log("RAW RLO/ZWSP in review:", raw.test(await text()), "| NBSP present:", nbsp.test(await text()));
    await clickText("Confirm and resolve");
    await show("hostile after resolve");
    log("RAW in result page:", raw.test(await text()));
    log("\nCSP VIOLATIONS:", JSON.stringify(await ev("window.__csp")));
    log("LOG ENTRIES:\n" + events.filter((e) => e.method === "Log.entryAdded").map((e) => `${e.params.entry.source}/${e.params.entry.level}: ${e.params.entry.text.slice(0, 160)} ${e.params.entry.url || ""}`).join("\n"));
  } catch (e) {
    log("FAILED", e.message);
    await shot("failed-more").catch(() => {});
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
  const projectButtons = await ev("[...document.querySelectorAll('main section.card button, main section.card a')].map(b=>b.textContent.trim())");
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
