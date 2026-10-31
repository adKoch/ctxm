// TSK-068 "a font that fails falls back": block the font files, the text must stay in readable system fonts.
import { start, sleep } from "./m1-lib.mjs";
import { writeFileSync } from "node:fs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm); const { ev, page } = b;
await page("Network.enable"); await page("Network.setBlockedURLs", { urls: ["*.woff2", "*.woff"] });
await b.goto(b.address); await ev(`location.hash='/fragment/${encodeURIComponent("mdt/rich.md")}'`); await sleep(1200);
const r = await ev(`({fonts:[...document.fonts].map(f=>f.family+':'+f.status).join(),body:getComputedStyle(document.body).fontFamily,text:document.body.innerText.length,mono:getComputedStyle(document.querySelector('.cm-content')).fontFamily,sw:document.documentElement.scrollWidth<=innerWidth})`);
console.log(JSON.stringify(r));
writeFileSync(`${shots}/fallback.png`, Buffer.from((await page("Page.captureScreenshot", { format: "png" })).data, "base64"));
const okk = !/loaded/.test(r.fonts) && r.text > 50 && /sans-serif|system-ui|Arial|Helvetica/i.test(r.body) && /monospace|ui-monospace|Mono/i.test(r.mono) && r.sw;
console.log(okk ? "PASS fallback" : "FAIL fallback"); b.stop(); process.exit(okk ? 0 : 1);
