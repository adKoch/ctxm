// The preview's HTML made into page nodes through an allowlist, so that only what `render.ts` means to produce can
// reach the page, even if a renderer bug let other markup through (REQ-003 §3: hostile content renders as text).
// The HTML is parsed in an inert document (no script runs, nothing loads), then each allowed element is built anew
// in the page's document with only its allowed attributes; any other element leaves its text only.
import { SCREEN_HEADING } from "./headings";
import { SAFE_LINK } from "./render";

const BLOCKS = ["p", "ul", "ol", "li", "blockquote", "pre", "hr", "table", "thead", "tbody", "tr", "th", "td"];
const INLINES = ["code", "em", "strong", "s", "br", "a", "span"];
const ALLOWED = new Set([...BLOCKS, ...INLINES]);
const HEADING = /^h([1-6])$/;
const CLASSES = new Set(["md-hidden", "md-image", "md-align-left", "md-align-center", "md-align-right"]);

/** The nodes of `html` that the page may show, made in `page`, a `#` heading as an `h<top>` (`headings.ts`). */
export function sanitize(html: string, page: Document, top: number = SCREEN_HEADING): DocumentFragment {
  const parsed = new DOMParser().parseFromString(html, "text/html");
  const nodes = page.createDocumentFragment();
  copyChildren(parsed.body, nodes, { page, top });
  return nodes;
}

/** Where the copies are made, and the level a `#` heading takes there. */
interface Target {
  page: Document;
  top: number;
}

function copyChildren(from: Node, to: Node, target: Target): void {
  for (const child of from.childNodes) {
    const copy = copyNode(child, target);
    if (copy !== null) {
      to.appendChild(copy);
    }
  }
}

function copyNode(node: Node, target: Target): Node | null {
  const { page } = target;
  if (node.nodeType === Node.TEXT_NODE) {
    return page.createTextNode(node.textContent ?? "");
  }
  if (node.nodeType !== Node.ELEMENT_NODE) {
    return null;
  }
  const source = node as Element;
  const copy = allowedCopy(source, target);
  if (copy === null) {
    return page.createTextNode(source.textContent ?? "");
  }
  copyChildren(source, copy, target);
  return copy;
}

/** The element without its children, or `null` when the page shows no such element. */
function allowedCopy(source: Element, { page, top }: Target): Element | null {
  const tag = source.localName;
  const heading = HEADING.exec(tag);
  if (heading !== null) {
    return headingCopy(Number(heading[1]), top, page);
  }
  if (!ALLOWED.has(tag)) {
    return null;
  }
  const copy = page.createElement(tag);
  copyAttributes(source, copy);
  return copy;
}

/** `#` is an `h<top>` and the levels go down from there to `h6`; the class keeps the written level, for its size. */
function headingCopy(written: number, top: number, page: Document): Element {
  const copy = page.createElement(`h${Math.min(written + top - 1, 6)}`);
  copy.className = `md-h${written}`;
  return copy;
}

function copyAttributes(source: Element, copy: Element): void {
  const className = source.getAttribute("class");
  if (className !== null && CLASSES.has(className)) {
    copy.setAttribute("class", className);
  }
  const start = source.getAttribute("start");
  if (source.localName === "ol" && start !== null && /^\d{1,9}$/.test(start)) {
    copy.setAttribute("start", start);
  }
  if (source.localName === "a") {
    copyLink(source, copy);
  }
}

/** A link keeps a safe `href` only, and opens in a new tab without telling the page it came from. */
function copyLink(source: Element, copy: Element): void {
  const href = source.getAttribute("href") ?? "";
  if (SAFE_LINK.test(href)) {
    copy.setAttribute("href", href);
    copy.setAttribute("target", "_blank");
    copy.setAttribute("rel", "noopener noreferrer");
  }
}
