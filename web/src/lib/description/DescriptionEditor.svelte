<script lang="ts">
// A description's raw Markdown in an editable CodeMirror (REQ-003 §2.3): for changing a template's description, or
// writing a new one (Compose). The text goes in as text, hidden characters show as `\u{X}`, long lines wrap, and every
// edit is reported through `onchange` in the text's own line endings (`line-endings.ts`). Tab leaves the editor.
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { EditorState } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";
import { onDestroy, onMount } from "svelte";
import { editorBasics } from "../editor";
import { editableText, fileTextOf, lineBreakOf } from "../line-endings";

interface Props {
  /** The text when the editor opens. */
  text: string;
  nonce: string | undefined;
  /** Names the editor for assistive technology. */
  label: string;
  onchange: (text: string) => void;
  /** Whether the editor takes the focus when it opens (after the user asked for it). */
  focus?: boolean;
}

let { text, nonce, label, onchange, focus = false }: Props = $props();

let host: HTMLDivElement;
let view: EditorView | undefined;

onMount(() => {
  const editable = editableText(text, lineBreakOf(text));
  view = new EditorView({
    parent: host,
    state: EditorState.create({
      doc: editable.doc,
      extensions: [
        editorBasics(nonce, label),
        editable.extension,
        history(),
        keymap.of([...defaultKeymap, ...historyKeymap]),
        EditorView.lineWrapping,
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onchange(fileTextOf(update.state));
          }
        }),
      ],
    }),
  });
  if (focus) {
    view.focus();
  }
});

onDestroy(() => view?.destroy());
</script>

<div class="description-editor" bind:this={host}></div>

<style>
.description-editor :global(.cm-content) {
  min-height: 6rem;
}
</style>
