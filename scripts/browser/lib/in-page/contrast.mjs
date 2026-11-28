// Runs in the page, not in Node (lib/page.mjs, inPageScript): the contrast of every visible text against what is
// behind it, 4.5:1 for text and 3:1 for large text (.claude/rules/web-ui.md rule 10).

/** The pixel every colour is painted on and read back from. */
const pixel = /** @type {CanvasRenderingContext2D} */ (
  document.createElement("canvas").getContext("2d", { willReadFrequently: true })
);

/** @returns {string[]} `<ratio> <TAG>.<classes> "<the text's start>"` per visible text below its limit */
export function textsBelowTheirLimit() {
  const low = [];
  const seen = new Set();
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = texts.nextNode(); node; node = texts.nextNode()) {
    const element = /** @type {HTMLElement} */ (node.parentElement);
    if (!(/** @type {string} */ (node.textContent).trim()) || seen.has(element)) continue;
    seen.add(element);
    if (isShown(element) && contrastOf(element) < contrastLimit(element)) low.push(described(element, node));
  }
  return low;
}

function isShown(element) {
  const box = element.getBoundingClientRect();
  return box.width > 0 && box.height > 0 && getComputedStyle(element).visibility !== "hidden";
}

function contrastOf(element) {
  const behind = backdropOf(element);
  const lights = [luminance(over(rgba(getComputedStyle(element).color), behind)), luminance(behind)];
  return (Math.max(...lights) + 0.05) / (Math.min(...lights) + 0.05);
}

function contrastLimit(element) {
  const style = getComputedStyle(element);
  const pixels = Number.parseFloat(style.fontSize);
  const large = pixels >= 24 || (pixels >= 18.66 && Number.parseInt(style.fontWeight, 10) >= 700);
  return large ? 3 : 4.5;
}

function described(element, node) {
  const classes = element.className.toString().replace(/svelte-\w+/g, "");
  return `${contrastOf(element).toFixed(2)} ${element.tagName}.${classes} "${node.textContent.trim().slice(0, 30)}"`;
}

/** The colour behind an element: its backgrounds and its ancestors', up to the first opaque one, over the page's. */
function backdropOf(element) {
  const layers = [];
  for (let current = element; current; current = current.parentElement) {
    const colour = rgba(getComputedStyle(current).backgroundColor);
    if (colour[3] > 0) layers.push(colour);
    if (colour[3] >= 1) break;
  }
  return layers.reduceRight((behind, layer) => over(layer, behind), canvasColour());
}

/** What shows where nothing paints: white, or black under a dark colour scheme (also the one `light dark` picks). */
function canvasColour() {
  return rgba(isDark() ? "#000" : "#fff").slice(0, 3);
}

function isDark() {
  const schemes = getComputedStyle(document.documentElement).colorScheme.split(/\s+/);
  return schemes.includes("dark") && (!schemes.includes("light") || matchMedia("(prefers-color-scheme: dark)").matches);
}

function over([red, green, blue, alpha], behind) {
  return [red, green, blue].map((channel, index) => channel * alpha + behind[index] * (1 - alpha));
}

function luminance(colour) {
  const [red, green, blue] = colour.map((channel) => {
    const share = channel / 255;
    return share <= 0.03928 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/**
 * Any CSS colour as [red, green, blue, alpha], read back from one painted pixel.
 * @returns {[number, number, number, number]}
 */
function rgba(colour) {
  pixel.clearRect(0, 0, 1, 1);
  pixel.fillStyle = "#000";
  pixel.fillStyle = colour;
  pixel.fillRect(0, 0, 1, 1);
  const [red, green, blue, alpha] = pixel.getImageData(0, 0, 1, 1).data;
  return [red, green, blue, alpha / 255];
}
