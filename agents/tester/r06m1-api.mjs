import { start } from "./m1-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm);
const TOK = (b.address.match(/token=([^&#]+)/) || [])[1];
const get = (p) => b.ev(`fetch(${JSON.stringify(p)}, {headers: {Authorization: "Bearer ${TOK}"}}).then(r => r.json())`);
try {
  await b.goto(b.address);
  const l = await get("/api/v1/templates");
  for (const t of l.templates) console.log(t.name.raw, "problem=", !!t.problem, JSON.stringify(t.lineage));
  for (const n of ["game-code", "both", "forked", "plain"]) console.log("detail", n, JSON.stringify((await get("/api/v1/templates/detail?name=" + n)).lineage));
} finally { b.stop(); }
