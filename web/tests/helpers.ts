// Shared test setup: the UI against the contract stub (stub/contract.ts), mounted into happy-dom.

import { flushSync, mount, unmount } from "svelte";
import App from "../src/App.svelte";
import { ApiClient, type FetchLike } from "../src/lib/api/client.ts";
import { ContractStub, type StubRequest } from "../stub/contract.ts";

export const TOKEN = "ab".repeat(32);
export const ORIGIN = "http://127.0.0.1:7400";

/** A fetch that hands every request to the stub, as the server would get it. */
export function stubFetch(stub: ContractStub): FetchLike {
  return async (input, init) => {
    const url = new URL(input);
    if (url.origin !== ORIGIN) {
      throw new Error(`request to another origin: ${input}`);
    }
    const headers = new Headers(init.headers);
    const request: StubRequest = {
      method: init.method ?? "GET",
      url: url.pathname + url.search,
      authorization: headers.get("Authorization"),
      contentType: headers.get("Content-Type"),
      body: typeof init.body === "string" ? init.body : null,
    };
    const answer = stub.answer(request);
    return new Response(JSON.stringify(answer.body), {
      status: answer.status,
      headers: { "Content-Type": "application/json" },
    });
  };
}

export interface Mounted {
  stub: ContractStub;
  root: HTMLElement;
  /** Every fetch the UI made, with the init it passed. */
  calls: { url: string; init: RequestInit }[];
  close: () => void;
}

export interface MountOptions {
  nonce?: string;
  stub?: ContractStub;
}

/** The UI in a new tab: at `/`, with no history entry an earlier test left. */
export function mountApp(options: MountOptions = {}): Mounted {
  window.history.replaceState(null, "", "/");
  return reloadApp(options);
}

/** An API client on `stub` that records every fetch it makes, with the init it passed. */
export function recordingClient(stub = new ContractStub()): { api: ApiClient; calls: Mounted["calls"] } {
  const calls: Mounted["calls"] = [];
  const fetchStub = stubFetch(stub);
  const api = new ApiClient({
    token: TOKEN,
    origin: ORIGIN,
    fetch: (url, init) => {
      calls.push({ url, init });
      return fetchStub(url, init);
    },
  });
  return { api, calls };
}

/**
 * A stub library with templates that hold only links, created in the order given (a linked one first) or, for a
 * template the stub already lists, saved with those links in place of its entries.
 */
export async function linkedStub(links: [name: string, linked: string[]][]): Promise<ContractStub> {
  const stub = new ContractStub();
  const { api } = recordingClient(stub);
  for (const [name, linked] of links) {
    const entries = linked.map((template) => ({ kind: "link" as const, template }));
    const { commit: readAt, templates } = await api.listTemplates();
    const listed = templates.some((template) => template.name.raw === name);
    const request = { name, readAt, variables: [], entries };
    await (listed ? api.saveTemplate(request) : api.createTemplate(request));
  }
  return stub;
}

/** The UI loaded again in the same tab, at the address and history entry it has now: a reload or a typed address. */
export function reloadApp(options: MountOptions = {}): Mounted {
  const stub = options.stub ?? new ContractStub();
  const { api, calls } = recordingClient(stub);
  const root = document.createElement("div");
  document.body.append(root);
  const app = mount(App, { target: root, props: { api, nonce: options.nonce } });
  return {
    stub,
    root,
    calls,
    close: () => {
      unmount(app);
      root.remove();
    },
  };
}

/** The UI in a new tab at `address` (`#/…`), as when it is pasted or opened from a bookmark, once it has settled. */
export async function openAddress(address: string): Promise<Mounted> {
  window.history.replaceState(null, "", `/${address}`);
  const mounted = reloadApp();
  await settle();
  return mounted;
}

/** Lets pending responses arrive and the UI update. */
export async function settle(): Promise<void> {
  for (let round = 0; round < 5; round += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    flushSync();
  }
}

/** The button whose text (or aria-label) is exactly `text`. */
export function button(root: HTMLElement, text: string): HTMLButtonElement {
  return named(root, "button", text);
}

/** The first button or link, in the page's order, whose text (or aria-label) is exactly `text`. */
export function control(root: HTMLElement, text: string): HTMLElement {
  return named(root, "button, a[href]", text);
}

/** The element labelled `label` (a card, a section), compared as text: a shown name's `\` is no CSS escape. */
export function labelled(root: HTMLElement, label: string): HTMLElement {
  return named(root, "[aria-label]", label);
}

/** The first element matching `selector`, in the page's order, whose text (or aria-label) is exactly `text`. */
function named<Found extends HTMLElement>(root: HTMLElement, selector: string, text: string): Found {
  const found = [...root.querySelectorAll<Found>(selector)].find(
    (candidate) => candidate.textContent?.trim() === text || candidate.getAttribute("aria-label") === text,
  );
  if (found === undefined) {
    throw new Error(`no ${selector} ${JSON.stringify(text)} in: ${root.textContent}`);
  }
  return found;
}

/** Clicks the button or link `text` (a sidebar or breadcrumb link opens its screen in place). */
export async function click(root: HTMLElement, text: string): Promise<void> {
  control(root, text).click();
  await settle();
}

/** The browser's back button (the UI has none of its own), once the screen before has settled. */
export async function goBack(): Promise<void> {
  window.history.back();
  await settle();
}

/** The text of every element matching the selector. */
export function texts(root: HTMLElement, selector: string): string[] {
  return [...root.querySelectorAll(selector)].map((element) => element.textContent ?? "");
}

/** The text of the first note with the role (`status` or `note`) that says the words; undefined when none does. */
export function noteSaying(root: HTMLElement, role: "status" | "note", words: string): string | undefined {
  return texts(root, `[role="${role}"]`).find((text) => text.includes(words));
}

/** The text of the screen's heading. */
export function heading(mounted: Mounted): string {
  return mounted.root.querySelector("h2")?.textContent ?? "";
}

/**
 * A key pressed as the browser sends it: a `keydown` (bubbling, cancelable) at `target`, by default the element with
 * the focus. Answers whether a handler took it.
 */
export async function press(
  key: string,
  target: Element = document.activeElement ?? document.body,
  modifiers: KeyboardEventInit = {},
): Promise<boolean> {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...modifiers });
  target.dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

/** Types `name` into the screen's `name` field (Compose, the template editor), once the UI has updated. */
export async function typeName(mounted: Mounted, name: string): Promise<void> {
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]');
  if (input === null) {
    throw new Error("no name field");
  }
  input.value = name;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

/** The question asked before unsaved changes are dropped, if it is shown. */
export function leaveQuestion(mounted: Mounted): HTMLDialogElement | null {
  return mounted.root.querySelector<HTMLDialogElement>("dialog.leave-question");
}
