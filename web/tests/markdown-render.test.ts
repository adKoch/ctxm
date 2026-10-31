// The Markdown preview's renderer and allowlist (src/lib/markdown/): what a file's markup becomes on the page.

import { describe, expect, it } from "vitest";
import { isMarkdownPath, renderMarkdown } from "../src/lib/markdown/render.ts";
import { sanitize } from "../src/lib/markdown/sanitize.ts";
import { HOSTILE_MARKDOWN, MARKDOWN_FILE } from "../stub/examples.ts";

/** The preview of `text` as the page gets it, in a detached element. */
function preview(text: string): HTMLElement {
  const host = document.createElement("div");
  host.append(sanitize(renderMarkdown(text), document));
  return host;
}

function tags(host: HTMLElement): string[] {
  return [...new Set([...host.querySelectorAll("*")].map((element) => element.localName))].sort();
}

describe("which files have a preview", () => {
  it("takes .md and .markdown, case ignored, and nothing else", () => {
    expect(["a/CLAUDE.md", "README.MD", "notes.markdown"].map(isMarkdownPath)).toEqual([true, true, true]);
    expect(["hooks/check.sh", "md", "a.md.txt", "a.mdx"].map(isMarkdownPath)).toEqual([false, false, false, false]);
  });
});

describe("rendering", () => {
  it("renders headings below the screen's title, nested lists, code, tables and links", () => {
    const host = preview(MARKDOWN_FILE);

    expect(tags(host)).toEqual(
      ["a", "blockquote", "code", "em", "h3", "h4", "li", "ol", "p", "pre", "strong", "table"]
        .concat(["tbody", "td", "th", "thead", "tr", "ul"])
        .sort(),
    );
    expect(host.querySelector("h3")?.textContent).toBe("Rules for the project");
    expect(host.querySelector("ul ul ol li")?.textContent).toBe("deeper");
    expect(host.querySelector("pre code")?.textContent).toBe("cargo test --workspace\n");
  });

  it("aligns table columns by class, never by a style attribute", () => {
    const host = preview(MARKDOWN_FILE);

    expect([...host.querySelectorAll("th")].map((cell) => cell.className)).toEqual([
      "md-align-left",
      "md-align-right",
      "md-align-center",
    ]);
    expect(renderMarkdown(MARKDOWN_FILE)).not.toContain("style=");
  });

  it("opens a safe link in a new tab that is not told where it came from", () => {
    const link = preview(MARKDOWN_FILE).querySelector("a");

    expect(link?.getAttribute("href")).toBe("https://example.com/docs");
    expect(link?.getAttribute("target")).toBe("_blank");
    expect(link?.getAttribute("rel")).toBe("noopener noreferrer");
  });
});

describe("hostile Markdown", () => {
  it("shows raw HTML and script as text, with no attribute from the file", () => {
    const host = preview(HOSTILE_MARKDOWN);

    expect(tags(host)).toEqual(["h3", "p", "span"]);
    expect(host.textContent).toContain("<script>window.ctxmRan = true</script>");
    expect(host.textContent).toContain('<b style="color: red"');
    const attributes = [...host.querySelectorAll("*")].flatMap((element) => element.getAttributeNames());
    expect(new Set(attributes)).toEqual(new Set(["class"]));
  });

  it("keeps javascript: and data: links as the text they were written as", () => {
    const host = preview(HOSTILE_MARKDOWN);

    expect(host.querySelectorAll("a")).toHaveLength(0);
    expect(host.textContent).toContain("[run](javascript:window.ctxmRan=true)");
    expect(host.textContent).toContain("[data](data:text/html;base64,");
    expect(host.textContent).toContain("<javascript:void(0)>");
  });

  it("shows an outside image as its alt text and loads nothing", () => {
    const host = preview(HOSTILE_MARKDOWN);

    expect(host.querySelector("img")).toBeNull();
    expect([...host.querySelectorAll(".md-image")].map((image) => image.textContent)).toEqual(["outside image"]);
    expect(host.textContent).toContain("![data image](data:image/png;base64,iVBORw0KGgo=)");
  });

  it("marks hidden characters as \\u{X}, as the editor does", () => {
    const host = preview(HOSTILE_MARKDOWN);

    expect([...host.querySelectorAll(".md-hidden")].map((mark) => mark.textContent)).toEqual([
      "\\u{202e}",
      "\\u{200b}",
    ]);
    expect(host.textContent).not.toMatch(new RegExp(`[${String.fromCodePoint(0x202e, 0x200b)}]`, "u"));
  });

  it("lets nothing but the allowed elements and attributes through, even from HTML the renderer did not make", () => {
    const html = '<p class="x" style="color:red" onclick="1">a<img src="https://e.com/x"><input></p>';
    const host = document.createElement("div");
    host.append(sanitize(`${html}<a href="javascript:1">b</a><details><summary>c</summary></details>`, document));

    expect(host.innerHTML).toBe("<p>a</p><a>b</a>c");
  });
});
