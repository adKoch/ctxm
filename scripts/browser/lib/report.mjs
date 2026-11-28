// A driver's evidence: its log file, and its verdict. A driver fails by an expectation that did not hold or by an
// error (a control that never came is one); everything else it writes is for the reader of the log.

import { appendFileSync } from "node:fs";

export class Report {
  #failures = 0;

  /** @param {string} logPath the driver's log file; it is made by the first line */
  constructor(logPath) {
    this.logPath = logPath;
  }

  /**
   * Writes one line to the log, the words joined by a space.
   * @param {...unknown} words
   */
  log(...words) {
    appendFileSync(this.logPath, `${words.join(" ")}\n`);
  }

  /**
   * Records whether something held, as a `PASS` or `FAIL` line; a FAIL fails the driver.
   * @param {boolean} held
   * @param {string} what
   */
  expect(held, what) {
    this.log(held ? "PASS" : "FAIL", what);
    if (!held) this.#failures += 1;
  }

  /**
   * Records an error that ended the driver, as a `FAILED` line.
   * @param {unknown} error
   */
  fail(error) {
    this.log("FAILED", error instanceof Error ? error.message : String(error));
    this.#failures += 1;
  }

  get failures() {
    return this.#failures;
  }
}
