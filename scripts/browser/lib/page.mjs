// What a driver does with the page: read it, wait for it, click, move, and collect what the browser reported.
// Keys and text are in input.mjs, sizes, themes, contrast and width in look.mjs, the focus in focus.mjs, steps that
// know ctxm's screens in screens.mjs.

import { readFileSync, writeFileSync } from "node:fs";
import { CSP_VIOLATIONS } from "./devtools.mjs";

const POLL_MS = 100;
const WAIT_MS = 10_000;
const LOADED = "Page.loadEventFired";
/** @param {number} milliseconds */
export const sleep = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));

/**
 * The text of a file of lib/in-page/, for Page.callInPage. Such a file runs in the page, not in Node: it imports
 * nothing, uses only the page's globals and its own functions, and exports the ones a caller names. It is typed with
 * the DOM's types (scripts/tsconfig.in-page.json) and no Node file imports it, so no Node code sees those types.
 * @param {string} file its name in lib/in-page/ @returns {string} its text, without the word `export`
 */
export function inPageScript(file) {
  return readFileSync(new URL(`./in-page/${file}`, import.meta.url), "utf8").replace(/^export /gm, "");
}

export class Page {
  /** How a JavaScript dialog (alert, confirm, beforeunload) is answered: true accepts, false dismisses, null waits. */
  dialogAnswer = true;
  /**
   * Every dialog the page opened, oldest first (the parameters of `Page.javascriptDialogOpening`).
   * @type {object[]}
   */
  dialogs = [];

  /** @param {import("./devtools.mjs").Tab} tab from openTab */
  constructor(tab) {
    this.command = tab.command;
    this.events = tab.events;
    tab.onEvent((event) => this.#answerDialog(event));
  }

  /** @param {import("./devtools.mjs").DevToolsEvent} event */
  #answerDialog(event) {
    if (event.method !== "Page.javascriptDialogOpening") return;
    this.dialogs.push(event.params);
    if (this.dialogAnswer !== null) {
      this.command("Page.handleJavaScriptDialog", { accept: this.dialogAnswer }).catch(() => {});
    }
  }

  /**
   * The value of a JavaScript expression in the page. Return `!!node`, never a DOM node (the reply cannot carry one).
   * @param {string} expression
   */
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

  /**
   * What a function of an in-page script returns (inPageScript): the script and the call go as one expression.
   * @param {string} script @param {string} name the function to call @param {unknown[]} [values] its arguments
   */
  callInPage(script, name, values = []) {
    const call = `${name}(${values.map((value) => JSON.stringify(value)).join(",")})`;
    return this.evaluate(`(()=>{${script}\nreturn ${call}})()`);
  }

  /**
   * Waits until the expression is true in the page; fails with what was awaited and the page's text.
   * @param {string} expression @param {string} awaited
   */
  async waitFor(expression, awaited) {
    if (!(await this.becomes(expression))) {
      throw new Error(`timeout: ${awaited}\n${(await this.text()).slice(0, 500)}`);
    }
  }

  /**
   * Whether the expression becomes true in the page before the wait is over: for a verdict, so a slow moment of
   * the host is waited for and never read as a FAIL.
   * @param {string} expression
   */
  async becomes(expression) {
    for (let waited = 0; waited < WAIT_MS; waited += POLL_MS) {
      if (await this.evaluate(expression)) return true;
      await sleep(POLL_MS);
    }
    return false;
  }

  /**
   * Whether the page's text comes to hold the words.
   * @param {string} words
   */
  shows(words) {
    return this.becomes(`document.body.innerText.includes(${JSON.stringify(words)})`);
  }

  /**
   * Clicks the button or link with this text or `aria-label`, as a user finds it; waits until it is there.
   * @param {string} label
   */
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
   * @param {string} address
   */
  async load(address) {
    await this.command("Page.navigate", { url: "about:blank" });
    await this.waitFor("location.href==='about:blank'", "the tab to empty");
    await this.command("Page.navigate", { url: address });
    await this.waitFor("document.readyState==='complete'&&location.href!=='about:blank'", "the page to load");
  }

  /**
   * Moves to another screen of the loaded app; the tab keeps its token, a new tab would have none.
   * @param {string} hash
   */
  async goToHash(hash) {
    await this.evaluate(`location.hash=${JSON.stringify(hash)}`);
    await sleep(300);
  }

  async back() {
    await this.evaluate("history.back()");
    await sleep(300);
  }

  async forward() {
    await this.evaluate("history.forward()");
    await sleep(300);
  }

  /** Loads the document again, as the browser's reload button does, and waits until it has loaded. */
  async reload() {
    const loads = this.#count(LOADED);
    await this.command("Page.reload");
    await this.#until(() => this.#count(LOADED) > loads, "the page to load again");
  }

  /** @param {string} method */
  #count(method) {
    return this.events.filter((event) => event.method === method).length;
  }

  /**
   * Waits in Node, not in the page: while its document is replaced, the page answers no evaluation.
   * @param {() => boolean} answer @param {string} awaited
   */
  async #until(answer, awaited) {
    for (let waited = 0; !answer(); waited += POLL_MS) {
      if (waited >= WAIT_MS) throw new Error(`timeout: ${awaited}`);
      await sleep(POLL_MS);
    }
  }

  /** @returns {Promise<string[]>} `directive | blocked address | sample` per CSP violation since the document loaded */
  cspViolations() {
    return this.evaluate(CSP_VIOLATIONS);
  }

  /**
   * Whether the collector comes to hold at least this many violations.
   * @param {number} count
   */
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

  /** @param {string} path */
  async saveScreenshot(path) {
    const { data } = await this.command("Page.captureScreenshot", { format: "png" });
    writeFileSync(path, Buffer.from(data, "base64"));
  }
}
