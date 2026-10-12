// The UI's screens. Names and paths are Labels: `raw` goes to the server, `shown` to the screen.

import type { ApiClient } from "./api/client";
import type { Label } from "./api/types";

export type Screen =
  | { kind: "library" }
  | { kind: "template"; name: Label }
  | { kind: "preview"; name: Label }
  | { kind: "fragment"; path: Label }
  | { kind: "compose" };

/** What every screen gets from the app. */
export interface ScreenContext {
  api: ApiClient;
  /** The page's CSP style nonce for CodeMirror (none outside `ctxm serve`). */
  nonce: string | undefined;
  open: (screen: Screen) => void;
}
