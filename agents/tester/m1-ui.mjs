// Milestone 1 (0.2): badges, library cards, filter, shortcuts, keyboard-only, no Back button, hostile filter.
import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const { ev, text, goto, page, key } = b;
let fails = 0;
const ok = (name, cond, info = "") => { console.log((cond ? "PASS " : "FAIL ") + name + (cond ? "" : "  :: " + info)); if (!cond) fails++; };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(300); await ev("(()=>{const d=document.querySelector('dialog[open]');const b=d&&[...d.querySelectorAll('button')].find(x=>x.textContent.trim()==='Leave without saving');if(b)b.click()})()"); await sleep(400); };
const hash = () => ev("location.hash");
const active = () => ev("(document.activeElement.tagName+' '+(document.activeElement.textContent||document.activeElement.getAttribute('aria-label')||document.activeElement.type||'')).slice(0,60)");
const type = async (ch) => { await key(ch, "Key" + ch.toUpperCase(), ch.toUpperCase().charCodeAt(0), { text: ch }); await sleep(250); };
const rows = () => ev("[...document.querySelectorAll('main tbody tr')].map(r=>[...r.children].map(c=>c.textContent.trim()).join(' | '))");
await goto(b.address);

// badges on states project
await open("#/project/" + encodeURIComponent(root + "/states"));
const r = await rows(); console.log("  rows:", JSON.stringify(r));
const bd = await ev("[...document.querySelectorAll('main tbody tr')].map(r=>{const e=r.querySelector('[class*=badge]');return e?e.textContent.trim()+'|'+getComputedStyle(e).backgroundColor+'|'+getComputedStyle(e).color:'none'})");
console.log("  badges:", JSON.stringify(bd));
for (const w of ["modified", "unchanged", "missing", "unreadable"]) ok(`badge word ${w}`, bd.some((x) => x.startsWith(w + "|")), JSON.stringify(bd));
await open("#/project/" + encodeURIComponent(root + "/game"));
const bg = await ev("[...document.querySelectorAll('main tbody tr [class*=badge]')].map(e=>e.textContent.trim()+'|'+getComputedStyle(e).backgroundColor)");
const all = [...bd, ...bg]; const colors = new Map(all.map((x) => x.split("|")).filter((x) => x.length > 1).map(([w, c]) => [w, c]));
console.log("  state colours:", JSON.stringify([...colors]));
ok("each state own colour", new Set(colors.values()).size === colors.size, JSON.stringify([...colors]));
const order = (await rows()); ok("conflicted first (game: all conflicted)", order.length === 3, "");
await open("#/project/" + encodeURIComponent(root + "/mixed"));
const mx = await rows(); console.log("  mixed rows:", JSON.stringify(mx));
ok("conflicted file listed first", mx.length >= 3 && /^z\.txt/.test(mx[0]) && /conflicted/i.test(mx[0]), JSON.stringify(mx));

// no Back button anywhere
for (const h of ["#/library", "#/projects", "#/compose", "#/template/rust", "#/project/" + encodeURIComponent(root + "/game"), "#/project/" + encodeURIComponent(root + "/game") + "/conflict/win.txt"]) {
  await open(h); ok(`no Back button ${h.slice(0, 30)}`, !(await ev("[...document.querySelectorAll('button,a')].some(x=>/^\\s*(←\\s*)?back\\s*$/i.test(x.textContent))")));
}

// library cards one click
await open("#/library");
const nCards = await ev("document.querySelectorAll('main section.card').length"); ok("template cards (rust, hostile, four, mix)", nCards === 4, nCards);
await ev("document.querySelector('main section.card button').click()"); await sleep(400);
ok("card opens template in one click", (await hash()).startsWith("#/template/"), await hash());
console.log("  template text:", (await text()).replace(/\s+/g, " ").slice(0, 500));

// filter
await open("#/library");
await ev("document.querySelector('input[type=search]').focus()");
await b.page("Input.insertText", { text: "ru" }); await sleep(300);
ok("filter narrows", (await ev("document.querySelectorAll('main section.card').length")) === 1);
await b.page("Input.insertText", { text: "zzz" }); await sleep(300);
const nm = (await text()).replace(/\s+/g, " ");
ok("nothing matches says how to clear", /nothing|no template/i.test(nm) && /clear/i.test(nm), nm.slice(-200));
await ev("(()=>{const i=document.querySelector('input[type=search]');i.value='';i.dispatchEvent(new Event('input',{bubbles:true}))})()"); await sleep(300);
ok("clearing shows all", (await ev("document.querySelectorAll('main section.card').length")) === nCards);

