<script lang="ts">
// The frame every screen sits in (REQ-002 §2.1): the sidebar beside the screen, the breadcrumb and the UI's Back
// above it. In a narrow window the sidebar is a bar on top and nothing is wider than the window.
import type { Snippet } from "svelte";
import type { Screen } from "../navigation";
import Button from "../ui/Button.svelte";
import Breadcrumb from "./Breadcrumb.svelte";
import Sidebar from "./Sidebar.svelte";
import type { Crumb, Section } from "./trail";

interface Props {
  section: Section | null;
  trail: Crumb[];
  open: (screen: Screen) => void;
  /** The browser's back, offered while the UI has an entry of its own before this one. */
  back?: () => void;
  children: Snippet;
}

let { section, trail, open, back, children }: Props = $props();
</script>

<div class="frame">
  <Sidebar current={section} {open} />
  <div class="content">
    <div class="way">
      <Breadcrumb {trail} {open} />
      {#if back}
        <Button onclick={back}>Back</Button>
      {/if}
    </div>
    <main>{@render children()}</main>
  </div>
</div>

<style>
.frame {
  display: grid;
  grid-template-columns: 11rem minmax(0, 1fr);
  gap: var(--space-5);
}
.content {
  min-width: 0;
}
.way {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2) var(--space-4);
  padding: var(--space-5) 0 var(--space-2);
  border-bottom: 1px solid var(--color-border);
}
main {
  /* A screen wider than a narrow window scrolls inside itself; the page never scrolls sideways. */
  overflow-x: auto;
  /* Room for the focus ring of what sits at its edge, which the scrolling would clip. */
  padding-inline: var(--space-1);
  margin-inline: calc(-1 * var(--space-1));
  min-width: 0;
}

@media (max-width: 40rem) {
  .frame {
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
  }
  .way {
    padding-top: var(--space-3);
  }
}
</style>
