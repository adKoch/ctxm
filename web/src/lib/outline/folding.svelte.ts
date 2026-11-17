// Which outline lines are folded (REQ-008 §2a.2): all unfolded at first, kept only while the outline is shown. Keyed
// by template: only a template's first appearance has lines under it, so a key names one toggle.

import type { Label } from "../api/types";

export class Folding {
  readonly #folded = $state<Record<string, boolean>>({});

  /** Prefixes the id of each branch's list, unique to its outline. */
  readonly idPrefix: string;
  /** Opens a template's page. */
  readonly open: (name: Label) => void;

  constructor(idPrefix: string, open: (name: Label) => void) {
    this.idPrefix = idPrefix;
    this.open = open;
  }

  isUnfolded(key: string): boolean {
    return !(this.#folded[key] ?? false);
  }

  toggle(key: string): void {
    this.#folded[key] = this.isUnfolded(key);
  }

  /** The id of the list under `key`'s line. */
  listId(key: string): string {
    return `${this.idPrefix}-${encodeURIComponent(key)}`;
  }
}
