// Markdown to HTML, for a preview only (ADR-018 §1): markdown-it with raw HTML off, so markup in the file is text.
// Links keep only http, https and mailto; any other (javascript:, data:, a relative path) stays the text it was
// written as. Images are never loaded: an image is its alt text. Table alignment is a class, not a style attribute
// (the page's CSP). Control and invisible characters show as `\u{X}`, as in the editor (visible.ts). The HTML this
// returns still goes through `sanitize.ts` before it reaches the page.
import MarkdownIt from "markdown-it";
import type Token from "markdown-it/lib/token.mjs";
import { escapeUnicode, isHidden } from "../visible";

/** The link schemes a preview keeps (ADR-018 §1). */
export const SAFE_LINK = /^(https?:|mailto:)/i;

/** The file names shown with a Markdown preview: `.md` and `.markdown`, case ignored. */
export function isMarkdownPath(path: string): boolean {
  return /\.(md|markdown)$/i.test(path);
}

/** The preview's HTML: escaped text in markdown-it's elements, with no style, script, image or unsafe link. */
export function renderMarkdown(text: string): string {
  return md.render(text);
}

const md = new MarkdownIt("default", { html: false, linkify: false, typographer: false });
md.validateLink = (url) => SAFE_LINK.test(url.trim());

const rules = md.renderer.rules;
rules.text = (tokens, index) => visibleHtml(tokens[index]?.content ?? "");
rules.code_inline = (tokens, index) => `<code>${visibleHtml(tokens[index]?.content ?? "")}</code>`;
rules.code_block = (tokens, index) => `<pre><code>${visibleHtml(tokens[index]?.content ?? "")}</code></pre>\n`;
rules.fence = rules.code_block;
rules.image = (tokens, index, options, env, renderer) => {
  const alt = renderer.renderInlineAsText(tokens[index]?.children ?? [], options, env);
  return `<span class="md-image">${visibleHtml(alt)}</span>`;
};

/** `text` as HTML text, every hidden character a `\u{X}` mark of its own; tab and line feed are laid out. */
function visibleHtml(text: string): string {
  return Array.from(text, (character) => {
    const code = character.codePointAt(0) ?? 0;
    if (code !== 0x9 && code !== 0xa && isHidden(code)) {
      return `<span class="md-hidden">${escapeUnicode(code)}</span>`;
    }
    return md.utils.escapeHtml(character);
  }).join("");
}

const ALIGN = /^text-align:(left|center|right)$/;

/** Table cells: markdown-it's `style="text-align:…"` becomes the class `md-align-…`. */
md.core.ruler.push("ctxm_table_align", (state) => {
  for (const token of state.tokens) {
    if (token.type === "th_open" || token.type === "td_open") {
      alignAsClass(token);
    }
  }
});

function alignAsClass(token: Token): void {
  const style = token.attrGet("style");
  token.attrs = null;
  const align = style === null ? null : ALIGN.exec(style);
  if (align !== null) {
    token.attrSet("class", `md-align-${align[1]}`);
  }
}
