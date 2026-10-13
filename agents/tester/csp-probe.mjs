// Loads the served page in headless Chrome and prints every Log entry in full, plus the CSP header.
// Usage: node csp-probe.mjs <root made by m4-setup.sh> <ctxm>
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const [root, ctxm] = process.argv.slice(2);
const env = { PATH: process.env.PATH, HOME: join(root, "home"), CTXM_LIBRARY: join(root, "lib") };
const server = spawn(ctxm, ["serve", "--port", "0"], { env, stdio: ["ignore", "pipe", "pipe"] });
const address = await new Promise((r) => {
  let b = "";
  server.stdout.on("data", (d) => {
    b += d;
    const m = b.match(/http:\/\/\S+/);
    if (m) r(m[0]);
  });
});
const profile = mkdtempSync(join(tmpdir(), "cspchrome-"));
const chrome = spawn("google-chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const wsUrl = await new Promise((r) => {
  let b = "";
  chrome.stderr.on("data", (d) => {
    b += d;
    const m = b.match(/DevTools listening on (ws:\S+)/);
    if (m) r(m[1]);
  });
});
const ws = new WebSocket(wsUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const pending = new Map();
const events = [];
ws.onmessage = (m) => {
  const g = JSON.parse(m.data);
  if (g.id && pending.has(g.id)) {
    pending.get(g.id)(g.result);
    pending.delete(g.id);
  } else if (g.method) events.push(g);
};
const send = (method, params = {}, sessionId) =>
  new Promise((r) => {
    const i = ++id;
    pending.set(i, r);
    ws.send(JSON.stringify({ id: i, method, params, sessionId }));
  });
const { targetId } = await send("Target.createTarget", { url: "about:blank" });
const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
const page = (m, p) => send(m, p, sessionId);
await page("Log.enable");
await page("Network.enable");
await page("Page.enable");
await page("Page.navigate", { url: address });
await new Promise((r) => setTimeout(r, 3000));
for (const e of events) {
  if (e.method === "Log.entryAdded") console.log(JSON.stringify(e.params.entry, null, 1).slice(0, 1200));
  if (e.method === "Network.responseReceived" && e.params.type === "Document") {
    const h = e.params.response.headers;
    console.log("CSP:", h["content-security-policy"] || h["Content-Security-Policy"]);
  }
}
ws.close();
chrome.kill();
server.kill();
process.exit(0);
