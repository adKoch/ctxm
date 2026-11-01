// The order of Compose's sources (REQ-003 §2.4): moving one, by the keyboard or by dragging its handle, and what the
// change says to a screen reader.

import type { Label } from "../api/types";

/** A source as Compose holds it: the template, and whether the new template follows its changes (ADR-017). */
export interface SourceChoice {
  template: Label;
  follow: boolean;
}

/** The list with the item at `from` moved to `to` (its index afterwards); the list itself when either is outside it. */
export function moved<T>(list: readonly T[], from: number, to: number): T[] {
  if (from < 0 || from >= list.length || to < 0 || to >= list.length || from === to) {
    return [...list];
  }
  const next = [...list];
  const [item] = next.splice(from, 1);
  next.splice(to, 0, item as T);
  return next;
}

/**
 * Where a dragged item goes: its index once the others whose middle is above the pointer stay before it.
 * `middles` are the vertical middles of every item in the order shown, the dragged one at `from` included.
 */
export function dropIndex(middles: readonly number[], from: number, pointer: number): number {
  return middles.filter((middle, at) => at !== from && middle < pointer).length;
}

/** Where a source is now, as a screen reader says it. */
export function placeOf(shown: string, at: number, count: number): string {
  return `${shown}, position ${at + 1} of ${count}`;
}
