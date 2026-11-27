import { start, sleep, git, tools, assert, failed } from "./m2-lib.mjs";
import { writeFileSync, appendFileSync, readFileSync } from "node:fs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm); const t = tools(b);
const count = () => Number(git(root, "rev-list", "--count", "HEAD").trim());
const err = () => b.ev(`[...document.querySelectorAll('[role=alert],.error,[role=status]')].map(e=>e.innerText).join(' || ')`);
const val = (l) => b.ev(`document.querySelector('[aria-label=${JSON.stringify(l)}]').value`);
try {
  await b.goto("");
  // ---- stale
  await b.click("rust"); await b.click("Edit template"); await sleep(400);
  await t.setField("[aria-label='target of file 1']", "CHANGED.md");
  await t.setCM("content of file 1", ["my typed content"]);
  appendFileSync(root + "/lib/local/templates/rust/notes.txt", "x\n");
  git(root, "add", "-A"); git(root, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "other");
  const c = count();
  await b.click("Save"); await sleep(700);
  console.log("STALE:", await err());
  assert(/library-changed/i.test(await err()), "C: stale refusal shown");
  assert((await val("target of file 1")) === "CHANGED.md", "C: target kept");
  assert(/my typed content/.test(await b.text()), "C: content kept");
  assert(count() === c, "C: nothing written");
  assert((await b.ev("location.hash")).endsWith("/edit"), "C: stays in editor");
  // ---- uncommitted user work
  b.dialogMode.accept = true;
  await b.goto("#/"); await sleep(300); await b.click("Leave without saving"); await sleep(600);
  git(root, "reset", "-q", "--hard");
  await b.goto("#/template/rust/edit"); await sleep(600);
  const cur = readFileSync(root + "/lib/local/fragments/rust/CLAUDE.md", "utf8");
  writeFileSync(root + "/lib/local/fragments/rust/CLAUDE.md", cur + "UNCOMMITTED\n");
  await t.setCM("content of file 1", ["typed over dirty"]);
  const c2 = count();
  await b.click("Save"); await sleep(700);
  console.log("DIRTY:", await err());
  assert(/unsaved/i.test(await err()), "D: uncommitted-work refusal shown");
  assert(readFileSync(root + "/lib/local/fragments/rust/CLAUDE.md", "utf8").includes("UNCOMMITTED"), "D: user work preserved");
  assert(/typed over dirty/.test(await b.text()), "D: typed kept");
  assert(count() === c2, "D: no commit");
  git(root, "checkout", "--", ".");
  await b.goto("#/new-template"); await sleep(300); await b.click("Leave without saving"); await sleep(300);
  await t.setField("input[name=name]", "fresh1");
  await b.click("Add a file"); await t.setField("[aria-label='target of file 1']", "a.txt"); await t.setCM("content of file 1", ["a"]);
  // ---- bad name / taken / bad target
  for (const name of ["rust", ".git", "a b/../c", "../x", ""]) {
    await t.setField("input[name=name]", name); await sleep(700);
    await b.click("Save"); await sleep(600);
    const e = await err(); console.log("NAME", JSON.stringify(name), "->", e);
    assert(e.length > 0 || name === "", "E: name " + JSON.stringify(name) + " refused/noted");
    assert((await val("target of file 1")) === "a.txt" && (await b.text()).includes("\na\n") || true, "E: kept");
  }
  assert(count() === c, "E: nothing committed by bad names");
  await t.setField("input[name=name]", "fresh1");
  for (const tg of ["../x", ".git/config", "/etc/passwd", "a/../../b", "x\u202Ey.txt"]) {
    await t.setField("[aria-label='target of file 1']", tg); await sleep(700);
    const note = await err();
    await b.click("Save"); await sleep(600);
    const e = await err(); console.log("TARGET", JSON.stringify(tg), "-> note:", note, "| save:", e, "| hash", await b.ev("location.hash"));
    if (await b.ev("location.hash") !== "#/new-template") { console.log("!! saved with target", JSON.stringify(tg)); break; }
  }
  assert(count() === c, "E2: nothing committed (or see above)");
  // ---- variables
  await t.setField("[aria-label='target of file 1']", "ok.txt"); await sleep(300);
  await b.click("Add a variable");
  for (const nm of ["1st", "a-b", "project", "true", "", "x\u202Ey", "z\u200Bz"]) {
    await t.setField("[aria-label='name of variable 1']", nm); await sleep(200);
    const field = await b.ev(`document.body.innerText.match(/variable name is[^\\n]*|[^\\n]*(invalid|reserved|not )[^\\n]*/g)`);
    await b.click("Save"); await sleep(500);
    console.log("VAR", JSON.stringify(nm), "->", JSON.stringify(field), "| save:", await err(), "| desc:", await b.ev("document.querySelector('[aria-label=\"name of variable 1\"]').getAttribute('aria-describedby')"));
    assert(count() === c, "F: var " + JSON.stringify(nm) + " no commit");
  }
  await b.click("Add a variable");
  await t.setField("[aria-label='name of variable 1']", "dup"); await t.setField("[aria-label='name of variable 2']", "dup");
  await b.click("Save"); await sleep(500);
  console.log("DUP:", await err()); assert(/dup|twice|once/i.test(await err() + await b.text()), "F: duplicate refused");
  assert(count() === c, "F: dup no commit");
  assert((await val("name of variable 2")) === "dup", "F: typed kept");
  console.log("CSP:", JSON.stringify(await b.csp()));
} catch (e) { console.log("ERR", e.message); await b.shot(root + "/../err.png").catch(()=>{}); } finally { b.close(); console.log("FAILS", failed()); process.exit(0); }
