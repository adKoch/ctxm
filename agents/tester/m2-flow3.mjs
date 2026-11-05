import { start, sleep, git, tools, assert, failed } from "./m2-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm); const t = tools(b);
const asks = () => b.ev(`!!document.querySelector('dialog[open]')&&/Leave without saving/.test(document.querySelector('dialog[open]').innerText)`);
const hash = () => b.ev("location.hash");
const active = () => b.ev("(document.activeElement.innerText||document.activeElement.tagName)+'|'+(document.activeElement.getAttribute('aria-label')||'')");
try {
  await b.goto("");
  console.log("navs:", await b.ev(`[...document.querySelectorAll('nav')].map(n=>n.getAttribute('aria-label')+':'+n.innerText.replace(/\\n/g,'/')).join(' ## ')`));
  // dirty editor on rust
  const dirty = async () => { await b.goto("#/template/rust/edit"); await sleep(500); await t.setCM("content of file 1", ["unsaved edit"]); };
  await dirty();
  // sidebar
  await b.ev(`[...document.querySelectorAll('nav a,nav button')].find(e=>e.textContent.trim()==='Projects').click()`); await sleep(300);
  assert(await asks(), "G: sidebar Projects asks");
  assert((await active()).startsWith("Stay"), "G: Stay focused: " + (await active()));
  // keys behind the question
  await b.press("?"); await b.press("f"); await sleep(200);
  console.log("after ? f:", await b.ev(`!!document.querySelector('[role=dialog]:not(dialog)')+' filterFocus='+(document.activeElement.type)`));
  assert(await asks(), "G: still asking after ? and f");
  const sc = await b.ev(`[...document.querySelectorAll('[role=dialog]')].filter(d=>d.tagName!=='DIALOG'&&d.offsetParent!==null).length`);
  assert(sc === 0, "G: shortcut list not opened behind the question (" + sc + ")");
  await b.press("Escape"); await sleep(200);
  assert(!(await asks()) && (await hash()).endsWith("/edit"), "G: Esc = Stay, still on editor");
  assert(/unsaved edit/.test(await b.text()), "G: changes kept after Stay");
  // breadcrumb
  const crumb = await b.ev(`(()=>{const c=[...document.querySelectorAll('main a, header a, nav[aria-label*=read] a, nav[aria-label*=rumb] a')].find(e=>e.textContent.trim()==='rust'||e.textContent.trim()==='Library');if(!c)return null;c.click();return c.textContent})()`);
  await sleep(300); console.log("crumb clicked:", crumb);
  assert(await asks(), "G: breadcrumb asks");
  await b.click("Stay"); await sleep(200);
  // shortcut key 'p' with focus out of fields
  await b.ev("document.activeElement.blur()"); await b.press("p"); await sleep(300);
  assert(await asks(), "G: shortcut p asks");
  // keyboard: Tab to Leave, Enter? first Stay via Enter
  await b.press("Enter"); await sleep(300);
  assert(!(await asks()) && /unsaved edit/.test(await b.text()), "G: keyboard Enter on Stay stays");
  // f shortcut: ask then Leave: filter should not get focus
  await b.ev("document.activeElement.blur()"); await b.press("f"); await sleep(300);
  assert(await asks(), "G: f asks");
  await b.press("Tab"); await sleep(100);
  console.log("focus after Tab:", await active());
  await b.press("Enter"); await sleep(500);
  assert(!(await asks()), "G: left by keyboard (Tab, Enter)");
  console.log("after leave via f: hash", await hash(), "active:", await active());
  // browser back
  await b.goto("#/"); await sleep(300);
  await b.click("rust"); await sleep(300);
  const before = await hash();
  await b.click("Edit template"); await sleep(400);
  await t.setCM("content of file 1", ["unsaved edit 2"]);
  const editHash = await hash();
  await b.ev("history.back()"); await sleep(500);
  assert(await asks(), "H: browser back asks");
  await b.click("Stay"); await sleep(300);
  assert((await hash()) === editHash && /unsaved edit 2/.test(await b.text()), "H: Stay after back restores address " + (await hash()));
  const len1 = await b.ev("history.length");
  await b.ev("history.back()"); await sleep(400); await b.click("Leave without saving"); await sleep(400);
  assert((await hash()) === before, "H: Leave after back goes to " + (await hash()));
  await b.ev("history.forward()"); await sleep(500);
  console.log("forward -> editor, asks?", await asks(), await hash());
  assert(!(await asks()), "H: forward to fresh editor: no question (nothing changed)");
  // no question without changes: reading then leaving
  await b.ev("history.back()"); await sleep(400);
  assert(!(await asks()), "I: unchanged editor: back asks nothing");
  // description editor
  await b.goto("#/template/rust"); await sleep(400);
  await b.click("Edit"); await sleep(300);
  await t.setCM("description of rust, Markdown", ["desc typed"]);
  await b.ev("history.back()"); await sleep(400);
  console.log("desc back asks:", await asks());
  assert(await asks(), "J: description editor asks on back");
  await b.click("Stay"); await sleep(300);
  await b.click("Cancel"); await sleep(300);
  await b.ev(`[...document.querySelectorAll('nav a,nav button')].find(e=>e.textContent.trim()==='Projects').click()`); await sleep(300);
  assert(!(await asks()), "J: after Cancel nothing asks");
  // compose
  await b.ev(`[...document.querySelectorAll('nav a,nav button')].find(e=>e.textContent.trim()==='Compose').click()`); await sleep(400);
  await t.setField("input[name=name]", "cmp1");
  await b.ev(`[...document.querySelectorAll('nav a,nav button')].find(e=>e.textContent.trim()==='Library').click()`); await sleep(300);
  assert(await asks(), "K: compose with a name asks");
  await b.click("Leave without saving"); await sleep(300);
  // reload / close with unsaved
  await b.goto("#/new-template"); await sleep(300);
  await t.setField("input[name=name]", "zzz");
  b.dialogs.length = 0; b.dialogMode.accept = null;
  const rp = b.page("Page.reload", {}); await sleep(800);
  console.log("dialogs on reload:", JSON.stringify(b.dialogs.map(d=>d.type+':'+d.message)));
  assert(b.dialogs.some(d=>d.type === "beforeunload"), "L: reload with changes gives beforeunload");
  await b.page("Page.handleJavaScriptDialog", { accept: false }); await sleep(300);
  assert(/zzz/.test(await b.ev("document.querySelector('input[name=name]').value")), "L: dismissing keeps page and text");
  b.dialogs.length = 0;
  b.page("Page.close").catch(()=>{}); await sleep(800);
  console.log("dialogs on close:", JSON.stringify(b.dialogs.map(d=>d.type)));
  assert(b.dialogs.some(d=>d.type === "beforeunload"), "L: close tab with changes gives beforeunload");
  await b.page("Page.handleJavaScriptDialog", { accept: false }).catch(()=>{});
  // clean reload: no dialog
  await b.ev("document.querySelector('input[name=name]')") ;
  b.dialogs.length = 0;
  await b.goto("#/"); await sleep(300); await b.click("Leave without saving").catch(()=>{}); await sleep(300);
  b.page("Page.reload", {}); await sleep(900);
  assert(b.dialogs.length === 0, "L: reload without changes: no dialog");
  console.log("CSP:", JSON.stringify(await b.csp()));
} catch (e) { console.log("ERR", e.message.slice(0,600)); await b.shot(root + "/../err3.png").catch(()=>{}); } finally { b.close(); console.log("FAILS", failed()); process.exit(0); }
