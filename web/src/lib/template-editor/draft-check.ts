// The draft checked while it is written (`checkTemplate`, TSK-093, ADR-019 §4): a short pause after the last change,
// then the server works the save out without storing it and answers each entry's code marks, or the refusal the save
// would get. Only the answer to the latest draft is used.

import type { AuthorRequest, CheckedTemplate, Mark } from "../api/types";

/** The pause after the last change before the draft is checked, so typing sends no request per key. */
export const CHECK_PAUSE_MS = 250;

/** What a check found: each entry's marks by the draft entry's id, or the refusal a save would get now. */
export type CheckOutcome = { kind: "checked"; marks: Map<number, Mark[]> } | { kind: "refused"; error: unknown };

/** `check` asks the server as the save would be checked, `found` takes each latest outcome. */
export interface CheckWiring {
  check: (request: AuthorRequest) => Promise<CheckedTemplate>;
  found: (outcome: CheckOutcome) => void;
}

export class DraftCheck {
  readonly #wiring: CheckWiring;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #asked = 0;

  constructor(wiring: CheckWiring) {
    this.#wiring = wiring;
  }

  /** Checks `request` after the pause, unless another draft comes first; `ids`: its entries' draft ids, in order. */
  schedule(request: AuthorRequest, ids: number[]): void {
    this.stop();
    this.#timer = setTimeout(() => this.#run(request, ids), CHECK_PAUSE_MS);
  }

  /** Drops the pending check and any answer still on its way. */
  stop(): void {
    clearTimeout(this.#timer);
    this.#asked += 1;
  }

  async #run(request: AuthorRequest, ids: number[]): Promise<void> {
    const asked = this.#asked;
    const outcome = await this.#outcomeOf(request, ids);
    if (asked === this.#asked) {
      this.#wiring.found(outcome);
    }
  }

  async #outcomeOf(request: AuthorRequest, ids: number[]): Promise<CheckOutcome> {
    try {
      const checked = await this.#wiring.check(request);
      return { kind: "checked", marks: marksById(checked, ids) };
    } catch (error) {
      return { kind: "refused", error };
    }
  }
}

/** The answer lists the entries in the request's order. */
function marksById(checked: CheckedTemplate, ids: number[]): Map<number, Mark[]> {
  const marks = new Map<number, Mark[]>();
  checked.entries.forEach((entry, index) => {
    if (entry.kind === "fragment" && ids[index] !== undefined) {
      marks.set(ids[index], entry.marks);
    }
  });
  return marks;
}
