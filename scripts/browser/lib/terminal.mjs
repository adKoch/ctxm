// What the check prints on its own stderr. Text from outside (a path, the browser's words, an error's message) is
// escaped here, once, the way the web UI shows it: a control, format or separator character becomes `\u{…}`.

// Every character but the plain space that is a control, format, unassigned or separator one; and the backslash, so
// an escape in the text is told apart from one made here.
const UNPRINTABLE = /\\|(?! )[\p{C}\p{Z}]/gu;

/** @param {string} text @returns {string} the text on one line, every unprintable character as `\u{<hex>}` */
export function escaped(text) {
  return String(text).replace(UNPRINTABLE, (character) =>
    character === "\\" ? "\\\\" : `\\u{${character.codePointAt(0)?.toString(16)}}`,
  );
}

/**
 * Prints one `error: …` line to stderr, the message escaped.
 * @param {string} message
 */
export function printError(message) {
  process.stderr.write(`error: ${escaped(message)}\n`);
}
