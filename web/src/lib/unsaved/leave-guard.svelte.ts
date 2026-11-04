// The question before unsaved changes are dropped (REQ-004 §2.4). A move the UI makes (a link, a shortcut) waits for
// the answer; Back or Forward has already moved the address, so staying puts the screen's address back.

import type { Screen } from "../navigation";
import { addressOf } from "../routes";
import { entryFor } from "../routes-history";
import { hasUnsaved } from "./unsaved";

/** What each answer does. */
export interface Question {
  leave: () => void;
  stay: () => void;
}

export class LeaveGuard {
  /** The question shown; none while nothing asks. */
  question: Question | null = $state.raw(null);

  /** Runs `go` now, or once the user chooses to drop the unsaved changes. Ignored while a question is shown. */
  leave(go: () => void): void {
    if (this.question !== null) {
      return;
    }
    if (hasUnsaved()) {
      this.question = { leave: go, stay: () => {} };
      return;
    }
    go();
  }

  /**
   * The address moved without the UI (Back, Forward) away from `shown`: `follow` shows where it went, now or once the
   * user chooses to drop the unsaved changes. Staying puts `shown`'s address back as a new entry: the page cannot tell
   * Back from Forward, so it cannot step back to the entry it left.
   */
  moved(follow: () => void, shown: Screen | null): void {
    if (shown !== null && hasUnsaved()) {
      this.question = { leave: follow, stay: () => keepAddress(shown) };
      return;
    }
    follow();
  }

  /** The user drops the changes. */
  agree(): void {
    this.answered()?.leave();
  }

  /** The user stays with the changes. */
  refuse(): void {
    this.answered()?.stay();
  }

  private answered(): Question | null {
    const asked = this.question;
    this.question = null;
    return asked;
  }
}

function keepAddress(shown: Screen): void {
  window.history.pushState(entryFor(shown), "", addressOf(shown));
}
