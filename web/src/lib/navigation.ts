// The UI's screens. Names and paths are Labels: `raw` goes to the server, `shown` to the screen.

import type { ApiClient } from "./api/client";
import type { Label, Resolved, Version } from "./api/types";

export type Screen =
  | { kind: "library" }
  /** `version`: an earlier version, shown read-only; none for the latest. The address names it, so reload keeps it. */
  | { kind: "template"; name: Label; version?: Version }
  /** `presets`: ordered raw preset names applied to the preview; omitted or empty when none. */
  | { kind: "preview"; name: Label; presets?: string[] }
  /** The template editor (REQ-004): a template written from scratch, or a local one changed. */
  | { kind: "new-template" }
  | { kind: "edit-template"; name: Label }
  | { kind: "fragment"; path: Label }
  | { kind: "compose" }
  | { kind: "projects" }
  /** `resolved`: the resolution just written, said above the status read after it. */
  | { kind: "project"; project: Label; resolved?: Resolved }
  | { kind: "local-diff"; project: Label }
  | { kind: "incoming"; project: Label }
  /** What applying the project's draft would write, read-only (REQ-009 §2.4). */
  | { kind: "draft"; project: Label }
  | { kind: "conflict"; project: Label; file: Label };

/** What every screen gets from the app. */
export interface ScreenContext {
  api: ApiClient;
  /** The page's CSP style nonce for CodeMirror (none outside `ctxm serve`). */
  nonce: string | undefined;
  /**
   * Shows `screen` at its own address, a new history entry. `then` runs once the address and the app's screen have
   * moved, after the leave question if one is asked (never if the user stays), and in the same task: before the next
   * screen is built, which happens when the app's state is next flushed. So `then` can leave word for the next screen
   * to read at mount (`versions/selector-focus.ts`); to act on the built screen it awaits `tick()` first
   * (`shell/Shortcuts.svelte`). The version tests fail if this order changes.
   */
  open: (screen: Screen, then?: () => void) => void;
  /** Shows `screen` in place of the current one, at its address (the browser's Back then skips the current one). */
  replace: (screen: Screen) => void;
}
