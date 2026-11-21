// The CSP checks every driver can make: the control that proves violations are seen at all, and the final count.

import { sleep } from "../../lib/page.mjs";

const CONTROL_DIRECTIVE = "style-src-attr";

/**
 * Sets a `style` attribute on purpose: the page's CSP must block and report it, or the collector is not working and
 * a clean run would prove nothing. The collector starts again from empty afterwards.
 */
export async function expectTheControlViolation({ page, report }) {
  await page.evaluate("document.body.setAttribute('style','color:red')");
  await sleep(200);
  const reported = await page.cspViolations();
  report.log("CONTROL (expects one style-src-attr):", JSON.stringify(reported));
  report.expect(
    reported.length === 1 && reported[0].startsWith(CONTROL_DIRECTIVE),
    "the control violation was reported",
  );
  await page.evaluate("document.body.removeAttribute('style')");
  await page.forgetCspViolations();
}

/** After the control, the browser's Log carries exactly one `security` entry, the control's own. */
export function expectOnlyTheControlReported({ page, report }) {
  const entries = page.logEntries();
  report.log(`\nLOG ENTRIES:\n${entries.join("\n")}`);
  report.expect(entries.filter(isSecurityEntry).length === 1, "the browser's log has one security entry, the control");
}

/** A driver that made no control expects none. */
export function expectNothingReported({ page, report }) {
  const entries = page.logEntries();
  report.log(`\nLOG ENTRIES:\n${entries.join("\n")}`);
  report.expect(entries.filter(isSecurityEntry).length === 0, "the browser's log has no security entry");
}

/** The collector in the page saw no violation since the document loaded (or since the control). */
export async function expectNoCspViolation({ page, report }) {
  const reported = await page.cspViolations();
  report.log("CSP VIOLATIONS:", JSON.stringify(reported));
  report.expect(reported.length === 0, "no CSP violation on the last document");
}

function isSecurityEntry(entry) {
  return entry.startsWith("security/");
}
