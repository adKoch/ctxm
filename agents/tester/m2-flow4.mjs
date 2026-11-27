import { start, sleep, git, tools, assert, failed } from "./m2-lib.mjs";
const [root, ctxm] = process.argv.slice(2);
const b = await start(root, ctxm); const t = tools(b);
const count = () => Number(git(root, "rev-list", "--count", "HEAD").trim());
const err = () => b.ev(`[...document.querySelectorAll('[role=alert],.error,[role=status]')].map(e=>e.innerText).join(' || ')`);
const live = () => b.ev(`JSON.stringify({scripts:document.querySelectorAll('script').length,img:document.querySelectorAll('main img,main iframe,main object,main embed,main svg script').length,jsa:[...document.querySelectorAll('a[href]')].filter(a=>/^\\s*javascript:/i.test(a.getAttribute('href'))).length,onattr:[...document.querySelectorAll('*')].filter(e=>[...e.attributes].some(a=>/^on/i.test(a.name))).length,pwn:window.__pwn||0})`);
const RLO = "\u202E", ZW = "\u200B";
const overflow = () => b.ev(`JSON.stringify({sw:document.documentElement.scrollWidth,cw:document.documentElement.clientWidth,bw:document.body.scrollWidth})`);
try {
  await b.goto("");
  await b.ev("window.__pwn=0");
  // ---- hostile edit of the hostile template
  await b.goto("#/template/hostile/edit"); await sleep(600);
  console.log((await b.text()).split("\n").slice(6,30).join(" | "));
  console.log("live:", await live());
  const c0 = count();
  await t.setCM("content of file 1", ["hostile " + RLO + "txt" + ZW + "z", "<script>window.__pwn=1</script>"]);
  await sleep(700);
  await b.click("Save"); await sleep(800);
  console.log("after save hash", await b.ev("location.hash"), "err:", await err());
  console.log("commits +", count() - c0, "pwn", await b.ev("window.__pwn"));
  console.log(git(root, "show", "HEAD:local/fragments/hostile/f.txt").replace(RLO,"<RLO>").replace(ZW,"<ZWSP>"));
  // ---- hostile new template
  const mk = '<img src=x onerror="window.__pwn=2">';
  await b.goto("#/new-template"); await sleep(400);
  await t.setField("input[name=name]", mk);
  await t.setCM("content of the description", ["# <script>window.__pwn=3</script>", "", "[click](javascript:window.__pwn=4) <img src=x onerror=\"window.__pwn=5\"> <a href=\"javascript:1\">x</a>", "", "```", "<b>code</b>", "```"]);
  await b.click("Add a file");
  await t.setField("[aria-label='target of file 1']", "docs/<b>x</b>.md");
  await t.setCM("content of file 1", ["# T <img src=x onerror=\"window.__pwn=6\">", "[j](javascript:window.__pwn=7)", "ev" + RLO + "il" + ZW + "x", "<iframe src=//evil></iframe>"]);
  await sleep(800);
  console.log("note:", await err());
  // preview both
  await b.ev(`[...document.querySelectorAll('button')].filter(x=>x.textContent.trim()==='Preview').forEach(x=>x.click())`); await sleep(500);
  console.log("live after previews:", await live());
  const l = JSON.parse(await live()); assert(l.img === 0 && l.jsa === 0 && l.onattr === 0, "M: nothing hostile live in previews");
  await b.shot(root + "/../hostile-preview.png");
  await b.click("Save"); await sleep(800);
  console.log("save hash:", await b.ev("location.hash"), "err:", await err());
  console.log((await b.text()).split("\n").slice(5,25).join(" | "));
  console.log("live after save:", await live(), "pwn", await b.ev("window.__pwn"));
  const nl = JSON.parse(await live());
  assert(nl.img === 0 && nl.jsa === 0 && nl.onattr === 0 && (await b.ev("window.__pwn")) === 0, "M: nothing live on saved template screen");
  console.log("CSP:", JSON.stringify(await b.csp()));
  // library view and hostile name list
  await b.goto("#/library"); await sleep(400);
  console.log("live in library:", await live());
  // saved-then-leave: no question
  await b.ev(`[...document.querySelectorAll('nav a,nav button')].find(e=>e.textContent.trim()==='Projects').click()`); await sleep(300);
  assert(!(await b.ev("!!document.querySelector('dialog[open]')")), "N: nothing asks after save");
} catch (e) { console.log("ERR", e.message.slice(0,600)); await b.shot(root + "/../err4.png").catch(()=>{}); } finally { b.close(); console.log("FAILS", failed()); process.exit(0); }
