<script lang="ts">
// The sidebar: the app's name and its sections, Library, Projects and Compose; the section of the screen shown is
// highlighted and marked `aria-current="page"`, so the highlight is not colour alone (REQ-002 §2.1). Under them, the
// keyboard shortcuts that reach them and their list (REQ-002 §2.3).
import type { Screen } from "../navigation";
import ScreenLink from "./ScreenLink.svelte";
import Shortcuts from "./Shortcuts.svelte";
import { SECTIONS, type Section } from "./trail";

let { current, open }: { current: Section | null; open: (screen: Screen, then?: () => void) => void } = $props();
</script>

<div class="sidebar">
  <h1>ctxm</h1>
  <nav aria-label="Sections">
    <ul>
      {#each SECTIONS as { section, word, screen } (section)}
        <li class:current={section === current}>
          <ScreenLink {screen} {open} current={section === current}>{word}</ScreenLink>
        </li>
      {/each}
    </ul>
  </nav>
  <div class="shortcuts">
    <Shortcuts {current} {open} />
  </div>
</div>

<style>
.sidebar {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  padding: var(--space-5) 0;
}
h1 {
  margin: 0 var(--space-3);
}
.shortcuts {
  margin: 0 var(--space-3);
}
ul {
  display: flex;
  flex-direction: column;
  /* The sections are as wide as the widest of them, not the whole column. */
  width: fit-content;
  gap: var(--space-1);
  list-style: none;
  margin: 0;
  padding: 0;
}
li :global(a) {
  display: block;
  padding: var(--space-2) var(--space-3);
  border-left: 3px solid transparent;
  border-radius: var(--radius-sm);
  color: var(--color-text);
  text-decoration: none;
}
li :global(a:hover) {
  background: var(--color-button-hover);
}
li.current :global(a) {
  border-left-color: var(--color-primary);
  background: var(--color-surface);
  color: var(--color-link);
  font-weight: 600;
}

/* A narrow window: the sidebar becomes a bar above the screen, its sections in one row. */
@media (max-width: 40rem) {
  .sidebar {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--color-border);
  }
  h1,
  .shortcuts {
    margin: 0;
  }
  ul {
    flex-direction: row;
    flex-wrap: wrap;
  }
  li :global(a) {
    border-left: none;
    border-bottom: 3px solid transparent;
  }
  li.current :global(a) {
    border-bottom-color: var(--color-primary);
  }
}
</style>
