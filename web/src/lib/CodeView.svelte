<script lang="ts">
// Read-only CodeMirror view of raw content: the text goes in as text (never HTML), control and invisible characters
// show as `\u{X}`, and CodeMirror's style sheets carry the page's CSP nonce. Long lines wrap (display only, REQ-002
// §2.4): every line reads in full without scrolling sideways and keeps its one line number.
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { onDestroy } from "svelte";
import { editorBasics } from "./editor";

interface Props {
  text: string;
  nonce: string | undefined;
  label: string;
}

let { text, nonce, label }: Props = $props();

let host: HTMLDivElement;
let view: EditorView | undefined;

function extensions() {
  return [
    editorBasics(nonce, label),
    EditorState.readOnly.of(true),
    EditorView.editable.of(false),
    EditorView.lineWrapping,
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
