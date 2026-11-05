// Milestone 2 (0.4) browser driver lib (node 24, no packages): ctxm serve + headless Chrome over CDP.
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export async function start(root, ctxm, width = 1280) {
  const env = { PATH: process.env.PATH, HOME: join(root, "home"), CTXM_LIBRARY: join(root, "lib"), GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@t", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@t" };
  const server = spawn(ctxm, ["serve", "--port", "0"], { env, stdio: ["ignore", "pipe", "pipe"] });
  const address = await new Promise((resolve) => { let b = ""; server.stdout.on("data", (d) => { b += d; const m = b.match(/http:\/\/\S+/); if (m) resolve(m[0]); }); });
  const profile = mkdtempSync(join(tmpdir(), "m2chrome-"));
  const chrome = spawn("google-chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--window-size=1400,1000", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const wsUrl = await new Promise((resolve) => { let b = ""; chrome.stderr.on("data", (d) => { b += d; const m = b.match(/DevTools listening on (ws:\S+)/); if (m) resolve(m[1]); }); });
  const ws = new WebSocket(wsUrl); await new Promise((r) => (ws.onopen = r));
  let id = 0; const pending = new Map(); const events = [];
  ws.onmessage = (m) => { const msg = JSON.parse(m.data); if (msg.id && pending.has(msg.id)) { const { resolve, reject } = pending.get(msg.id); pending.delete(msg.id); msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result); } else if (msg.method) { events.push(msg); if (msg.method === "Page.javascriptDialogOpening") { dialogs.push(msg.params); if (dialogMode.accept !== null) send("Page.handleJavaScriptDialog", { accept: dialogMode.accept }, sessionId); } } };
  const dialogs = []; const dialogMode = { accept: null };
  const send = (method, params = {}, sid) => new Promise((resolve, reject) => { const i = ++id; pending.set(i, { resolve, reject }); ws.send(JSON.stringify({ id: i, method, params, sessionId: sid })); });
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  const page = (m, p) => send(m, p, sessionId);
  await page("Log.enable"); await page("Runtime.enable"); await page("Page.enable");
  await page("Page.addScriptToEvaluateOnNewDocument", { source: `window.__csp=[];document.addEventListener('securitypolicyviolation',e=>window.__csp.push(e.violatedDirective+' | '+e.blockedURI+' | '+(e.sample||'')));` });
  const setSize = (w, h = 900) => page("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  await setSize(width);
  const ev = async (expr) => { const r = await page("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails).slice(0, 500)); return r.result.value; };
  const text = () => ev("document.body.innerText");
  const waitFor = async (expr, what) => { for (let i = 0; i < 60; i++) { if (await ev(expr)) return; await sleep(100); } throw new Error("timeout: " + what + "\n" + (await text())); };
  const click = async (label, scope = "document") => { const js = `(()=>{const b=[...${scope}.querySelectorAll('button,a')].find(b=>b.textContent.trim()===${JSON.stringify(label)}||b.getAttribute('aria-label')===${JSON.stringify(label)});if(!b)return false;b.click();return true})()`; await waitFor(js, "click " + label); await sleep(200); };
  let loaded = false;
  const goto = async (hash = "") => { if (!loaded) { await page("Page.navigate", { url: address }); loaded = true; await sleep(300); await waitFor("!!document.querySelector('nav')", "app"); } if (hash) { await ev(`location.hash=${JSON.stringify(hash)}`); await sleep(300); } };
  const press = async (k, o = {}) => { const map = { Tab: 9, Enter: 13, Escape: 27, " ": 32, ArrowDown: 40, Backspace: 8, Delete: 46 }; const base = { key: k, code: k.length === 1 ? "Key" + k.toUpperCase() : k, windowsVirtualKeyCode: map[k] || k.toUpperCase().charCodeAt(0), ...o }; if (k === "Enter") base.text = "\r"; if (k.length === 1) base.text = o.shift ? k.toUpperCase() : k; await page("Input.dispatchKeyEvent", { type: k === "Escape" ? "rawKeyDown" : "keyDown", ...base, ...(k === "Escape" ? { unmodifiedText: "" } : {}) }); await page("Input.dispatchKeyEvent", { type: "keyUp", ...base }); await sleep(60); };
  const type = (t) => page("Input.insertText", { text: t });
  const focus = (sel) => ev(`(document.querySelector(${JSON.stringify(sel)})||{focus(){throw new Error('no '+${JSON.stringify(sel)})}}).focus()`);
  const shot = async (p) => { const r = await page("Page.captureScreenshot", { format: "png" }); writeFileSync(p, Buffer.from(r.data, "base64")); };
  const csp = () => ev("window.__csp");
  const close = () => { try { chrome.kill(); server.kill(); } catch {} };
  return { address, ev, text, waitFor, click, goto, press, type, focus, shot, csp, page, setSize, dialogs, dialogMode, events, close, server, chrome, profile };
}
import { execFileSync } from "node:child_process";
export const git = (root, ...a) => execFileSync("git", ["-C", join(root, "lib"), ...a], { encoding: "utf8" });
export function tools(b) {
  const { ev, press, type, page, sleep: _s } = b;
  const setField = async (sel, text) => { await b.focus(sel); await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] }); if (text === "") await b.press("Backspace"); else await type(text); await sleep(60); };
  const typeLines = async (lines) => { for (let i = 0; i < lines.length; i++) { if (i > 0) await press("Enter"); if (lines[i]) await type(lines[i]); } };
  const setCM = async (label, lines) => { await b.focus(`[aria-label=${JSON.stringify(label)}]`); await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] }); await page("Input.dispatchKeyEvent", { type: "keyDown", key: "Delete", code: "Delete", windowsVirtualKeyCode: 46 }); await typeLines(lines); await sleep(100); };
  const setSelect = (label, v) => ev(`(()=>{const s=document.querySelector('[aria-label=${JSON.stringify(label)}]');s.value=${JSON.stringify(v)};s.dispatchEvent(new Event('change',{bubbles:true}));s.dispatchEvent(new Event('input',{bubbles:true}))})()`);
  const check = (label, on) => ev(`(()=>{const c=document.querySelector('[aria-label=${JSON.stringify(label)}]');if(c.checked!==${on})c.click()})()`);
  return { setField, typeLines, setCM, setSelect, check };
}
let fails = 0;
export const assert = (ok, msg) => { console.log((ok ? "PASS " : "FAIL ") + msg); if (!ok) fails++; };
export const failed = () => fails;
