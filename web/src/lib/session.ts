// What the page gets from the server besides the API: the start token (the address fragment `#token=`, never sent to
// a server) and the CSP style nonce (a meta element). docs/api/README.md, Security.

const TOKEN_KEY = "ctxm-token";
const TOKEN = /^[0-9a-f]{64}$/;
const NONCE_PLACEHOLDER = "__CTXM_CSP_NONCE__";

export interface TokenSources {
  location: Pick<Location, "hash" | "pathname" | "search">;
  storage: Pick<Storage, "getItem" | "setItem">;
  history: Pick<History, "replaceState">;
}

/**
 * The start token: from `#token=<64 hex>` once, kept in `sessionStorage`, and the fragment removed from the address
 * so it is not left in the address bar or the history. Later loads of the tab read `sessionStorage`.
 */
export function readToken({ location, storage, history }: TokenSources): string | null {
  const fromFragment = new URLSearchParams(location.hash.replace(/^#/, "")).get("token");
  if (fromFragment !== null) {
    history.replaceState(null, "", location.pathname + location.search);
    if (TOKEN.test(fromFragment)) {
      storage.setItem(TOKEN_KEY, fromFragment);
      return fromFragment;
    }
  }
  const stored = storage.getItem(TOKEN_KEY);
  return stored !== null && TOKEN.test(stored) ? stored : null;
}

/** The style nonce the server wrote into the page, for CodeMirror; none while the page is not served by ctxm. */
export function readStyleNonce(document: Pick<Document, "querySelector">): string | undefined {
  const content = document.querySelector('meta[name="ctxm-csp-nonce"]')?.getAttribute("content") ?? "";
  return content === "" || content === NONCE_PLACEHOLDER ? undefined : content;
}
