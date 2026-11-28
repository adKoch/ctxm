// Runs in the page, not in Node (lib/page.mjs, inPageScript): which boxes scroll sideways, and what sticks out of
// them (.claude/rules/web-ui.md rule 12: phone width without sideways scrolling).

const MOST_NAMED = 5;

/**
 * @param {string[]} selectors the boxes to look at, `:root` for the page itself
 * @returns {{ window: number, scrolling: string[], sticking: string[] }} the window's width; per box wider inside than
 *   it shows, `<selector> <inner width> > <shown width>`; and up to MOST_NAMED of the deepest elements sticking out
 *   past the right edge of such a box
 */
export function sidewaysScroll(selectors) {
  const boxes = selectors.flatMap((selector) =>
    [...document.querySelectorAll(selector)].map((box) => ({ selector, box })),
  );
  const scrolling = boxes.filter(({ box }) => box.scrollWidth > box.clientWidth);
  return {
    window: document.documentElement.clientWidth,
    scrolling: scrolling.map(({ selector, box }) => `${selector} ${box.scrollWidth} > ${box.clientWidth}`),
    sticking: scrolling
      .flatMap(({ box }) => stickingOut(box))
      .slice(0, MOST_NAMED)
      .map(described),
  };
}

/** @param {Element} box @returns {Element[]} the deepest elements whose right edge is past the box's */
function stickingOut(box) {
  const edge = box === document.documentElement ? box.clientWidth : box.getBoundingClientRect().left + box.clientWidth;
  /** @param {Element} element */
  const isPast = (element) => element.getBoundingClientRect().right > edge + 1;
  return [...box.querySelectorAll("*")].filter((element) => isPast(element) && ![...element.children].some(isPast));
}

/** @param {Element} element */
function described(element) {
  const classes = element.className.toString().replace(/svelte-\w+/g, "");
  const right = Math.round(element.getBoundingClientRect().right);
  return `${element.tagName}.${classes} right=${right} "${(element.textContent ?? "").trim().slice(0, 30)}"`;
}
