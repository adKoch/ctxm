// What every CodeMirror editor of the UI has: the page's CSP style nonce for its style sheets, line numbers, and
// control and invisible characters shown as `\u{X}` (the text goes in as text, never HTML).

import type { Extension } from "@codemirror/state";
import { EditorView, highlightSpecialChars, lineNumbers } from "@codemirror/view";
import { escapeUnicode, HIDDEN } from "./visible";

function renderHidden(code: number): HTMLElement {
  const span = document.createElement("span");
  span.className = "cm-ctxm-hidden";
  span.textContent = escapeUnicode(code);
  span.title = `invisible or control character U+${code.toString(16).toUpperCase().padStart(4, "0")}`;
  return span;
}

/** The shared extensions; `label` names the editor's content for assistive technology (and the tests). */
export function editorBasics(nonce: string | undefined, label: string): Extension[] {
  return [
    nonce === undefined ? [] : EditorView.cspNonce.of(nonce),
    EditorView.contentAttributes.of({ "aria-label": label }),
    lineNumbers(),
    highlightSpecialChars({ addSpecialChars: HIDDEN, render: renderHidden }),
    EditorView.theme({
      ".cm-ctxm-hidden": { color: "#b00020", fontStyle: "normal" },
      "&": { border: "1px solid #ccc" },
    }),
  ];
}
