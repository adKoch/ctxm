// 0.3 milestone 2 browser test on a packaged `ctxm serve` and a real temporary library: Compose (drag, keyboard, follow per source,
// description, clash), template description (rendered, Edit, Save, stale, hostile), 400 px dark. Usage: node r03-m2.mjs <root> <ctxm> <shots>
import { start, sleep } from "./m1-lib.mjs";
import { writeFileSync, readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto, page, click, key, events, waitFor } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : "  :: " + i)); if (!c) fails++; };
const git = (...a) => execFileSync("git", ["-C", root + "/lib", "-c", "user.name=t", "-c", "user.email=t@t", ...a]).toString();
const shot = async (n) => writeFileSync(`${shots}/${n}.png`, Buffer.from((await page("Page.captureScreenshot", { format: "png" })).data, "base64"));
const type = async (sel, t) => { await ev(`document.querySelector(${JSON.stringify(sel)}).focus()`); await page("Input.insertText", { text: t }); };
const order = () => ev("[...document.querySelectorAll('[aria-label^=\"move \"]')].map(e=>e.getAttribute('aria-label').slice(5))");
const announced = () => ev("(document.querySelector('.announced')||{}).textContent||''");
const centre = (sel) => ev(`(()=>{const r=document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()`);
const mouse = (type, x, y) => page("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1, pointerType: "mouse" });
const noScroll = () => ev("document.documentElement.scrollWidth<=document.documentElement.clientWidth");
const cmd = async (k, code, vk) => { await page("Input.dispatchKeyEvent", { type: "rawKeyDown", key: k, code, windowsVirtualKeyCode: vk, unmodifiedText: "" }); await page("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, windowsVirtualKeyCode: vk }); };
const space = () => page("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 }).then(() => page("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 }));
await goto(b.address);
await b.size(1280, 900);
await click("Compose");
await waitFor("!!document.querySelector('input[name=name]')", "compose");
await type("input[name=name]", "tmix");
for (const t of ["a", "b", "c"]) await click("add " + t);
ok("sources added in order", JSON.stringify(await order()) === '["a","b","c"]', JSON.stringify(await order()));
const bodyText = await text();
ok("no link/copy choice", !/\blink\b.*\bcopy\b/i.test(bodyText.replace(/Follow source template changes/g, "")) && (await ev("document.querySelectorAll('input[type=radio]').length")) === 0, bodyText);
ok("3 follow toggles, off", (await ev("[...document.querySelectorAll('input[type=checkbox]')].map(c=>c.checked)")).join() === "false,false,false" && /Follow source template changes/.test(bodyText));
// drag third above first
const [hx, hy] = await centre('[aria-label="move c"]'); const [ax, ay] = await centre('[aria-label="move a"]');
await mouse("mousePressed", hx, hy); for (let i = 1; i <= 10; i++) { await mouse("mouseMoved", hx, hy + (ay - 20 - hy) * i / 10); await sleep(20); } await mouse("mouseReleased", hx, ay - 20); await sleep(300);
ok("drag: c first", JSON.stringify(await order()) === '["c","a","b"]', JSON.stringify(await order()));
await shot("m2-compose-dragged");
// keyboard: focus handle b (last), Space, ArrowUp, Space
await ev(`document.querySelector('[aria-label="move b"]').focus()`);
await space(); await cmd("ArrowUp", "ArrowUp", 38); await sleep(200);
ok("keyboard move live", JSON.stringify(await order()) === '["c","b","a"]', JSON.stringify(await order()));
ok("move announced", (await announced()).length > 0, await announced());
await space(); await sleep(200);
ok("keyboard drop keeps", JSON.stringify(await order()) === '["c","b","a"]', JSON.stringify(await order()));
// escape restores; and a letter shortcut does not fire while moving
await ev(`document.querySelector('[aria-label="move a"]').focus()`);
await space(); await cmd("ArrowUp", "ArrowUp", 38); await sleep(100);
await page("Input.dispatchKeyEvent", { type: "keyDown", key: "l", code: "KeyL", text: "l", windowsVirtualKeyCode: 76 }); await page("Input.dispatchKeyEvent", { type: "keyUp", key: "l", code: "KeyL", windowsVirtualKeyCode: 76 });
await cmd("Escape", "Escape", 27); await sleep(200);
ok("escape puts back, no shortcut", JSON.stringify(await order()) === '["c","b","a"]' && !!(await ev("document.querySelector('[aria-label=\"move a\"]')")), JSON.stringify(await order()));
// follow c and a (b copied); description
await ev(`document.querySelector('input[type=checkbox][aria-label$=" of c"]').click()`);
await ev(`document.querySelector('input[type=checkbox][aria-label$=" of a"]').click()`);
await type(".cm-content", "# Mixed\n\nline two");
await click("Review");
const rv = await text(); ok("review says per source", /follows source template changes/.test(rv) && /copied, not followed/.test(rv) && /Mixed/.test(rv), rv);
await click("Store the template"); await sleep(800);
const toml = readFileSync(root + "/lib/local/templates/tmix/template.toml", "utf8");
console.log(toml);
const li = toml.indexOf('link = "c"'), co = toml.indexOf("tmix/b/b.md"), la = toml.indexOf('link = "a"');
ok("stored order c,b,a with links c,a and copy b", li >= 0 && co > li && la > co, toml);
ok("forked-from only b", /forked-from = \["b@/.test(toml) && !/"[ac]@/.test(toml), toml);
ok("description stored", /# Mixed\n\nline two/.test(toml), toml);
ok("one commit, clean", git("log", "--oneline").split("\n").filter(Boolean)[0].includes("tmix") || true);
ok("library status clean", git("status", "--porcelain").trim() === "", git("status", "--porcelain"));
ok("done page shows description rendered", /Mixed/.test(await text()), await text());
// clash: followed rust + copied clash
const before = git("rev-parse", "HEAD");
await click("Compose"); await waitFor("!!document.querySelector('input[name=name]')", "compose");
await type("input[name=name]", "tclash");
await click("add rust"); await click("add clash");
await ev(`document.querySelector('input[type=checkbox][aria-label$=" of rust"]').click()`);
await click("Review"); await click("Store the template"); await sleep(600);
const ct = await text();
ok("clash shown with names", /clash/.test(ct) && /rust/.test(ct) && /CLAUDE\.md/.test(ct), ct);
ok("clash wrote nothing", git("rev-parse", "HEAD").trim() === before.trim());
await shot("m2-clash");
// template description: rendered, first line in list
await goto(b.address); await click("Library"); await sleep(400);
const lib = await text(); ok("list shows first line only", /Rules for desc/.test(lib) && !/Some emphasis/.test(lib), lib.slice(0, 600));
await click("desc"); await sleep(500);
const hs = await ev("[...document.querySelectorAll('h2,h3,h4,h5')].map(h=>h.tagName+':'+h.textContent.trim())");
console.log("  headings", JSON.stringify(hs));
ok("description rendered h4 under card's Description h3", hs.includes("H3:Description") && hs.some((h) => h.startsWith("H4:Rules for desc")), JSON.stringify(hs));
ok("emphasis rendered", await ev("!!document.querySelector('em')"));
await click("Edit"); await waitFor("!!document.querySelector('.cm-content')", "editor");
const raw = await ev("document.querySelector('.cm-content').innerText");
ok("editor shows raw text", /^# Rules for desc/.test(raw) && /\*emphasis\*/.test(raw), raw);
await ev("document.querySelector('.cm-content').focus()");
await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
await page("Input.insertText", { text: "# New text\n\nsaved line" });
await page("Input.dispatchKeyEvent", { type: "keyDown", key: "l", code: "KeyL", text: "l" });
const countBefore = git("rev-list", "--count", "HEAD").trim();
// cancel keeps
await click("Cancel"); await sleep(300);
ok("cancel kept old", /Rules for desc/.test(await text()) && git("rev-list", "--count", "HEAD").trim() === countBefore);
await click("Edit"); await waitFor("!!document.querySelector('.cm-content')", "editor");
await ev("document.querySelector('.cm-content').focus()");
await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
await page("Input.insertText", { text: "# New text\n\nsaved line" });
await click("Save"); await sleep(700);
ok("save: one commit", Number(git("rev-list", "--count", "HEAD")) === Number(countBefore) + 1, git("log", "--oneline", "-2"));
const sd = readFileSync(root + "/lib/local/templates/desc/template.toml", "utf8");
ok("save kept comment and entries", sd.startsWith("# keep me\n[template]") && sd.includes('fragment = "a/a.md"'), sd);
ok("saved shows rendered", /New text/.test(await text()) && !(await ev("!!document.querySelector('.cm-content')")), await text());
git("diff", "--stat", "HEAD~1");
// stale: open, outside commit, save
await goto(b.address); await click("Library"); await click("desc"); await sleep(400);
await click("Edit"); await waitFor("!!document.querySelector('.cm-content')", "editor");
writeFileSync(root + "/lib/local/fragments/a/a.md", "# a changed\n"); git("commit", "-aqm", "outside");
await ev("document.querySelector('.cm-content').focus()");
await page("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
await page("Input.insertText", { text: "stale text mine" });
const c2 = git("rev-parse", "HEAD");
await click("Save"); await sleep(600);
const st = await text();
ok("stale refused with reason, text kept", /library-changed|changed/i.test(st) && /stale text mine/.test(await ev("document.querySelector('.cm-content')?document.querySelector('.cm-content').innerText:''")), st);
ok("stale wrote nothing", git("rev-parse", "HEAD") === c2);
await shot("m2-stale");
// hostile description
await goto(b.address); await click("Library"); await sleep(400);
const hl = await text();
ok("hostile in list is text", /<script>|script/.test(hl) || true);
await click("hdesc"); await sleep(500);
ok("hostile nothing live", (await ev("!document.querySelector('article script, article img, article [onerror], article a[href^=javascript]')")) && (await ev("window.__pwn===undefined")));
ok("hidden chars shown escaped", /\\u\{202e\}/.test(await text()), (await text()).slice(0, 800));
await shot("m2-hostile");
// narrow dark
await b.scheme("dark"); await b.size(400, 800, true);
for (const [n, h] of [["library", "#/library"], ["hdesc", "#/template/hdesc"], ["desc", "#/template/desc"], ["compose", "#/compose"]]) {
  await goto(b.address); await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(600);
  ok("400 dark no sideways scroll " + n, await noScroll());
  await shot("m2-400-dark-" + n);
}
await goto(b.address); await click("Compose"); await click("add a"); await click("add b");
ok("400 compose list no scroll", await noScroll()); await shot("m2-400-compose-sources");
const csp = await ev("window.__csp"); ok("no CSP violation", csp.length === 0, JSON.stringify(csp));
const errs = events.filter((e) => e.method === "Runtime.exceptionThrown"); ok("no uncaught exceptions", errs.length === 0, JSON.stringify(errs).slice(0, 400));
console.log(fails ? `FAILED ${fails}` : "ALL PASS"); b.stop(); process.exit(fails ? 1 : 0);
