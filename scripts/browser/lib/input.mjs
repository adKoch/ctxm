// Keys and text sent to the page as the browser's own input, so the page's handlers see what a user's typing gives.

import { sleep } from "./page.mjs";

/** `code` and Windows key code per named key; Enter and the space carry their text, or a button does not act on them. */
const NAMED_KEYS = {
  Tab: { code: "Tab", windowsVirtualKeyCode: 9 },
  Enter: { code: "Enter", windowsVirtualKeyCode: 13, text: "\r" },
  Escape: { code: "Escape", windowsVirtualKeyCode: 27 },
  " ": { code: "Space", windowsVirtualKeyCode: 32, text: " " },
  ArrowLeft: { code: "ArrowLeft", windowsVirtualKeyCode: 37 },
  ArrowUp: { code: "ArrowUp", windowsVirtualKeyCode: 38 },
  ArrowRight: { code: "ArrowRight", windowsVirtualKeyCode: 39 },
  ArrowDown: { code: "ArrowDown", windowsVirtualKeyCode: 40 },
  Backspace: { code: "Backspace", windowsVirtualKeyCode: 8 },
  Delete: { code: "Delete", windowsVirtualKeyCode: 46 },
};
const SHIFT = 8;

/**
 * Presses and releases one key: a name of NAMED_KEYS, a letter or a digit.
 * @param {import("./page.mjs").Page} page @param {string} key @param {{ shift?: boolean }} [held]
 */
export async function press(page, key, { shift = false } = {}) {
  const event = { key, ...(NAMED_KEYS[key] ?? characterKey(key, shift)), modifiers: shift ? SHIFT : 0 };
  await page.command("Input.dispatchKeyEvent", { type: event.text === undefined ? "rawKeyDown" : "keyDown", ...event });
  await page.command("Input.dispatchKeyEvent", { type: "keyUp", ...event });
  await sleep(60);
}

/** A letter or a digit, whose `code` and key code follow from it; any other character has its own, not known here. */
function characterKey(character, shift) {
  const upper = character.toUpperCase();
  if (/^[A-Z]$/.test(upper)) {
    return { code: `Key${upper}`, windowsVirtualKeyCode: upper.charCodeAt(0), text: shift ? upper : character };
  }
  if (/^[0-9]$/.test(character) && !shift) {
    return { code: `Digit${character}`, windowsVirtualKeyCode: character.charCodeAt(0), text: character };
  }
  throw new Error(`press knows letters, digits and the keys of NAMED_KEYS, not ${JSON.stringify(character)}`);
}

/** Inserts text at the selection in one go, as an input method does. */
export function insertText(page, text) {
  return page.command("Input.insertText", { text });
}

/** Focuses the first element the selector finds; fails when there is none. */
export function focus(page, selector) {
  const wanted = JSON.stringify(selector);
  return page.evaluate(`(document.querySelector(${wanted})||{focus(){throw new Error('no '+${wanted})}}).focus()`);
}

/** Selects all in the focused field or editor, by the browser's own command. */
export function selectAll(page) {
  return page.command("Input.dispatchKeyEvent", { type: "keyDown", key: "a", code: "KeyA", commands: ["selectAll"] });
}

/** Types the lines into the focused editor, Enter between them; an empty last line ends the text with a line break. */
export async function typeLines(page, lines) {
  for (const [index, line] of lines.entries()) {
    if (index > 0) await press(page, "Enter");
    if (line) await insertText(page, line);
  }
}

/** Replaces the content of the field the selector finds, once it is there; an empty text clears it. */
export async function setField(page, selector, text) {
  await page.waitFor(`!!document.querySelector(${JSON.stringify(selector)})`, `the field ${selector}`);
  await focus(page, selector);
  await selectAll(page);
  if (text === "") await press(page, "Backspace");
  else await insertText(page, text);
  await sleep(60);
}

/** Replaces the text of the CodeMirror editor with this `aria-label`. */
export async function setEditorText(page, label, lines) {
  await focus(page, `[aria-label=${JSON.stringify(label)}]`);
  await selectAll(page);
  await press(page, "Delete");
  await typeLines(page, lines);
  await sleep(100);
}

/** Chooses the value in the select with this `aria-label`, with the events a user's choice gives. */
export function chooseOption(page, label, value) {
  const select = `document.querySelector('[aria-label=${JSON.stringify(label)}]')`;
  return page.evaluate(
    `(()=>{const s=${select};s.value=${JSON.stringify(value)};s.dispatchEvent(new Event('change',{bubbles:true}));s.dispatchEvent(new Event('input',{bubbles:true}))})()`,
  );
}

/** Turns the checkbox with this `aria-label` on or off by a click, when it is not already so. */
export function setCheckbox(page, label, on) {
  const checkbox = `document.querySelector('[aria-label=${JSON.stringify(label)}]')`;
  return page.evaluate(`(()=>{const c=${checkbox};if(c.checked!==${Boolean(on)})c.click()})()`);
}
