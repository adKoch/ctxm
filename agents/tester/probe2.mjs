import { start, sleep } from "./probe-lib.mjs";
import { readFileSync } from "node:fs";
const [addr, project] = readFileSync(process.argv[2], "utf8").trim().split("\n");
const b = await start(addr);
const { ev, goto, text, click } = b;
try {
  await goto(addr); await sleep(500); await click("Projects"); await sleep(800); await click(project); await sleep(600); await click("Draft"); await sleep(800);
  for (let i = 0; i < 2; i++) {
    await ev(`document.querySelectorAll('main button')[${[...Array(1)].length ? 0 : 0}]`);
    await ev(`([...document.querySelectorAll('main button')].filter(b=>b.textContent.trim()==='Show')[0]).click()`);
    await sleep(700);
    console.log(`--- shown ${i}\n` + (await ev(`document.querySelector('main').innerText`)).split("Files\n")[1]);
    await ev(`(()=>{const h=[...document.querySelectorAll('main button')].filter(b=>/^(Hide|Close)/.test(b.textContent.trim()));return h.map(x=>x.textContent)})()`).then(x=>console.log("hide buttons",x));
    break;
  }
  await ev(`[...document.querySelectorAll('main button')].filter(b=>b.textContent.trim()==='Show').forEach(b=>b.click())`);
  await sleep(700);
  console.log("--- all\n" + (await ev(`document.querySelector('main').innerText`)).split("Files\n")[1]);
  console.log(await ev(`[...document.querySelectorAll('main [class*=line], main tr')].slice(0,3).map(e=>e.outerHTML.slice(0,300))`));
} catch (e) { console.log("ERR", e.message); }
b.stop(); process.exit(0);
