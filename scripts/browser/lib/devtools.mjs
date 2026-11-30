// The DevTools protocol over the browser's debugging pipe (no package, no port): the browser reads commands on its
// descriptor 3 and writes answers and events on its descriptor 4, each a JSON text ended by a zero byte. One
// connection per browser, one tab on it. It ends with the browser, which is stopped by its PID (chromium.mjs).
// The pipe, and what it costs when the browser ends: wiki/pages/web-ui/checks/browser-drivers/pipe-and-children.md.

const ANSWER_TIMEOUT_MS = 30_000;
const MESSAGE_END = "\0";
/** Where the collector keeps the violations in the page; page.mjs reads it. */
export const CSP_VIOLATIONS = "window.__csp";
const CSP_COLLECTOR = `${CSP_VIOLATIONS}=[];document.addEventListener('securitypolicyviolation',e=>${CSP_VIOLATIONS}.push(e.violatedDirective+' | '+e.blockedURI+' | '+(e.sample||'')));`;

/**
 * @typedef {object} Pipe the check's two ends of a browser's debugging pipe (chromium.mjs makes them)
 * @property {import("node:stream").Writable} toBrowser
 * @property {import("node:stream").Readable} fromBrowser
 */

/**
 * @typedef {object} DevToolsEvent a message of the browser that answers no command
 * @property {string} method
 * @property {any} [params]
 */

/**
 * @typedef {object} Waiting a command sent and not yet answered
 * @property {string} method
 * @property {(result: any) => void} resolve
 * @property {(reason: unknown) => void} reject
 * @property {NodeJS.Timeout} unanswered the timer that fails it
 */

/**
 * @typedef {object} Pending
 * @property {Map<number, Waiting>} waiting by the command's number
 * @property {boolean} closed whether the browser ended
 */

/**
 * @typedef {object} DevTools
 * @property {(method: string, params?: object, sessionId?: string) => Promise<any>} send resolves with the
 *   command's result, rejects with its error
 * @property {DevToolsEvent[]} events every event so far, oldest first
 * @property {(listener: (event: DevToolsEvent) => void) => void} onEvent calls the listener for each later event
 */

/**
 * @typedef {object} Tab
 * @property {(method: string, params?: object) => Promise<any>} command a DevTools command on this tab
 * @property {DevToolsEvent[]} events the connection's events
 * @property {DevTools["onEvent"]} onEvent
 */

/**
 * Speaks DevTools over the pipe. A command may be sent at once: the browser answers when it is up.
 * @param {Pipe} pipe
 * @returns {DevTools}
 */
export function connectDevTools({ toBrowser, fromBrowser }) {
  /** @type {Pending} */
  const pending = { waiting: new Map(), closed: false };
  /** @type {DevToolsEvent[]} */
  const events = [];
  /** @type {((event: DevToolsEvent) => void)[]} */
  const listeners = [];
  ignoreBrokenPipe([toBrowser, fromBrowser]);
  failPendingWhenClosed(fromBrowser, pending);
  deliverMessages(fromBrowser, (message) => settleOrCollect(message, pending.waiting, { events, listeners }));
  return { send: sender(toBrowser, pending), events, onEvent: (listener) => listeners.push(listener) };
}

/**
 * The browser is stopped by KILL in the middle of anything, so a pipe that breaks is no error of the check's own;
 * what it means for the commands is failPendingWhenClosed's.
 * @param {(import("node:stream").Writable | import("node:stream").Readable)[]} ends
 */
function ignoreBrokenPipe(ends) {
  for (const end of ends) end.on("error", () => {});
}

/**
 * A browser that ended answers nothing more: its commands fail at once, not each after its timeout.
 * @param {import("node:stream").Readable} fromBrowser
 * @param {Pending} pending
 */
function failPendingWhenClosed(fromBrowser, pending) {
  fromBrowser.on("close", () => {
    pending.closed = true;
    for (const { method, reject, unanswered } of pending.waiting.values()) {
      clearTimeout(unanswered);
      reject(closedBefore(method));
    }
    pending.waiting.clear();
  });
}

/** The browser ended, or its pipe broke: a command that fails so got no answer, which is not a refused one. */
export class PipeClosed extends Error {}

/** @param {string} method */
function closedBefore(method) {
  return new PipeClosed(`the browser's debugging pipe closed before it answered ${method}`);
}

/**
 * Calls `deliver` with each whole message; one cut in two by the pipe waits for its rest.
 * @param {import("node:stream").Readable} fromBrowser
 * @param {(message: any) => void} deliver
 */
function deliverMessages(fromBrowser, deliver) {
  let unfinished = "";
  fromBrowser.setEncoding("utf8");
  fromBrowser.on("data", (chunk) => {
    const texts = (unfinished + chunk).split(MESSAGE_END);
    unfinished = texts.pop() ?? "";
    for (const text of texts) deliver(JSON.parse(text));
  });
}

/**
 * A command the browser never answers fails after a while, so a driver fails with its screen instead of waiting for
 * the budget.
 * @param {import("node:stream").Writable} toBrowser
 * @param {Pending} pending
 * @returns {DevTools["send"]}
 */
function sender(toBrowser, pending) {
  let lastId = 0;
  return (method, params = {}, sessionId = undefined) =>
    new Promise((resolve, reject) => {
      if (pending.closed) {
        reject(closedBefore(method));
        return;
      }
      lastId += 1;
      const unanswered = setTimeout(reject, ANSWER_TIMEOUT_MS, new Error(`DevTools did not answer ${method}`));
      pending.waiting.set(lastId, { method, resolve, reject, unanswered });
      toBrowser.write(JSON.stringify({ id: lastId, method, params, sessionId }) + MESSAGE_END);
    });
}

/**
 * @param {any} message
 * @param {Pending["waiting"]} waiting
 * @param {{ events: DevToolsEvent[], listeners: ((event: DevToolsEvent) => void)[] }} collected
 */
function settleOrCollect(message, waiting, { events, listeners }) {
  const asked = waiting.get(message.id);
  if (asked) {
    waiting.delete(message.id);
    settle(asked, message);
  } else if (message.method) {
    events.push(message);
    for (const listener of listeners) listener(message);
  }
}

/** @param {Waiting} asked @param {any} message */
function settle(asked, message) {
  clearTimeout(asked.unanswered);
  if (message.error) {
    asked.reject(new Error(`DevTools refused a command: ${JSON.stringify(message.error)}`));
  } else {
    asked.resolve(message.result);
  }
}

/**
 * Opens a tab in the browser, with the Log, Runtime and Page domains on and a collector of CSP violations in every
 * document (an injected script is not subject to the page's CSP).
 * @param {DevTools} devTools
 * @returns {Promise<Tab>}
 */
export async function openTab(devTools) {
  const { targetId } = await devTools.send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await devTools.send("Target.attachToTarget", { targetId, flatten: true });
  /** @param {string} method @param {object} [params] */
  const command = (method, params) => devTools.send(method, params, sessionId);
  for (const domain of ["Log", "Runtime", "Page"]) {
    await command(`${domain}.enable`);
  }
  await command("Page.addScriptToEvaluateOnNewDocument", { source: CSP_COLLECTOR });
  return { command, events: devTools.events, onEvent: devTools.onEvent };
}

/** @param {DevTools} devTools @returns {Promise<string>} what the browser calls itself, `Chrome/<version>` */
export async function browserProduct(devTools) {
  return (await devTools.send("Browser.getVersion")).product;
}
