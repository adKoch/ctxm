<script lang="ts">
// The keyboard shortcuts (REQ-002 §2.3) and their list: one key opens a sidebar section or focuses the filter, `?`
// shows the list, as does the button under the sidebar. Which key does what, and when a key is typed instead:
// `../shortcuts.ts`.
import { tick } from "svelte";
import type { Screen } from "../navigation";
import { SHORTCUTS, type Shortcut, shortcutOf } from "../shortcuts";
import { focusFilterField, hasFilterField } from "../shortcuts-focus";
import Button from "../ui/Button.svelte";
import { SECTIONS, type Section } from "./trail";

let { current, open }: { current: Section | null; open: (screen: Screen, then?: () => void) => void } = $props();

let listShown = $state(false);
let closeButton: HTMLButtonElement | undefined = $state();
/** Where the focus was before the list was shown, to go back there when it is hidden. */
let focusBefore: HTMLElement | null = null;

function pressed(event: KeyboardEvent) {
  if (listShown && event.key === "Escape") {
    event.preventDefault();
    hideList();
    return;
  }
  const shortcut = shortcutOf(event);
  if (shortcut !== null) {
    // Otherwise the key would also be typed into the field the filter shortcut focuses.
    event.preventDefault();
    run(shortcut);
  }
}

function run(shortcut: Shortcut) {
  if (shortcut.kind === "list") {
    toggleList();
    return;
  }
  listShown = false;
  if (shortcut.kind === "section") {
    openSection(shortcut.section);
  } else {
    goToFilter();
  }
}

function openSection(section: Section, then?: () => void) {
  const found = SECTIONS.find((candidate) => candidate.section === section);
  if (found !== undefined) {
    open(found.screen, then);
  }
}

/**
 * The filter of the screen shown; on a screen without one, that of its section's list (Library unless Projects), once
 * that list is shown: not while the leave question is asked, nor after Stay.
 */
function goToFilter() {
  if (hasFilterField()) {
    focusFilterField();
    return;
  }
  openSection(current === "projects" ? "projects" : "library", () => void tick().then(focusFilterField));
}

function toggleList() {
  if (listShown) {
    hideList();
  } else {
    void showList();
  }
}

async function showList() {
  focusBefore = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  listShown = true;
  await tick();
  closeButton?.focus();
}

function hideList() {
  listShown = false;
  if (focusBefore?.isConnected) {
    focusBefore.focus();
  }
}
</script>

<svelte:window onkeydown={pressed} />

<Button onclick={() => showList()} aria-keyshortcuts="?" title="Keyboard shortcuts (press ?)">Shortcuts</Button>

{#if listShown}
  <div class="shortcut-list" role="dialog" aria-labelledby="shortcuts-title">
    <h3 id="shortcuts-title">Keyboard shortcuts</h3>
    <p class="muted">Not while typing in a field or an editor.</p>
    <dl>
      {#each SHORTCUTS as { key, what } (key)}
        <dt><kbd>{key}</kbd></dt>
        <dd>{what}</dd>
      {/each}
      <dt><kbd>Esc</kbd></dt>
      <dd>Hide this list; in the filter box, clear it</dd>
    </dl>
    <button type="button" bind:this={closeButton} onclick={hideList}>Close</button>
  </div>
{/if}

<style>
.shortcut-list {
  position: fixed;
  z-index: 10;
  inset-block-start: var(--space-6);
  inset-inline: 0;
  margin-inline: auto;
  width: min(26rem, calc(100% - 2 * var(--space-4)));
  padding: var(--space-4) var(--space-5);
  background: var(--color-surface);
  color: var(--color-text);
  border: 1px solid var(--color-border-strong);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
}
h3 {
  margin-top: 0;
}
dl {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: var(--space-2) var(--space-4);
}
dt,
dd {
  margin: 0;
}
</style>
