---
id: TSK-nnn
title: Multi-line text inserted by an input method adds no extra line in the merge view
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-020]
scope: [web/src/lib/line-endings.ts, web/src/lib/MergeEditor.svelte, web/tests/**, wiki/pages/web-ui/**]
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: [milestone 4 test (tester)]
approved_by:
---
## Must read

## Goal
At the milestone 4 test, multi-line text inserted into the merge view's result editor through the browser's text
insertion (`Input.insertText` over the DevTools protocol, the path an input method that commits text takes) gave an
extra empty line after the first line in 15 of 30 runs (LF and CRLF files alike), and that line reached the reviewed
diff once. Typing, a real paste and a synthetic paste were clean (60 of 60). It was not checked whether a plain
CodeMirror without ctxm's extensions does the same. The outcome wanted: the cause is known, and if ctxm's editor
extensions cause it, multi-line inserted text adds exactly its own lines.

## Acceptance criteria
```gherkin
Scenario: multi-line inserted text adds exactly its lines
  Given a file open in the merge view
  When multi-line text is inserted through the browser's text insertion
  Then the result holds exactly that text in the file's line-ending style, with no extra line
```

## Testing notes
Reproduce with the tester's driver: `INSERT=native REPEAT=10 agents/tester/run-m4-browser.sh <scratch>`
(wiki/pages/web-ui/browser-check.md); compare with a plain CodeMirror editor.
