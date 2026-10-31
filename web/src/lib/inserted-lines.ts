// Text with line breaks that the browser inserts (`insertText`: an input method committing text, or the DevTools
// protocol's `Input.insertText`) goes into an editable editor as one change of its own, at the page's selection,
// instead of through the browser's editing of the page that CodeMirror then reads back. Read back, an insertion that
// follows a selection change CodeMirror has not seen yet gave an extra empty line or was lost, in a plain CodeMirror
// editor too (TSK-049, `wiki/pages/web-ui/checks/browser-check.md`). Single-line text keeps CodeMirror's own handling.

import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { insertedText } from "./line-endings";

/** The extension for an editor whose text is sent back as content. */
export function insertedLines(): Extension {
  return EditorView.domEventHandlers({ beforeinput: insertLines });
}

function insertLines(event: InputEvent, view: EditorView): boolean {
  if (event.inputType !== "insertText" || !event.data?.includes("\n") || view.state.readOnly) {
    return false;
  }
  const { from, to } = browserSelection(view) ?? view.state.selection.main;
  const insert = insertedText(event.data);
  event.preventDefault();
  view.dispatch({
    changes: { from, to, insert },
    selection: { anchor: from + insert.length },
    userEvent: "input.type",
    scrollIntoView: true,
  });
  return true;
}

/** The page's selection in the editor, the range the browser would edit; CodeMirror's may not have caught up. */
function browserSelection(view: EditorView): { from: number; to: number } | undefined {
  const selection = view.dom.ownerDocument.getSelection();
  const anchorNode = selection?.anchorNode;
  const focusNode = selection?.focusNode;
  if (!selection || !anchorNode || !focusNode) {
    return undefined;
  }
  if (!view.contentDOM.contains(anchorNode) || !view.contentDOM.contains(focusNode)) {
    return undefined;
  }
  const anchor = view.posAtDOM(anchorNode, selection.anchorOffset);
  const head = view.posAtDOM(focusNode, selection.focusOffset);
  return { from: Math.min(anchor, head), to: Math.max(anchor, head) };
}
