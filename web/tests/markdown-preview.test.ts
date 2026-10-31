// The fragment screen's Original / Preview switch for a Markdown file (REQ-003 §2.1), against the contract stub.

import { afterEach, describe, expect, it } from "vitest";
import type { Fragment } from "../src/lib/api/types.ts";
import { ContractStub, label } from "../stub/contract.ts";
import { HOSTILE_MARKDOWN, MARKDOWN_FILE } from "../stub/examples.ts";
import { button, click, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** A stub whose fragment `raw` is a file holding `text`; every other request is answered as before. */
function stubServing(raw: string, text: string): ContractStub {
  const stub = new ContractStub();
  const answer = stub.answer.bind(stub);
  const fragment: Fragment = {
    path: label(raw),
    kind: "file",
    executable: false,
    withheld: false,
    content: { encoding: "utf-8", text },
    files: [],
  };
  stub.answer = (request) => {
    const url = new URL(request.url, "http://127.0.0.1");
    const asked = url.pathname === "/api/v1/fragments" && url.searchParams.get("path") === raw;
    return asked ? { status: 200, body: fragment } : answer(request);
  };
  return stub;
}

/** The fragment screen of the template rust's CLAUDE.md, holding `text`. */
async function openClaudeMd(text: string): Promise<Mounted> {
  const mounted = mountApp({ stub: stubServing("rust/CLAUDE.md", text), nonce: "n0nce" });
  await settle();
  await click(mounted.root, "rust");
  await click(mounted.root, "rust/CLAUDE.md");
  return mounted;
}

describe("the Original / Preview switch", () => {
  it("opens on the original text, in the viewer with line numbers and wrapping", async () => {
    app = await openClaudeMd(MARKDOWN_FILE);

    expect(button(app.root, "Original").getAttribute("aria-pressed")).toBe("true");
    expect(button(app.root, "Preview").getAttribute("aria-pressed")).toBe("false");
    expect(app.root.querySelector(".cm-content")?.classList.contains("cm-lineWrapping")).toBe(true);
    expect(app.root.querySelector(".cm-lineNumbers")).not.toBeNull();
    expect(app.root.querySelector(".markdown")).toBeNull();
  });

  it("shows the file rendered on Preview, and its text again on Original", async () => {
    app = await openClaudeMd(MARKDOWN_FILE);
    await click(app.root, "Preview");

    const preview = app.root.querySelector('article[aria-label="preview of rust/CLAUDE.md"]');
    expect(preview?.querySelector("h3")?.textContent).toBe("Rules for the project");
    expect(preview?.querySelector("table")).not.toBeNull();
    expect(app.root.querySelector(".cm-content")).toBeNull();
    expect(button(app.root, "Preview").getAttribute("aria-pressed")).toBe("true");

    await click(app.root, "Original");
    expect(app.root.querySelector(".markdown")).toBeNull();
    expect(app.root.querySelector(".cm-content")?.textContent).toContain("# Rules for the project");
  });

  it("is not offered for a file that is not Markdown", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "claude-base");
    await click(app.root, "hooks/check.sh");

    expect(app.root.querySelector('[role="group"]')).toBeNull();
    expect(app.root.querySelector(".cm-content")?.textContent).toContain("cargo test");
  });
});

describe("a hostile Markdown file's preview", () => {
  it("runs nothing and holds no element or attribute from the file", async () => {
    app = await openClaudeMd(HOSTILE_MARKDOWN);
    await click(app.root, "Preview");

    const preview = app.root.querySelector(".markdown") as HTMLElement;
    expect(preview.querySelectorAll("script, img, iframe, b, [style], [onerror], [onclick], [href]")).toHaveLength(0);
    expect(preview.textContent).toContain("<script>window.ctxmRan = true</script>");
    expect((window as { ctxmRan?: boolean }).ctxmRan).toBeUndefined();
  });
});
