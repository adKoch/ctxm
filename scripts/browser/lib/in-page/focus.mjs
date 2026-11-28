// Runs in the page, not in Node (lib/page.mjs, inPageScript): whether the focused control shows its focus
// (.claude/rules/web-ui.md rule 11). Its focus shows when it, or a box around it, draws an outline or a shadow it did
// not draw before it had focus: rememberUnfocusedLooks keeps how each element looks without focus.

/** Where the looks wait in the page between two calls. */
const KEPT = "ctxmUnfocusedLooks";

/** Keeps how every element of the page looks now, before a key moves the focus. */
export function rememberUnfocusedLooks() {
  const looks = new WeakMap();
  for (const element of document.querySelectorAll("*")) looks.set(element, lookOf(element));
  /** @type {any} */ (window)[KEPT] = looks;
}

/**
 * @returns {{ control: string, position: number, shown: boolean } | null} the focused control, `<TAG> "<its name>"`,
 *   its place among the page's elements, and whether its focus shows; null when no control has focus (the document)
 */
export function focusedControl() {
  const control = document.activeElement;
  if (!control || control === document.body || control === document.documentElement) return null;
  return {
    control: described(control),
    position: [...document.querySelectorAll("*")].indexOf(control),
    shown: boxesAround(control).some((box) => drawsFocus(box, control)),
  };
}

/** @param {Element} control @returns {Element[]} the control and every element it sits in */
function boxesAround(control) {
  const boxes = [];
  for (let box = /** @type {Element | null} */ (control); box; box = box.parentElement) boxes.push(box);
  return boxes;
}

/**
 * A box an unfocused look was kept for must have changed; the control itself, new since, must draw an outline.
 * @param {Element} box
 * @param {Element} control
 */
function drawsFocus(box, control) {
  const before = /** @type {any} */ (window)[KEPT]?.get(box);
  const now = lookOf(box);
  if (before === undefined) return box === control && now.outline !== "";
  return (now.outline !== "" && now.outline !== before.outline) || now.shadow !== before.shadow;
}

/**
 * @param {Element} element
 * @returns {{ outline: string, shadow: string }} its drawn outline ("" for none), and its shadow
 */
function lookOf(element) {
  const style = getComputedStyle(element);
  const drawn =
    style.outlineStyle !== "none" && Number.parseFloat(style.outlineWidth) > 0 && !isTransparent(style.outlineColor);
  return {
    outline: drawn ? `${style.outlineStyle} ${style.outlineWidth} ${style.outlineColor}` : "",
    shadow: style.boxShadow,
  };
}

/** @param {string} colour */
function isTransparent(colour) {
  return colour === "transparent" || /^rgba\(.*,\s*0\)$/.test(colour);
}

/** @param {Element} control */
function described(control) {
  const name = control.getAttribute("aria-label") || control.textContent || control.getAttribute("name") || "";
  return `${control.tagName} "${name.trim().slice(0, 40)}"`;
}
