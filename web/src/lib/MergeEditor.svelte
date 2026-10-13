<script lang="ts">
// CodeMirror's merge view for a conflicted file: on the left the result the user edits (it starts as the file on
// disk, with its markers), on the right the template's side (`rendered`), read-only. Changed chunks are highlighted;
// a chunk's arrow takes the template's version into the result. Every edit is reported through `onchange`.
// Both editors get the page's CSP nonce; the merge view's own sizes are set through the DOM's style properties,
// which the CSP allows (only `style` attributes and elements are blocked). Each side keeps its own line endings, so
// the result reported is the file's text with only the user's edits (`line-endings.ts`).
import { MergeView } from "@codemirror/merge";
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { onDestroy, onMount } from "svelte";
import { editorBasics } from "./editor";
import { keepLineEndings, textOf } from "./line-endings";

interface Props {
  /** The result's text when the view opens. */
  result: string;
  rendered: string;
  nonce: string | undefined;
  /** The file's path as shown. */
  path: string;
  onchange: (text: string) => void;
}

let { result, rendered, nonce, path, onchange }: Props = $props();

let host: HTMLDivElement;
let view: MergeView | undefined;

onMount(() => {
  view = new MergeView({
    parent: host,
    a: {
      doc: result,
      extensions: [
        editorBasics(nonce, `resolution of ${path}`),
        keepLineEndings(result),
        EditorState.phrases.of({ "Revert this chunk": "take the template's side of this chunk" }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onchange(textOf(update.state));
          }
        }),
      ],
    },
    b: {
      doc: rendered,
      extensions: [
        editorBasics(nonce, `template's side of ${path}`),
        keepLineEndings(rendered),
        EditorState.readOnly.of(true),
        EditorView.editable.of(false),
      ],
    },
    revertControls: "b-to-a",
    highlightChanges: true,
    gutter: true,
  });
});

onDestroy(() => view?.destroy());
</script>

<div class="merge-heads">
  <span>The result (editable; it starts as the file on disk)</span>
  <span>The template's side (read-only)</span>
</div>
<div class="merge" bind:this={host}></div>

<style>
.merge-heads {
  display: grid;
  grid-template-columns: 1fr 1fr;
  font-weight: bold;
}
</style>
