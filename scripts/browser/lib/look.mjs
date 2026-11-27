// How the page looks: the window's size, the colour scheme, and the contrast of every text against what is behind it
// (.claude/rules/web-ui.md rules 10 and 12: 4.5:1 for text in both themes, phone width without sideways scrolling).

/** Sets the page's width and height in CSS pixels. */
export function setSize(page, width, height = 900) {
  return page.command("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
}

/** @param {import("./page.mjs").Page} page @param {"light" | "dark"} scheme what `prefers-color-scheme` answers */
export function setColorScheme(page, scheme) {
  return page.command("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
}

/**
 * The visible texts below their contrast limit: 4.5:1, or 3:1 for large text (24 px, or 18.66 px bold).
 * @param {import("./page.mjs").Page} page
 * @returns {Promise<string[]>} `<ratio> <TAG>.<classes> "<the text's start>"` per element, empty when all pass
 */
export function lowContrastTexts(page) {
  return page.evaluate(`(()=>{${IN_PAGE.map(String).join("\n")}\nreturn textsBelowTheirLimit()})()`);
}

// The functions below run in the page, not in Node: lowContrastTexts() sends their source. They use only each other
// and the page's globals.

function textsBelowTheirLimit() {
  const low = [];
  const seen = new Set();
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = texts.nextNode(); node; node = texts.nextNode()) {
    const element = node.parentElement;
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
  const translucent = layers.length > 0 && layers[layers.length - 1][3] < 1;
  return layers.reduceRight((behind, layer) => over(layer, behind), translucent ? canvasColour() : [255, 255, 255]);
}

/** What shows where nothing paints: white, or black under a dark colour scheme. */
function canvasColour() {
  const dark = getComputedStyle(document.documentElement).colorScheme.includes("dark");
  return rgba(dark ? "#000" : "#fff").slice(0, 3);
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
  const painted = /** @type {any} */ (rgba);
  painted.pixel ??= document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const pixel = painted.pixel;
  pixel.clearRect(0, 0, 1, 1);
  pixel.fillStyle = "#000";
  pixel.fillStyle = colour;
  pixel.fillRect(0, 0, 1, 1);
  const [red, green, blue, alpha] = pixel.getImageData(0, 0, 1, 1).data;
  return [red, green, blue, alpha / 255];
}

const IN_PAGE = [
  textsBelowTheirLimit,
  isShown,
  contrastOf,
  contrastLimit,
  described,
  backdropOf,
  canvasColour,
  over,
  luminance,
  rgba,
];
