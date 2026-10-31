// What a history entry keeps besides its address: the screen it showed, with the server's Labels, so back, forward
// and reload show it again without asking the server for its names. The page writes these entries itself; an entry
// whose screen is not the one its address names (an address edited by hand) is not used.

import type { Screen } from "./navigation";
import { addressOf } from "./routes";

/**
 * A history entry's state: its screen, nothing more. Back and Forward are the browser's own, so the UI counts no
 * entries (the count fed its Back button, which went in TSK-061).
 */
export interface Entry {
  screen: Screen;
}

/**
 * The state to keep for a screen. A resolution just written is said once: going back to it or reloading it shows
 * the status without that note.
 */
export function entryFor(screen: Screen): Entry {
  if (screen.kind === "project") {
    return { screen: { kind: "project", project: screen.project } };
  }
  return { screen };
}

/** The entry kept in `state` when it shows the screen `address` names; `null` otherwise. */
export function entryAt(state: unknown, address: string): Entry | null {
  if (!isEntry(state)) {
    return null;
  }
  try {
    return addressOf(state.screen) === address ? state : null;
  } catch {
    // A state of an earlier page version whose screen lacks a name.
    return null;
  }
}

// A state of an earlier page version also holds a depth; only its screen is read.
function isEntry(state: unknown): state is Entry {
  if (typeof state !== "object" || state === null) {
    return false;
  }
  const { screen } = state as Partial<Entry>;
  return typeof screen === "object" && screen !== null && "kind" in screen;
}
