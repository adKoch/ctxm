// Browse and preview against the contract stub: names as `shown`, fragments read-only in CodeMirror, withheld
// content, errors.

import { afterEach, describe, expect, it } from "vitest";
import { ContractStub, HOSTILE, label } from "../stub/contract.ts";
import { click, type Mounted, mountApp, settle, texts } from "./helpers.ts";

const NBSP = String.fromCodePoint(0xa0);

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

describe("browsing the library", () => {
  it("lists the templates by their shown names, never raw", async () => {
    app = mountApp();
    await settle();

    const names = texts(app.root, ".templates .shown");
    // The contract's example: an NBSP in the name arrives escaped as `game\u{a0}art`.
    expect(names).toContain("game\\u{a0}art");
    expect(names).toContain("invoice\\u{202e}exe.md");
    expect(names).toContain("zero\\u{200b}width");
    expect(app.root.textContent).not.toContain(HOSTILE.rlo);
    expect(app.root.textContent).not.toContain(HOSTILE.zwsp);
    expect(app.root.textContent).toContain("/home/me/library");
  });

  it("shows markup in a name as text, not as HTML", async () => {
    app = mountApp();
    await settle();

    expect(texts(app.root, ".templates .shown")).toContain(label(HOSTILE.markup).shown);
    expect(app.root.querySelector("img")).toBeNull();
  });

  it("opens a template with its entries, then its flattened preview", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");

    expect(app.root.querySelector("h2")?.textContent).toBe("Template rust");
    expect(texts(app.root, ".items li")).toEqual([
      expect.stringContaining("claude-base"),
      expect.stringMatching(/rust\/CLAUDE\.md\s*→\s*CLAUDE\.md\s*markdown-merge/),
    ]);

    await click(app.root, "Preview flattened");
    const rows = [...app.root.querySelectorAll(".entries tbody tr")].map((row) =>
      [...row.querySelectorAll("td")].map((cell) => cell.textContent?.trim()),
    );
    expect(rows).toEqual([
      ["1", "CLAUDE.md", "claude/CLAUDE.md", "markdown-merge", "rendered", "claude-base"],
      ["2", "CLAUDE.md", "rust/CLAUDE.md", "default", "plain", "rust"],
    ]);
    expect(texts(app.root, ".variables dt")).toEqual(["lang"]);
  });

  it("sends the raw name back, percent-encoded", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "game\\u{a0}art");

    const detail = app.calls.map((call) => new URL(call.url)).find((url) => url.pathname.endsWith("/detail"));
    expect(detail?.searchParams.get("name")).toBe(`game${NBSP}art`);
    expect(app.root.querySelector("h2")?.textContent).toBe("Template game\\u{a0}art");
  });
});

describe("fragments", () => {
  it("shows a file read-only in CodeMirror with hidden characters escaped", async () => {
    app = mountApp({ nonce: "n0nce" });
    await settle();
    await click(app.root, "rust");
    await click(app.root, "rust/CLAUDE.md");

    const editor = app.root.querySelector(".cm-content");
    expect(editor).not.toBeNull();
    expect(editor?.getAttribute("contenteditable")).toBe("false");
    expect(editor?.getAttribute("aria-readonly")).toBe("true");
    expect(texts(app.root, ".cm-ctxm-hidden")).toEqual(["\\u{202e}", "\\u{200b}", "\\u{0}"]);
    // An NBSP is a space, not hidden: it stays as it is.
    expect(editor?.textContent).toContain(`an NBSP ${NBSP} and`);
  });

  it("gives CodeMirror the page's style nonce", async () => {
    app = mountApp({ nonce: "n0nce" });
    await settle();
    await click(app.root, "rust");
    await click(app.root, "rust/CLAUDE.md");

    const editorStyles = [...document.querySelectorAll("style")].filter((style) => style.textContent?.includes(".cm-"));
    expect(editorStyles.length).toBeGreaterThan(0);
    expect(editorStyles.map((style) => style.getAttribute("nonce"))).toEqual(editorStyles.map(() => "n0nce"));
  });

  it("wraps long lines in the viewer instead of cutting them off", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    await click(app.root, "rust/CLAUDE.md");

    expect(app.root.querySelector(".cm-content")?.classList.contains("cm-lineWrapping")).toBe(true);
  });

  it("says a denylisted fragment's content is withheld instead of showing it", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "claude-base");
    await click(app.root, "claude-base/.env");

    expect(app.root.querySelector(".withheld")?.textContent).toContain("withheld");
    expect(app.root.querySelector(".withheld")?.textContent).toContain("ctxm diff");
    expect(app.root.querySelector(".cm-content")).toBeNull();
  });

  it("marks an executable file prominently", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "claude-base");
    await click(app.root, "hooks/check.sh");

    expect(app.root.querySelector(".mark")?.textContent).toContain("EXECUTABLE");
    expect(app.root.querySelector(".cm-content")?.textContent).toContain("cargo test");
  });

  it("lists a directory fragment's files, each of which opens", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "claude-base");
    await click(app.root, "skills/review");

    expect(app.root.querySelector(".cm-content")).toBeNull();
    await click(app.root, "skills/review/SKILL.md");
    expect(app.root.querySelector("h2")?.textContent).toBe("Fragment skills/review/SKILL.md");
    expect(app.root.querySelector(".cm-content")).not.toBeNull();
  });
});

describe("errors", () => {
  it("shows the server's error word and message", async () => {
    app = mountApp();
    await settle();
    app.stub.answer = () => ({
      status: 422,
      body: {
        error: "library-error",
        message: "templates link in a cycle: a -> b -> a",
        cli: { code: 1, meaning: "error" },
      },
    });
    await click(app.root, "rust");

    const alert = app.root.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain("library-error");
    expect(alert?.textContent).toContain("templates link in a cycle: a -> b -> a");
    expect(texts(app.root, 'nav[aria-label="Breadcrumb"] a')).toContain("Library");
  });

  it("shows a refused token as the server's message", async () => {
    const stub = new ContractStub();
    stub.answer = () => ({ status: 401, body: stub.examples.of("getLibrary", "401", "noToken") });
    app = mountApp({ stub });
    await settle();

    expect(texts(app.root, '[role="alert"] .message')).toEqual([
      "this request does not carry the token of this server's start",
      "this request does not carry the token of this server's start",
    ]);
  });
});
