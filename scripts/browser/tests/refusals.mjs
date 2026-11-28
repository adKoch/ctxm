// What the tests beside this file expect of a refusal: its kind, told by its words, so a test is not passed by
// another guard refusing for another reason.

import { Refusal } from "../lib/guards.mjs";

/**
 * @param {string} words what the guard's message says, as in lib/guards.mjs
 * @returns {(error: unknown) => boolean} for assert.throws and assert.rejects: a Refusal that says the words
 */
export function refusedFor(words) {
  return (error) => error instanceof Refusal && error.message.includes(words);
}
