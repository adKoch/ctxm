<script lang="ts">
// A link to a screen, at the screen's address: a plain click opens it in the UI (a new history entry, as every
// screen's own buttons do); a click with a modifier or another button is the browser's (a new tab or window).
import type { Snippet } from "svelte";
import type { Screen } from "../navigation";
import { addressOf } from "../routes";

interface Props {
  screen: Screen;
  open: (screen: Screen) => void;
  /** The link is the page shown (`aria-current="page"`). */
  current?: boolean;
  title?: string;
  children: Snippet;
}

let { screen, open, current = false, title, children }: Props = $props();

function opensInPlace(event: MouseEvent): boolean {
  return event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;
}

function follow(event: MouseEvent) {
  if (opensInPlace(event)) {
    event.preventDefault();
    open(screen);
  }
}
</script>

<a href={addressOf(screen)} aria-current={current ? "page" : undefined} {title} onclick={follow}
  >{@render children()}</a
>
