// The web UI's keyboard shortcuts (REQ-002 §2.3): one plain key each, never with Ctrl, Alt or Cmd, so the browser
// keeps its own keys; never while the focus is where text is typed (a field or an editor), so the key is typed.

import type { Section } from "./shell/trail";

/** What a shortcut does: open a sidebar section, focus the filter, or show or hide the list of shortcuts. */
export type Shortcut = { kind: "section"; section: Section } | { kind: "filter" } | { kind: "list" };

/** One row of the list of shortcuts: the key as `KeyboardEvent.key` gives it, and what it does. */
export interface ShortcutKey {
  key: string;
  what: string;
  shortcut: Shortcut;
}

export const SHORTCUTS: ReadonlyArray<ShortcutKey> = [
  { key: "l", what: "Open the Library", shortcut: { kind: "section", section: "library" } },
  { key: "p", what: "Open Projects", shortcut: { kind: "section", section: "projects" } },
  { key: "c", what: "Open Compose", shortcut: { kind: "section", section: "compose" } },
  { key: "f", what: "Filter the templates or the projects by name", shortcut: { kind: "filter" } },
  { key: "?", what: "Show or hide this list", shortcut: { kind: "list" } },
];

/** The parts of a key press a shortcut depends on (a `KeyboardEvent` has them all). */
export type KeyPress = Pick<
  KeyboardEvent,
  "key" | "ctrlKey" | "metaKey" | "altKey" | "isComposing" | "repeat" | "defaultPrevented" | "target"
>;

/** The shortcut a key press asks for; none for any other key, a key with a modifier, or one typed as text. */
export function shortcutOf(press: KeyPress): Shortcut | null {
  if (!isPlainKey(press) || isTypedAt(press.target)) {
    return null;
  }
  // Caps Lock or Shift gives `L`: still the shortcut, as no browser key is a plain letter.
  const key = press.key.toLowerCase();
  return SHORTCUTS.find((entry) => entry.key === key)?.shortcut ?? null;
}

/** No Ctrl, Alt or Cmd (the browser's and the system's keys), no input method composing, no key held down. */
function isPlainKey(press: KeyPress): boolean {
  return !(
    press.ctrlKey ||
    press.metaKey ||
    press.altKey ||
    press.isComposing ||
    press.repeat ||
    press.defaultPrevented
  );
}

/** Where a key is text: a form field, an editable element, or any CodeMirror editor (read-only ones too). */
const TYPED_IN = 'input, textarea, select, [contenteditable]:not([contenteditable="false"]), .cm-editor';

/** Whether a key pressed with the focus on `target` is typed there rather than a shortcut. */
export function isTypedAt(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(TYPED_IN) !== null;
}
