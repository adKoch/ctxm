import { start, sleep } from "./probe-lib.mjs";
import { readFileSync } from "node:fs";
const [addr, project] = readFileSync(process.argv[2], "utf8").trim().split("\n");
const b = await start(addr);
const { ev, goto, text, click, waitFor, size, scheme } = b;
try {
  await goto(addr);
  await sleep(500); await click("Projects"); await sleep(1000);
  console.log("--- projects\n" + (await text()).slice(0, 600));
  await click(project);
  await sleep(800);
  console.log("--- project page\n" + await text());
  await click("Draft");
  await sleep(1000);
  console.log("--- draft screen\n" + await text());
  const files = await ev(`[...document.querySelectorAll('main button, main a, main summary')].map(e=>e.textContent.trim())`);
  console.log("--- controls", JSON.stringify(files));
  for (const f of ["CLAUDE.md", "flake.nix"]) {
    try { await click(f); await sleep(500); } catch (e) { console.log("no click", f); }
  }
  console.log("--- after opening files\n" + await text());
  const html = await ev(`document.querySelector('main').innerHTML`);
  console.log("--- csp", JSON.stringify(await ev(`window.__csp`)));
  await size(400, 900, true); await sleep(300);
  console.log("--- scrollW at 400", await ev(`document.documentElement.scrollWidth+' vs '+innerWidth`));
} catch (e) { console.log("ERR", e.message); }
b.stop();
process.exit(0);
