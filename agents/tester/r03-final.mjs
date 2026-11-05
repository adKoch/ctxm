// 0.3 final test: Compose at all four viewport/theme combinations, keyboard reach of every Compose control (keyboard only
// from the first Tab to the stored template), a hostile description previewed in Compose, and a file preview's headings
// after TSK-078. Usage: node r03-final.mjs <root> <ctxm> <shots>   (root: m4-setup + hostile + r03-m1-setup + r03-m2-setup)
import { start, sleep, CONTRAST } from "./m1-lib.mjs";
import { writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto, page, key, events, waitFor } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : "  :: " + i)); if (!c) fails++; return c; };
const git = (...a) => execFileSync("git", ["-C", root + "/lib", "-c", "user.name=t", "-c", "user.email=t@t", ...a]).toString();
const shot = async (n) => writeFileSync(`${shots}/${n}.png`, Buffer.from((await page("Page.captureScreenshot", { format: "png" })).data, "base64"));
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(300); await ev("(()=>{const d=document.querySelector('dialog[open]');const b=d&&[...d.querySelectorAll('button')].find(x=>x.textContent.trim()==='Leave without saving');if(b)b.click()})()"); await sleep(500); };
const noScroll = () => ev("document.documentElement.scrollWidth<=document.documentElement.clientWidth&&document.body.scrollWidth<=innerWidth");
const tab = (shift = false) => key("Tab", "Tab", 9, shift ? { modifiers: 8 } : {});
const enter = () => page("Input.dispatchKeyEvent", { type: "keyDown", key: "Enter", code: "Enter", text: "\r", windowsVirtualKeyCode: 13 }).then(() => page("Input.dispatchKeyEvent", { type: "keyUp", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 }));
const space = () => page("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 }).then(() => page("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 }));
const active = () => ev(`(()=>{const e=document.activeElement;if(!e)return '';if(e.closest&&e.closest('.cm-content'))return 'EDITOR';return e.tagName.toLowerCase()+':'+(e.getAttribute('aria-label')||e.getAttribute('name')||e.textContent.trim().slice(0,30))})()`);
const tabTo = async (want, max = 120) => { for (let i = 0; i < max; i++) { await tab(); await sleep(30); const a = await active(); if (a === want) return true; } return false; };
await goto(b.address);

// 1. Compose looks: four combinations
for (const [mode, w, h, mobile] of [["light", 400, 800, true], ["dark", 1280, 900, false], ["light", 1280, 900, false], ["dark", 400, 800, true]]) {
  await b.scheme(mode); await b.size(w, h, mobile);
  await goto(b.address); await open("#/compose");
  await waitFor("!!document.querySelector('input[name=name]')", "compose");
  await ev("(()=>{const i=document.querySelector('input[name=name]');i.focus()})()");
  await page("Input.insertText", { text: "a-rather-long-template-name-" + "x".repeat(60) });
  for (const t of ["a", "b", "c"]) await ev(`[...document.querySelectorAll('button')].find(x=>x.getAttribute('aria-label')==='add ${t}').click()`);
  await sleep(300);
  await ev("document.querySelector('.cm-content').focus()"); await page("Input.insertText", { text: "# Heading\n\nA description line that is long enough to need wrapping in a narrow window, " + "word ".repeat(30) });
  await sleep(200);
  const tag = `${mode}-${w}`;
  ok(`compose ${tag} no sideways scroll`, await noScroll());
  const bad = await ev(CONTRAST); ok(`compose ${tag} contrast`, bad.length === 0, bad.join(";"));
  const reach = await ev(`[...document.querySelectorAll('button,input,.cm-content')].filter(e=>{const r=e.getBoundingClientRect();return r.width>0&&r.right>innerWidth+1||r.left<-1}).map(e=>e.tagName+(e.getAttribute('aria-label')||''))`);
  ok(`compose ${tag} every control inside the window`, reach.length === 0, JSON.stringify(reach));
  await shot(`final-compose-${tag}-${mode}`);
  // review page and the Preview of the description
  await ev("[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Preview').click()"); await sleep(300);
  ok(`compose ${tag} preview of description rendered`, await ev("!![...document.querySelectorAll('article h3,article h4')].find(h=>h.textContent==='Heading')"));
  ok(`compose ${tag} preview no sideways scroll`, await noScroll());
  await ev("[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Review').click()"); await sleep(400);
  ok(`compose ${tag} review no sideways scroll`, await noScroll());
  const bad2 = await ev(CONTRAST); ok(`compose ${tag} review contrast`, bad2.length === 0, bad2.join(";"));
  await shot(`final-review-${tag}-${mode}`);
}

