// The check every driver on the hostile project makes (fixtures/hostile.mjs): its name, and the content it names, show
// as text, escaped, never raw.

// Escape sequences, never the characters themselves: an editor or a formatter cannot drop what it cannot see.
export const RAW_RLO_OR_ZWSP = /[\u202E\u200B]/;
/** The hostile project's folder as the UI must show it; written here, not derived, so a fixture that planted
 * nothing makes it fail. */
export const SHOWN_PROJECT = String.raw`ho\u{202e}st\u{200b}d\u{a0}ir`;

/**
 * The escaped name must be there first, so a screen the hostile text never reached cannot pass.
 * @param {import("../../lib/visit.mjs").Visit} visit @param {string} where the screen, for the verdicts
 * @param {string[]} [content] escaped texts of the file the screen must show as well
 */
export async function expectShownEscaped(visit, where, content = []) {
  visit.report.expect(await visit.page.shows(SHOWN_PROJECT), `${where} shows the project's name escaped`);
  for (const text of content) {
    visit.report.expect(await visit.page.shows(text), `${where} shows the file's content escaped: ${text}`);
  }
  visit.report.expect(!RAW_RLO_OR_ZWSP.test(await visit.page.text()), `${where} shows no raw RLO or ZWSP`);
}
