import { start, sleep } from "./m2-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
try {
  await b.goto("#/new-template");
  await b.click("Add a file"); await b.click("Add a variable");
  console.log(await b.text());
  console.log(await b.ev(`[...document.querySelectorAll('main input,main textarea,main select,main button,main [contenteditable]')].map(e=>e.tagName+'|'+(e.name||'')+'|'+(e.type||'')+'|'+(e.getAttribute('aria-label')||'')+'|'+e.className+'|'+(e.textContent||'').trim().slice(0,20)).join('\\n')`));
  console.log(await b.ev(`[...document.querySelectorAll('select')].map(s=>[...s.options].map(o=>o.value).join(',')).join('\\n')`));
} catch(e){ console.log("ERR", e.message) } finally { b.close(); process.exit(0) }
