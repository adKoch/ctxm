// The DevTools protocol over Node's own WebSocket (no package): one connection to the browser, one tab on it. The
// connection ends with the browser, which is stopped by its PID (chromium.mjs).
// What the steps are and why: wiki/pages/web-ui/checks/browser-check.md.

const ANSWER_TIMEOUT_MS = 30_000;
/** Where the collector keeps the violations in the page; page.mjs reads it. */
export const CSP_VIOLATIONS = "window.__csp";
const CSP_COLLECTOR = `${CSP_VIOLATIONS}=[];document.addEventListener('securitypolicyviolation',e=>${CSP_VIOLATIONS}.push(e.violatedDirective+' | '+e.blockedURI+' | '+(e.sample||'')));`;

/**
 * @typedef {object} DevTools
 * @property {(method: string, params?: object, sessionId?: string) => Promise<any>} send resolves with the
 *   command's result, rejects with its error
 * @property {object[]} events every event so far, oldest first
 * @property {(listener: (event: any) => void) => void} onEvent calls the listener for each later event
 */

/**
 * @typedef {object} Tab
 * @property {(method: string, params?: object) => Promise<any>} command a DevTools command on this tab
 * @property {object[]} events the connection's events
 * @property {DevTools["onEvent"]} onEvent
 */

/**
 * Connects to the browser's DevTools address.
 * @param {string} url the address guards.mjs accepted
 * @returns {Promise<DevTools>}
 */
export async function connectDevTools(url) {
  const socket = new WebSocket(url);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = () => reject(new Error("the DevTools connection was refused"));
  });
  const waiting = new Map();
  const events = [];
  const listeners = [];
  socket.onmessage = (message) => settleOrCollect(JSON.parse(message.data), waiting, { events, listeners });
  return { send: sender(socket, waiting), events, onEvent: (listener) => listeners.push(listener) };
}

/**
 * A command the browser never answers fails after a while, so a driver fails with its screen instead of waiting for
 * the budget.
 */
function sender(socket, waiting) {
  let lastId = 0;
  return (method, params = {}, sessionId = undefined) =>
    new Promise((resolve, reject) => {
      lastId += 1;
      const unanswered = setTimeout(reject, ANSWER_TIMEOUT_MS, new Error(`DevTools did not answer ${method}`));
      waiting.set(lastId, { resolve, reject, unanswered });
      socket.send(JSON.stringify({ id: lastId, method, params, sessionId }));
    });
}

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
