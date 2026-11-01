// 0.3.0-rc.2 TSK-080: reading width of rendered Markdown at 1900/1280/400 px, light and dark.
// Usage: node r05-width80.mjs <root> <ctxm> <shots>   (root made by m4-setup.sh; adds its own template and fragment)
import { start, sleep } from "./m1-lib.mjs";
import { execFileSync } from "node:child_process";
import { writeFileSync, mkdirSync } from "node:fs";
const [root, ctxm, shots] = process.argv.slice(2);
const env = { PATH: process.env.PATH, HOME: root + "/home", CTXM_LIBRARY: root + "/lib", GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@t", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@t" };
const L = root + "/lib/local"; mkdirSync(L + "/templates/prose", { recursive: true }); mkdirSync(L + "/fragments/prose", { recursive: true });
const para = (n) => ("Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor ".repeat(n)).trim();
const md = `# ${para(3)}\n\n${para(6)}\n\n- ${para(4)}\n- ${para(4)}\n\n1. ${para(4)}\n\n> ${para(4)}\n\n## ${para(3)}\n\n| ${Array.from({length:14},(_,i)=>"column-header-number-"+i).join(" | ")} |\n|${" --- |".repeat(14)}\n| ${Array.from({length:14},(_,i)=>"cell-value-of-some-length-"+i).join(" | ")} |\n\n\`\`\`\n${"let very_long_code_line = call_something(argument_one, argument_two, argument_three, argument_four); ".repeat(4)}\n\`\`\`\n\nend.\n`;
writeFileSync(L + "/fragments/prose/DOC.md", md);
const desc = (para(6) + "\n\n- " + para(4) + "\n\n" + para(6)).replace(/\n/g, "\\n");
writeFileSync(L + "/templates/prose/template.toml", `[template]\ndescription = "${desc}"\n\n[[entry]]\nfragment = "prose/DOC.md"\ntarget = "DOC.md"\nmerge-type = "replace"\n`);
execFileSync("git", ["-C", root + "/lib", "add", "-A"], { env }); execFileSync("git", ["-C", root + "/lib", "commit", "-qm", "prose"], { env });
const b = await start(root, ctxm); const { ev, goto, size, scheme } = b;
let fails = 0;
const ok = (n, c, i = "") => { console.log((c ? "PASS " : "FAIL ") + n + (c ? "" : " :: " + i)); if (!c) fails++; };
const open = async (h) => { await ev(`location.hash=${JSON.stringify(h.slice(1))}`); await sleep(800); };
// per element kind: max characters on one rendered line, left edge, right edge
const MEASURE = `(()=>{const a=document.querySelector('article.markdown, article[aria-label]');if(!a)return null;
const res={prose:0,left:[],proseRight:0,table:null,pre:null,sw:document.documentElement.scrollWidth,iw:innerWidth,aL:a.getBoundingClientRect().left,aR:a.getBoundingClientRect().right};
const els=[...a.querySelectorAll('p,li,blockquote,h1,h2,h3,h4,h5,h6')].filter(e=>!e.closest('table,pre'));
for(const e of els){const w=document.createTreeWalker(e,NodeFilter.SHOW_TEXT);const lines=new Map();let n;while(n=w.nextNode()){for(let i=0;i<n.length;i++){const r=document.createRange();r.setStart(n,i);r.setEnd(n,i+1);const q=r.getClientRects()[0];if(!q)continue;const k=Math.round(q.top);lines.set(k,(lines.get(k)||0)+1);res.proseRight=Math.max(res.proseRight,q.right);}}
res.prose=Math.max(res.prose,...lines.values());}
const bl=a.querySelector('p');res.left=[a.getBoundingClientRect().left, bl&&bl.getBoundingClientRect().left];
const t=a.querySelector('table');if(t){const r=t.getBoundingClientRect();res.table={w:r.width,sw:t.scrollWidth,cw:t.clientWidth}}
const p=a.querySelector('pre');if(p){const r=p.getBoundingClientRect();res.pre={w:r.width}}
return res})()`;
await goto(b.address);
for (const mode of ["light", "dark"]) {
  await scheme(mode);
  for (const w of [1900, 1280, 400]) {
    await size(w, 900, w < 500);
    for (const [name, h] of [["preview", "#/fragment/prose%2FDOC.md"], ["description", "#/template/prose"]]) {
      await open(h);
      if (name === "preview") { await b.click("Preview"); await sleep(400); }
      const m = await ev(MEASURE); const t = `${mode} ${w} ${name}`;
      if (!m) { ok(`article present ${t}`, false); continue; }
      ok(`no sideways scroll ${t}`, m.sw <= m.iw, JSON.stringify(m));
      if (w >= 1280) ok(`prose <= ~86 chars/line ${t}`, m.prose >= 40 && m.prose <= 90, JSON.stringify(m));
      else ok(`narrow prose fits ${t}`, m.proseRight <= m.iw, JSON.stringify(m));
      ok(`prose at left edge ${t}`, Math.abs(m.left[0] - m.left[1]) < 2, JSON.stringify(m.left));
      if (name === "preview" && w === 1900) {
        ok(`table/pre use room beyond prose ${t}`, m.pre && m.pre.w > 700 && m.table && m.table.w > 700, JSON.stringify(m));
      }
      console.log(`  ${t}: prose max ${m.prose} chars, table ${JSON.stringify(m.table)}, pre ${JSON.stringify(m.pre)}`);
      if (mode === "light" || w === 1900) await b.page("Page.captureScreenshot", { format: "png" }).then((r) => writeFileSync(`${shots}/r05-${mode}-${w}-${name}.png`, Buffer.from(r.data, "base64")));
    }
  }
}
console.log("CSP:", JSON.stringify(await ev("window.__csp")));
console.log(fails ? "FAILS " + fails : "ALL PASS");
b.stop(); process.exit(fails ? 1 : 0);
