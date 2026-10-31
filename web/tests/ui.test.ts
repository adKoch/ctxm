// The building blocks of the look (src/lib/ui/): what they render and that they render no inline style.

import { type Component, createRawSnippet, flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import type { FileState } from "../src/lib/api/project-types.ts";
import Badge from "../src/lib/ui/Badge.svelte";
import Button from "../src/lib/ui/Button.svelte";
import Card from "../src/lib/ui/Card.svelte";
import PageHeader from "../src/lib/ui/PageHeader.svelte";
import StatusBadge from "../src/lib/ui/StatusBadge.svelte";

const STATES: FileState[] = ["conflicted", "modified", "unchanged", "missing", "unreadable"];

let mounted: ReturnType<typeof mount>[] = [];

afterEach(() => {
  for (const component of mounted) {
    unmount(component);
  }
  mounted = [];
  document.body.innerHTML = "";
});

// biome-ignore lint/suspicious/noExplicitAny: each building block has its own props; the helper takes any of them.
function render(component: Component<any>, props: Record<string, unknown>): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted.push(mount(component, { target, props }));
  flushSync();
  return target;
}

function text(content: string) {
  return createRawSnippet(() => ({ render: () => `<span>${content}</span>` }));
}

describe("StatusBadge", () => {
  it.each(STATES)("shows the state %s by its word", (state) => {
    const root = render(StatusBadge, { state });
    expect(root.querySelector(".badge")?.textContent).toBe(state);
  });

  it("gives each state a colour class of its own", () => {
    const classes = STATES.map((state) => render(StatusBadge, { state }).querySelector(".badge")?.className ?? "");
    const tones = classes.map((name) => name.match(/badge-[a-z]+/)?.[0]);
    expect(new Set(tones).size).toBe(STATES.length);
  });
});

describe("Button", () => {
  it("is a plain button of the secondary look unless told otherwise", () => {
    const button = render(Button, { children: text("Back") }).querySelector("button");
    expect(button?.type).toBe("button");
    expect(button?.classList.contains("btn-secondary")).toBe(true);
    expect(button?.textContent).toBe("Back");
  });

  it("takes its variant, its label and its click handler", () => {
    let clicks = 0;
    const props = { variant: "primary", "aria-label": "confirm", onclick: () => clicks++, children: text("Go") };
    const button = render(Button, props).querySelector("button");
    button?.click();
    expect(button?.classList.contains("btn-primary")).toBe(true);
    expect(button?.getAttribute("aria-label")).toBe("confirm");
    expect(clicks).toBe(1);
  });
});

describe("Card and PageHeader", () => {
  it("render their header, title, subtitle and actions in place", () => {
    const card = render(Card, { label: "a template", header: text("rust"), children: text("body") });
    const header = render(PageHeader, { id: "t", title: text("Library"), subtitle: text("4"), actions: text("A") });
    expect(card.querySelector("section[aria-label='a template'] .card-header")?.textContent).toBe("rust");
    expect(card.querySelector(".card-body")?.textContent).toBe("body");
    expect(header.querySelector("h2#t")?.textContent).toBe("Library");
    expect(header.querySelector(".subtitle")?.textContent).toBe("4");
    expect(header.querySelector(".actions")?.textContent).toBe("A");
  });
});

it("renders no inline style in any building block", () => {
  const roots = [
    render(Badge, { tone: "info", children: text("copy") }),
    render(Button, { variant: "danger", children: text("Delete") }),
    render(Card, { children: text("body") }),
    render(PageHeader, { title: text("Projects") }),
    ...STATES.map((state) => render(StatusBadge, { state })),
  ];
  for (const root of roots) {
    expect(root.querySelector("[style], style")).toBeNull();
  }
});
