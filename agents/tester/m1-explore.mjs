import { start, sleep } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
console.log("ADDR", b.address);
await b.goto(b.address);
console.log("HREF", await b.ev("location.href"));
console.log(await b.text());
console.log(await b.ev("document.body.innerHTML.slice(0,3000)"));
b.stop(); process.exit(0);
