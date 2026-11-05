import { start, sleep, git, tools, assert, failed } from "./m2-lib.mjs";
import { execFileSync } from "node:child_process";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm); const t = tools(b);
const count = () => Number(git(root, "rev-list", "--count", "HEAD").trim());
try {
  await b.goto("");
  // ---- A: create
  const c0 = count();
  await b.click("New template");
  await t.setField("input[name=name]", "webt");
  await t.setCM("content of the description", ["# Web template", "", "made in the *browser*"]);
  await b.click("Add a variable");
  await t.setField("[aria-label='name of variable 1']", "who");
  await t.setField("[aria-label='default of variable 1']", "world");
  await b.click("Add a file");
  await t.setField("[aria-label='target of file 1']", "CLAUDE.md");
  await t.setSelect("merge type of file 1", "markdown-merge");
  await t.check("render file 1", true);
  await t.setCM("content of file 1", ["# Hello {{ who }}", "", "Line two"]);
  await b.click("Add a file");
  await t.setField("[aria-label='target of file 2']", ".claude/hooks/run.sh");
  await t.setSelect("merge type of file 2", "replace");
  await t.setCM("content of file 2", ["#!/bin/sh", "echo hi"]);
  await sleep(900);
  let txt = await b.text();
  console.log(txt);
  assert(/CAN RUN CODE/.test(txt), "A: hook marked CAN RUN CODE before save");
  // markdown preview for file 1
  const previews = await b.ev(`[...document.querySelectorAll('button')].filter(x=>x.textContent.trim()==='Preview').length`);
  assert(previews >= 2, "A: Preview buttons for description and .md file (" + previews + ")");
  assert(count() === c0, "A: nothing committed before Save");
  await b.shot(root + "/../a-form.png");
  await b.click("Save"); await sleep(800);
  txt = await b.text(); console.log(txt);
  assert((await b.ev("location.hash")) === "#/template/webt", "A: opens template screen " + (await b.ev("location.hash")));
  assert(count() === c0 + 1, "A: exactly one commit");
  console.log(git(root, "show", "--stat", "HEAD"));
  const proj = root + "/newproj"; execFileSync("mkdir", ["-p", proj]);
  const env = { PATH: process.env.PATH, HOME: root + "/home", CTXM_LIBRARY: root + "/lib" };
  let out = "";
  try { out = execFileSync("sh", ["-c", `echo y | ${ctxm} -C ${proj} apply webt 2>&1`], { env, encoding: "utf8" }); } catch (e) { out = e.stdout + e.stderr; }
  console.log(out);
  const fs = await import("node:fs");
  const md = fs.existsSync(proj + "/CLAUDE.md") ? fs.readFileSync(proj + "/CLAUDE.md", "utf8") : "MISSING";
  console.log(JSON.stringify(md));
  assert(md.includes("Hello world"), "A: apply renders variable");
  assert(fs.existsSync(proj + "/.claude/hooks/run.sh"), "A: hook applied");
  // ---- B: edit
  const c1 = count();
  await b.click("webt".length ? "Edit template" : "");
  await sleep(500); console.log(await b.text());
  await t.setCM("content of file 1", ["# Changed {{ who }}", "", "second"]);
  await t.setField("[aria-label='target of file 1']", "README.md");
  await b.click("remove file 2");
  await b.click("Add a file");
  await t.setField("[aria-label='target of file 2']", "notes/extra.txt");
  await t.setCM("content of file 2", ["extra"]);
  await t.setField("[aria-label='default of variable 1']", "there");
  await b.click("Save"); await sleep(800);
  console.log(await b.text());
  assert(count() === c1 + 1, "B: one commit for edit");
  console.log(git(root, "show", "--stat", "HEAD"));
  console.log(git(root, "show", "HEAD:local/templates/webt/template.toml"));
  console.log("CSP:", JSON.stringify(await b.csp()));
} catch (e) { console.log("ERR", e.message); await b.shot(root + "/../err.png").catch(()=>{}); } finally { b.close(); console.log("FAILS", failed()); process.exit(0); }
