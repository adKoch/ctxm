<script lang="ts">
// CodeMirror's merge view for a conflicted file: on the left the result the user edits (it starts as the file on
// disk, with its markers), on the right the template's side (`rendered`), read-only. Changed chunks are highlighted;
// a chunk's arrow takes the template's version into the result. Every edit is reported through `onchange`, as the
// file's text in the file's line endings (`line-endings.ts`).
// The result has an undo history (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z; Cmd on a Mac) for edits and taken chunks alike.
// Both editors get the page's CSP nonce; the merge view's own sizes are set through the DOM's style properties,
// which the CSP allows (only `style` attributes and elements are blocked).
import { history, historyKeymap } from "@codemirror/commands";
import { MergeView } from "@codemirror/merge";
import { EditorState } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";
import { onDestroy, onMount } from "svelte";
import { editorBasics } from "./editor";
import { insertedLines } from "./inserted-lines";
import { editableText, fileTextOf, type LineBreak, lineBreakOf } from "./line-endings";

interface Props {
  /** The result's text when the view opens. */
  result: string;
  /** The line break the file's style asks for (the file on disk's, or the template's for a missing file). */
  lineBreak: LineBreak;
  rendered: string;
  nonce: string | undefined;
  /** The file's path as shown. */
  path: string;
  onchange: (text: string) => void;
}

let { result, lineBreak, rendered, nonce, path, onchange }: Props = $props();

let host: HTMLDivElement;
let view: MergeView | undefined;

onMount(() => {
  const edited = editableText(result, lineBreak);
  const template = editableText(rendered, lineBreakOf(rendered));
  view = new MergeView({
    parent: host,
    a: {
      doc: edited.doc,
      extensions: [
        editorBasics(nonce, `resolution of ${path}`),
        edited.extension,
        history(),
        keymap.of(historyKeymap),
        insertedLines(),
        EditorState.phrases.of({ "Revert this chunk": "take the template's side of this chunk" }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onchange(fileTextOf(update.state));
          }
        }),
      ],
    },
    b: {
      doc: template.doc,
      extensions: [
        editorBasics(nonce, `template's side of ${path}`),
        template.extension,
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
