// 0.5 final: the web editor's JSON merge types in a real browser (TSK-108). Usage: node r05-web.mjs <root> <ctxm> <shots>
import { start, sleep, git, tools, assert, failed } from "./m2-lib.mjs";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
const [root, ctxm, shots] = process.argv.slice(2);
const b = await start(root, ctxm); const t = tools(b);
const count = () => Number(git(root, "rev-list", "--count", "HEAD").trim());
const env = { PATH: process.env.PATH, HOME: root + "/home", CTXM_LIBRARY: root + "/lib" };
const apply = (proj, name) => { try { return execFileSync("sh", ["-c", `echo y | ${ctxm} -C ${proj} apply ${name} 2>&1`], { env, encoding: "utf8" }); } catch (e) { return e.stdout + e.stderr; } };
try {
  await b.goto("");
  await b.click("New template");
  await t.setField("input[name=name]", "jsont");
  await b.click("Add a file");
  await t.setField("[aria-label='target of file 1']", ".claude/settings.json");
  const options = await b.ev(`[...document.querySelector('[aria-label="merge type of file 1"]').options].map(o=>o.value)`);
  console.log("options:", options.join(","));
  assert(options.includes("json-merge") && options.includes("json-override"), "J1: json-merge and json-override offered for settings.json");
  const sel = await b.ev(`document.querySelector('[aria-label="merge type of file 1"]').value`);
  console.log("default selected:", sel);
  await t.setSelect("merge type of file 1", "json-override");
  await t.setCM("content of file 1", ['{"model": "opus",', ' "permissions": {"allow": ["Bash(git status)"]}}']);
  await sleep(900);
  let txt = await b.text(); console.log(txt);
  assert(/CAN RUN CODE/.test(txt), "J1: settings.json marked CAN RUN CODE in the editor");
  await b.shot(shots + "/r05-json-form.png");
  await t.setCM("content of file 1", ['{"model": "opus",', ' "permissions": {"allow": ["Bash(git status)"]}}']);
  await sleep(900);
  const c0 = count();
  await b.click("Save"); await sleep(900);
  assert((await b.ev("location.hash")) === "#/template/jsont", "J3: save with json-override accepted: " + (await b.ev("location.hash")));
  assert(count() === c0 + 1, "J3: exactly one commit");
  const toml = fs.readFileSync(root + "/lib/local/templates/jsont/template.toml", "utf8"); console.log(toml);
  assert(/merge-type = "json-override"/.test(toml), "J3: manifest holds json-override");
  // apply: override wins on a clash, other keys stay
  const p1 = root + "/pj1"; fs.mkdirSync(p1 + "/.claude", { recursive: true });
  fs.writeFileSync(p1 + "/.claude/settings.json", '{\n    "model": "haiku",\n    "theme": "dark"\n}\n');
  console.log(apply(p1, "jsont"));
  const s1 = fs.readFileSync(p1 + "/.claude/settings.json", "utf8"); console.log(s1);
  assert(s1.includes('"opus"') && !s1.includes("haiku") && s1.includes('"theme"') && s1.includes("Bash(git status)"), "J3: override applied, project key kept");
  // edit to json-merge
  await b.click("Edit template"); await sleep(600);
  await t.setSelect("merge type of file 1", "json-merge");
  const c1 = count();
  await b.click("Save"); await sleep(900);
  assert(count() === c1 + 1, "J4: edit to json-merge saved");
  const toml2 = fs.readFileSync(root + "/lib/local/templates/jsont/template.toml", "utf8");
  assert(/merge-type = "json-merge"/.test(toml2), "J4: manifest holds json-merge");
  const p2 = root + "/pj2"; fs.mkdirSync(p2 + "/.claude", { recursive: true });
  fs.writeFileSync(p2 + "/.claude/settings.json", '{\n    "model": "haiku"\n}\n');
  console.log(apply(p2, "jsont"));
  const s2 = fs.readFileSync(p2 + "/.claude/settings.json", "utf8"); console.log(s2);
  assert(s2.includes('"haiku"') && !s2.includes("opus") && s2.includes("Bash(git status)"), "J4: json-merge keeps the project's value, adds the rest");
  // the template screen shows the merge type; a .json-less target must not offer JSON types
  await b.goto("#/template/jsont"); await sleep(500); txt = await b.text();
  assert(/json-merge/.test(txt), "J5: template screen shows json-merge");
  await b.shot(shots + "/r05-json-template.png");
  // J6: a json type on a target that cannot use it is refused on save, nothing written
  await b.goto("#/template/jsont/edit"); await sleep(600);
  await t.setField("[aria-label='target of file 1']", "notes.txt"); await sleep(900);
  const c2 = count();
  console.log("--- json-merge on notes.txt:\n" + (await b.text()).slice(0, 1200));
  await b.shot(shots + "/r05-json-wrongtarget.png");
  await b.click("Save"); await sleep(900);
  txt = await b.text(); console.log(txt.slice(0, 800));
  assert(count() === c2 && /notes\.txt/.test(txt) && /json-merge/.test(txt) && (await b.ev("location.hash")).endsWith("/edit"), "J6: refused, named, nothing committed");
  // J2: an invalid JSON fragment is stored (warning arises at apply): apply shows the warning
  await b.goto("#/"); await sleep(300); await b.click("Leave without saving"); await sleep(500);
  await b.goto("#/template/jsont/edit"); await sleep(600);
  await t.setCM("content of file 1", ['{"model": ']);
  await sleep(900);
  await b.click("Save"); await sleep(900);
  const p3 = root + "/pj3"; fs.mkdirSync(p3 + "/.claude", { recursive: true });
  fs.writeFileSync(p3 + "/.claude/settings.json", '{"a": 1}\n');
  const out3 = apply(p3, "jsont"); console.log(out3);
  assert(/invalid JSON/.test(out3) && /fragment/i.test(out3), "J2: invalid fragment is a warning in the review naming the side");
  assert(fs.readFileSync(p3 + "/.claude/settings.json", "utf8") === '{"a": 1}\n', "J2: file left unchanged");
  console.log("CSP:", JSON.stringify(await b.csp()));
} catch (e) { console.log("ERR " + e.stack); await b.shot(shots + "/r05-err.png").catch(() => {}); console.log(await b.text().catch(() => "")); }
finally { b.close(); }
console.log(failed() ? "FAILED " + failed() : "ALL PASS");
process.exit(failed() ? 1 : 0);