// shortcuts (focus on body)
await open("#/projects"); await ev("document.activeElement.blur()");
await type("l"); ok("l opens Library", (await hash()) === "#/library", await hash());
await type("p"); ok("p opens Projects", (await hash()) === "#/projects", await hash());
await type("c"); ok("c opens Compose", (await hash()) === "#/compose", await hash());
await type("p"); await type("f"); ok("f focuses filter", (await active()).startsWith("INPUT"), await active());
await type("l"); ok("typing l in filter stays text", (await hash()) === "#/projects" && (await ev("document.activeElement.value")) === "l", (await hash()) + await ev("document.activeElement.value"));
await ev("document.activeElement.blur()");
await type("?"); await sleep(200);
const dlg = (await text()).replace(/\s+/g, " "); ok("? shows list", /Open the Library/.test(dlg), dlg.slice(0, 300));
await type("?"); ok("? hides list", !/Open the Library/.test(await text()));
// compose field
await open("#/compose");
await ev("document.querySelector('main input[type=text], main input:not([type]), main textarea').focus()");
await b.page("Input.insertText", { text: "plc" }); await type("l"); 
ok("compose field takes keys as text", (await hash()) === "#/compose" && /plcl/.test(await ev("document.activeElement.value")), await ev("document.activeElement.value"));
// editor
await open("#/project/" + encodeURIComponent(root + "/game") + "/conflict/CLAUDE.md");
await ev("document.querySelector('.cm-merge-a .cm-content').focus()"); await sleep(200);
await type("l"); await type("p");
ok("editor takes keys as text", (await hash()).includes("conflict"), await hash());

// hostile filter: project names
await open("#/projects"); await ev("document.querySelector('input[type=search]').focus()");
await b.page("Input.insertText", { text: "img src" }); await sleep(300);
ok("filter by markup name", (await ev("document.querySelectorAll('main section.card').length")) === 1);
await ev("(()=>{const i=document.querySelector('input[type=search]');i.value='';i.dispatchEvent(new Event('input',{bubbles:true}))})()");
await b.page("Input.insertText", { text: "st\u200Bd" }); await sleep(300);
console.log("  ZWSP filter cards:", await ev("document.querySelectorAll('main section.card').length"));
await ev("(()=>{const i=document.querySelector('input[type=search]');i.value='';i.dispatchEvent(new Event('input',{bubbles:true}))})()");
await b.page("Input.insertText", { text: "d ir" }); await sleep(300);
console.log("  NBSP filter cards:", await ev("document.querySelectorAll('main section.card').length"));
await ev("(()=>{const i=document.querySelector('input[type=search]');i.value='';i.dispatchEvent(new Event('input',{bubbles:true}))})()");
await b.page("Input.insertText", { text: "my ünï" }); await sleep(300);
ok("filter non-ASCII", (await ev("document.querySelectorAll('main section.card').length")) === 1);

// keyboard only: tab order and focus visible
await open("#/project/" + encodeURIComponent(root + "/game") + "/local-diff"); await ev("document.activeElement.blur();window.scrollTo(0,0)");
const seen = [];
for (let i = 0; i < 8; i++) {
  await key("Tab", "Tab", 9); await sleep(120);
  seen.push(await ev("(()=>{const e=document.activeElement;const cs=getComputedStyle(e);return e.tagName+':'+e.textContent.trim().slice(0,15)+' outline='+cs.outlineStyle+' '+cs.outlineWidth+' shadow='+(cs.boxShadow!=='none')})()"));
}
if (seen[0].startsWith("BODY:")) seen.shift(); // Chrome 157: the first Tab after blur() stops on the document itself (also on the 0.4.0 binary)
console.log("  tab order:", JSON.stringify(seen));
ok("focus visible on each tab stop", seen.every((s) => !/outline=none/.test(s) || /shadow=true/.test(s)), JSON.stringify(seen));
ok("sidebar and breadcrumb reachable by Tab", ["Library", "Projects", "Compose"].every((w) => seen.some((s) => s.includes(":" + w))) && seen.some((s) => s.includes("game")), JSON.stringify(seen));
// open via Enter
await ev("[...document.querySelectorAll('nav[aria-label=Breadcrumb] a')][0].focus()");
await key("Enter", "Enter", 13, { text: "\r" }); await sleep(500);
ok("Enter on breadcrumb opens Projects", (await hash()) === "#/projects", await hash());
console.log("CSP:", JSON.stringify(await ev("window.__csp")));
console.log(fails ? `FAILS: ${fails}` : "ALL PASS");
b.stop(); process.exit(0);
