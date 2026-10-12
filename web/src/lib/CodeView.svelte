<script lang="ts">
// Read-only CodeMirror view of raw content: the text goes in as text (never HTML), control and invisible characters
// show as `\u{X}`, and CodeMirror's style sheets carry the page's CSP nonce.
import { EditorState } from "@codemirror/state";
import { EditorView, highlightSpecialChars, lineNumbers } from "@codemirror/view";
import { onDestroy } from "svelte";
import { escapeUnicode, HIDDEN } from "./visible";

interface Props {
  text: string;
  nonce: string | undefined;
  label: string;
}

let { text, nonce, label }: Props = $props();

let host: HTMLDivElement;
let view: EditorView | undefined;

function renderHidden(code: number): HTMLElement {
  const span = document.createElement("span");
  span.className = "cm-ctxm-hidden";
  span.textContent = escapeUnicode(code);
  span.title = `invisible or control character U+${code.toString(16).toUpperCase().padStart(4, "0")}`;
  return span;
}

function extensions() {
  return [
    nonce === undefined ? [] : EditorView.cspNonce.of(nonce),
    EditorState.readOnly.of(true),
    EditorView.editable.of(false),
    EditorView.contentAttributes.of({ "aria-label": label }),
    lineNumbers(),
    highlightSpecialChars({ addSpecialChars: HIDDEN, render: renderHidden }),
    EditorView.theme({
      ".cm-ctxm-hidden": { color: "#b00020", fontStyle: "normal" },
      "&": { border: "1px solid #ccc" },
    }),
  ];
}

$effect(() => {
  const doc = text;
  if (view === undefined) {
    view = new EditorView({ parent: host, state: EditorState.create({ doc, extensions: extensions() }) });
  } else if (view.state.doc.toString() !== doc) {
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: doc } });
  }
});

onDestroy(() => view?.destroy());
</script>

<div class="code" bind:this={host}></div>
