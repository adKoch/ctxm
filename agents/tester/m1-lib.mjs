// Shared helpers for the 0.2 milestone 1 browser tests (node 24, no packages).
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export async function start(root, ctxm) {
  const env = { PATH: process.env.PATH, HOME: join(root, "home"), CTXM_LIBRARY: join(root, "lib") };
  const server = spawn(ctxm, ["serve", "--port", "0"], { env, stdio: ["ignore", "pipe", "pipe"] });
  const address = await new Promise((resolve) => {
    let buf = "";
    server.stdout.on("data", (d) => { buf += d; const m = buf.match(/http:\/\/\S+/); if (m) resolve(m[0]); });
  });
  const profile = mkdtempSync(join(tmpdir(), "m1chrome-"));
  const chrome = spawn("google-chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--window-size=1280,900", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const wsUrl = await new Promise((resolve) => {
    let buf = "";
    chrome.stderr.on("data", (d) => { buf += d; const m = buf.match(/DevTools listening on (ws:\S+)/); if (m) resolve(m[1]); });
  });
  const ws = new WebSocket(wsUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0; const pending = new Map(); const events = [];
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && pending.has(msg.id)) { const { resolve, reject } = pending.get(msg.id); pending.delete(msg.id); msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result); }
    else if (msg.method) { events.push(msg); if (msg.method === "Page.javascriptDialogOpening") { console.log("  dialog:", msg.params.type, JSON.stringify(msg.params.message)); send("Page.handleJavaScriptDialog", { accept: true }, sessionId); } }
  };
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => { const i = ++id; pending.set(i, { resolve, reject }); ws.send(JSON.stringify({ id: i, method, params, sessionId })); });
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  const page = (m, p) => send(m, p, sessionId);
  await page("Log.enable"); await page("Runtime.enable"); await page("Page.enable");
  await page("Page.addScriptToEvaluateOnNewDocument", { source: `window.__csp=[];document.addEventListener('securitypolicyviolation',e=>window.__csp.push(e.violatedDirective+' | '+e.blockedURI+' | '+(e.sample||'')));` });
  const ev = async (expr) => {
    const r = await page("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails).slice(0, 400));
    return r.result.value;
  };
  const text = () => ev("document.body.innerText");
  const waitFor = async (expr, what) => { for (let i = 0; i < 60; i++) { if (await ev(expr)) return; await sleep(100); } throw new Error("timeout: " + what + "\n" + (await text()).slice(0, 500)); };
  const click = async (label, scope = "document") => {
    await waitFor(`(()=>{const b=[...${scope}.querySelectorAll('button,a')].find(b=>b.textContent.trim()===${JSON.stringify(label)}||b.getAttribute('aria-label')===${JSON.stringify(label)});if(!b)return false;b.click();return true})()`, "click " + label);
    await sleep(300);
  };
  const goto = async (url) => { await page("Page.navigate", { url: "about:blank" }); await sleep(100); await page("Page.navigate", { url }); await sleep(700); };
  const stop = () => { try { ws.close(); } catch {} chrome.kill(); server.kill(); };
  const size = (w, h, mobile = false) => page("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile });
  const scheme = (s) => page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: s }] });
  const key = async (k, code, vk, extra = {}) => { await page("Input.dispatchKeyEvent", { type: "keyDown", key: k, code, windowsVirtualKeyCode: vk, ...extra }); await page("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, windowsVirtualKeyCode: vk }); };
  return { address, ev, text, waitFor, click, goto, stop, size, scheme, page, key, events };
}
export const CONTRAST = `(()=>{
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