// 2. keyboard only, from a fresh load: name, add three, follow b, remove c and add it back, switch, description, Review, Store
await b.scheme("light"); await b.size(1280, 900);
await goto(b.address); await open("#/compose"); await waitFor("!!document.querySelector('input[name=name]')", "compose");
await ev("document.activeElement.blur()");
ok("tab reaches the name field", await tabTo("input:name"));
await page("Input.insertText", { text: "kbd" });
for (const t of ["a", "b", "c"]) ok(`tab reaches add ${t}`, await tabTo(`button:add ${t}`)) && await enter();
await sleep(300);
const sources = await ev("[...document.querySelectorAll('[aria-label^=\"move \"]')].map(e=>e.getAttribute('aria-label').slice(5))");
ok("Enter on add adds in order", sources.join() === "a,b,c", sources.join());
// every control of the sources, in one tab pass
const seen = new Set(); await ev("document.activeElement.blur()");
for (let i = 0; i < 60; i++) { await tab(); seen.add(await active()); }
const need = ["input:name", "button:Write", "button:Preview", "EDITOR", "button:Review", ...["a", "b", "c"].flatMap((t) => [`button:move ${t}`, `input:Follow source template changes of ${t}`, `button:remove ${t}`])];
for (const n of need) ok(`tab reaches ${n}`, seen.has(n), [...seen].join(" | "));
ok("disabled Add buttons of added sources are skipped", !seen.has("button:add a") && seen.has("button:add rust"), [...seen].join(" | "));
// follow b with Space
ok("tab to follow b", await tabTo("input:Follow source template changes of b")); await space(); await sleep(150);
ok("Space turns follow on", await ev("document.querySelector('input[type=checkbox][aria-label$=\" of b\"]').checked"));
// remove c with Enter, add it back (the order is then a,b,c again as it is appended)
ok("tab to remove c", await tabTo("button:remove c")); await enter(); await sleep(300);
ok("remove c by keyboard", (await ev("[...document.querySelectorAll('[aria-label^=\"move \"]')].map(e=>e.getAttribute('aria-label').slice(5)).join()")) === "a,b");
ok("tab to add c", await tabTo("button:add c")); await enter(); await sleep(300);
ok("add c back", (await ev("[...document.querySelectorAll('[aria-label^=\"move \"]')].map(e=>e.getAttribute('aria-label').slice(5)).join()")) === "a,b,c");
// switch Preview and back to Write by keyboard
ok("tab to Preview", await tabTo("button:Preview")); await enter(); await sleep(200);
ok("Enter on Preview pressed", await ev("[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Preview').getAttribute('aria-pressed')==='true'"));
ok("tab to Write", await tabTo("button:Write")); await enter(); await sleep(200);
ok("tab to the editor", await tabTo("EDITOR"));
await page("Input.insertText", { text: "kbd **desc**" });
await tab(); await sleep(100);
ok("Tab leaves the editor (no trap)", (await active()) !== "EDITOR", await active());
ok("then Review", await tabTo("button:Review")); await enter(); await sleep(500);
ok("confirm page after Enter", /Store the template/.test(await text()));
ok("tab to Store", await tabTo("button:Store the template")); await enter(); await sleep(900);
const toml = execFileSync("cat", [root + "/lib/local/templates/kbd/template.toml"]).toString();
ok("keyboard stored: link b only, copies a,c, description", /link = "b"/.test(toml) && !/link = "[ac]"/.test(toml) && /kbd \*\*desc\*\*/.test(toml) && /forked-from = \["a@[0-9a-f]+", "c@/.test(toml), toml);
ok("library clean after", git("status", "--porcelain").trim() === "");

// 3. hostile description in Compose preview
await goto(b.address); await open("#/compose"); await waitFor("!!document.querySelector('.cm-content')", "compose");
await ev("document.querySelector('.cm-content').focus()");
await page("Input.insertText", { text: "<script>window.__pwn=1</script> <img src=x onerror=\"window.__pwn=2\"> [js](javascript:window.__pwn=3) ![p](https://evil.example/p.png)" });
await ev("[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Preview').click()"); await sleep(400);
ok("hostile compose preview nothing live", await ev("!document.querySelector('article script,article img,article [onerror],article a[href^=javascript]')&&window.__pwn===undefined"));
ok("alt text of outside image shown", /p/.test(await ev("document.querySelector('article').innerText")));

// 4. file preview headings unchanged (h3 for #, h4 for ##), Original unchanged
await b.size(1280, 900);
await open("#/fragment/" + encodeURIComponent("mdt/rich.md"));
await waitFor("!!document.querySelector('.cm-content')", "fragment");
const origText = await ev("document.querySelector('.cm-content').innerText.slice(0,40)");
await ev("[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Preview').click()"); await sleep(400);
const hs = await ev("[...document.querySelectorAll('h1,h2,h3,h4,h5,h6')].map(h=>h.tagName+':'+h.textContent.trim())");
ok("file preview: # is h3 under the h2 title, ## is h4", hs.includes("H3:Title H1") && hs.includes("H4:Sub heading") && hs.some((h) => h.startsWith("H2:")), JSON.stringify(hs));
await ev("[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='Original').click()"); await sleep(300);
ok("Original shows the text as before", (await ev("document.querySelector('.cm-content').innerText.slice(0,40)")) === origText && /^# Title H1/.test(origText), origText);
// template description headings one level under the card's h3
await open("#/template/desc"); await sleep(500);
const dh = await ev("[...document.querySelectorAll('h2,h3,h4,h5,h6')].map(h=>h.tagName+':'+h.textContent.trim())");
ok("description # is h4 under the card's h3 Description", dh.includes("H3:Description") && dh.some((h) => h.startsWith("H4:Rules for desc")), JSON.stringify(dh));

ok("no CSP violation", (await ev("window.__csp")).length === 0, JSON.stringify(await ev("window.__csp")));
const errs = events.filter((e) => e.method === "Runtime.exceptionThrown"); ok("no uncaught exceptions", errs.length === 0, JSON.stringify(errs).slice(0, 300));
const logs = events.filter((e) => e.method === "Log.entryAdded").map((e) => e.params.entry).filter((e) => !/favicon|Applying inline style/.test(e.text + (e.url || "")));
ok("no Log entries besides favicon", logs.length === 0, JSON.stringify(logs).slice(0, 400));
console.log(fails ? `FAILED ${fails}` : "ALL PASS"); b.stop(); process.exit(fails ? 1 : 0);
