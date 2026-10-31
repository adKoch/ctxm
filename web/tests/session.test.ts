// The token from the address fragment and the style nonce from the page.

import { describe, expect, it } from "vitest";
import { readStyleNonce, readToken } from "../src/lib/session.ts";

const TOKEN = "0123456789abcdef".repeat(4);

function sources(hash: string, stored: string | null = null) {
  const storage = new Map<string, string>();
  if (stored !== null) {
    storage.set("ctxm-token", stored);
  }
  const replaced: string[] = [];
  return {
    storage,
    replaced,
    input: {
      location: { hash, pathname: "/", search: "" },
      storage: {
        getItem: (key: string) => storage.get(key) ?? null,
        setItem: (key: string, value: string) => void storage.set(key, value),
      },
      history: {
        replaceState: (_data: unknown, _unused: string, url?: string | URL | null) => void replaced.push(String(url)),
      },
    },
  };
}

describe("readToken", () => {
  it("takes the token from #token= once, keeps it in sessionStorage and clears the address", () => {
    const { input, storage, replaced } = sources(`#token=${TOKEN}`);

    expect(readToken(input)).toBe(TOKEN);
    expect(storage.get("ctxm-token")).toBe(TOKEN);
    expect(replaced).toEqual(["/"]);
  });

  it("reads sessionStorage when the address has no token (a reload)", () => {
    const { input, replaced } = sources("", TOKEN);

    expect(readToken(input)).toBe(TOKEN);
    expect(replaced).toEqual([]);
  });

  it("leaves a screen's address as it is (a reload or a bookmark)", () => {
    const { input, replaced } = sources("#/project/%2Fhome%2Fme%2Fgame/local-diff", TOKEN);

    expect(readToken(input)).toBe(TOKEN);
    expect(replaced).toEqual([]);
  });

  it("refuses a token that is not 64 hex digits", () => {
    expect(readToken(sources("#token=abc").input)).toBeNull();
    expect(readToken(sources(`#token=${TOKEN.toUpperCase()}`).input)).toBeNull();
    expect(readToken(sources("", "nothex").input)).toBeNull();
  });
});

describe("readStyleNonce", () => {
  function page(content: string | null) {
    const document = new DOMParser().parseFromString("<html><head></head></html>", "text/html");
    if (content !== null) {
      const meta = document.createElement("meta");
      meta.setAttribute("name", "ctxm-csp-nonce");
      meta.setAttribute("content", content);
      document.head.append(meta);
    }
    return document;
  }

  it("reads the nonce the server wrote", () => {
    expect(readStyleNonce(page("r4nd0m"))).toBe("r4nd0m");
  });

  it("has none when the page was not served by ctxm (placeholder, empty or missing)", () => {
    expect(readStyleNonce(page("__CTXM_CSP_NONCE__"))).toBeUndefined();
    expect(readStyleNonce(page(""))).toBeUndefined();
    expect(readStyleNonce(page(null))).toBeUndefined();
  });
});
