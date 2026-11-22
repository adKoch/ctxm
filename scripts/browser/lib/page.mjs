// What a driver does with the page: read it, wait for it, click, move, and collect what the browser reported.
// Keys and text are in input.mjs, sizes, themes and contrast in look.mjs, steps that know ctxm's screens in
// screens.mjs.

import { writeFileSync } from "node:fs";
import { CSP_VIOLATIONS } from "./devtools.mjs";

const POLL_MS = 100;
const WAIT_MS = 10_000;
export const sleep = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));

export class Page {
  /** How a JavaScript dialog (alert, confirm, beforeunload) is answered: true accepts, false dismisses, null waits. */
  dialogAnswer = true;
  /** Every dialog the page opened, oldest first (the parameters of `Page.javascriptDialogOpening`). */
  dialogs = [];

  /** @param {import("./devtools.mjs").Tab} tab from openTab */
  constructor(tab) {
    this.command = tab.command;
    this.events = tab.events;
    tab.onEvent((event) => this.#answerDialog(event));
  }

  #answerDialog(event) {
    if (event.method !== "Page.javascriptDialogOpening") return;
    this.dialogs.push(event.params);
    if (this.dialogAnswer !== null) {
      this.command("Page.handleJavaScriptDialog", { accept: this.dialogAnswer }).catch(() => {});
    }
  }

  /** The value of a JavaScript expression in the page. Return `!!node`, never a DOM node (the reply cannot carry one). */
  async evaluate(expression) {
    const reply = await this.command("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (reply.exceptionDetails) {
      throw new Error(`the page threw: ${JSON.stringify(reply.exceptionDetails).slice(0, 400)}`);
    }
    return reply.result.value;
  }

  text() {
    return this.evaluate("document.body.innerText");
  }

  /** Waits until the expression is true in the page; fails with what was awaited and the page's text. */
  async waitFor(expression, awaited) {
    if (!(await this.becomes(expression))) {
      throw new Error(`timeout: ${awaited}\n${(await this.text()).slice(0, 500)}`);
    }
  }

  /**
   * Whether the expression becomes true in the page before the wait is over: for a verdict, so a slow moment of
   * the host is waited for and never read as a FAIL.
   */
  async becomes(expression) {
    for (let waited = 0; waited < WAIT_MS; waited += POLL_MS) {
      if (await this.evaluate(expression)) return true;
      await sleep(POLL_MS);
    }
    return false;
  }

  /** Whether the page's text comes to hold the words. */
  shows(words) {
    return this.becomes(`document.body.innerText.includes(${JSON.stringify(words)})`);
  }

  /** Clicks the button or link with this text or `aria-label`, as a user finds it; waits until it is there. */
  async click(label, scope = "document") {
    const wanted = JSON.stringify(label);
    await this.waitFor(
      `(()=>{const b=[...${scope}.querySelectorAll('button,a')].find(b=>b.textContent.trim()===${wanted}||b.getAttribute('aria-label')===${wanted});if(!b)return false;b.click();return true})()`,
      `click ${label}`,
    );
    await sleep(250);
  }

  /**
   * Loads the address in the tab from scratch (through about:blank, so the same address loads again). The empty
   * tab is awaited: a second navigation sent while the first is still leaving a screen is never answered.
   */
  async load(address) {
    await this.command("Page.navigate", { url: "about:blank" });
    await this.waitFor("location.href==='about:blank'", "the tab to empty");
    await this.command("Page.navigate", { url: address });
    await this.waitFor("document.readyState==='complete'&&location.href!=='about:blank'", "the page to load");
  }

  /** Moves to another screen of the loaded app; the tab keeps its token, a new tab would have none. */
  async goToHash(hash) {
    await this.evaluate(`location.hash=${JSON.stringify(hash)}`);
    await sleep(300);
  }

  async back() {
    await this.evaluate("history.back()");
    await sleep(300);
  }

  /** @returns {Promise<string[]>} `directive | blocked address | sample` per CSP violation since the document loaded */
  cspViolations() {
    return this.evaluate(CSP_VIOLATIONS);
  }

  /** Whether the collector comes to hold at least this many violations. */
  reportsCspViolations(count) {
    return this.becomes(`${CSP_VIOLATIONS}.length>=${Number(count)}`);
  }

  async forgetCspViolations() {
    await this.evaluate(`${CSP_VIOLATIONS}.length=0`);
  }

  /** @returns {string[]} `source/level: text address` per entry of the browser's Log domain since the tab opened */
  logEntries() {
    return this.events
      .filter((event) => event.method === "Log.entryAdded")
      .map(({ params: { entry } }) => `${entry.source}/${entry.level}: ${entry.text} ${entry.url || ""}`);
  }

  async saveScreenshot(path) {
    const { data } = await this.command("Page.captureScreenshot", { format: "png" });
    writeFileSync(path, Buffer.from(data, "base64"));
  }
}
