// Which outline lines are folded (REQ-008 §2a.2): all unfolded at first, kept only while the outline is shown. Keyed
// by place, not by template: a template with two parents folds at each place on its own (REQ-008 amendment 1).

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

  isUnfolded(place: string): boolean {
    return !(this.#folded[place] ?? false);
  }

  toggle(place: string): void {
    this.#folded[place] = this.isUnfolded(place);
  }

  /** The id of the list under the line at `place`: a place is unique and holds no space, so the id is too. */
  listId(place: string): string {
    return `${this.idPrefix}-${place}`;
  }
}
