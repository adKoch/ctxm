<script lang="ts">
// The version of a template a page shows: a labelled native `select`, so the keyboard uses it as any field. The first
// choice is the latest, the template as the library holds it now; then every release, the latest first as the server
// lists them (REQ-010 A1.2). A version the releases do not hold (an address the server refuses) is a choice of its
// own, worded "Version not found", so the field never shows a blank. Versions are plain ASCII.
import { onMount } from "svelte";
import type { Release, Version } from "../api/types";

interface Props {
  releases: Release[];
  /** The version shown; none for the latest. */
  selected: Version | undefined;
  choose: (version: Version | undefined) => void;
  /**
   * Takes the focus once shown, unless the user has moved it meanwhile: the page was opened by a version control
   * (this field, "Show the latest") on the page before.
   */
  focused: boolean;
}

let { releases, selected, choose, focused }: Props = $props();

let field: HTMLSelectElement | undefined = $state();

const unknown = $derived(selected !== undefined && !releases.some((release) => release.version === selected));

// The list may come after the template: a control the user reached meanwhile keeps the focus.
onMount(() => {
  if (focused && !hasFocusedControl()) {
    field?.focus();
  }
});

function hasFocusedControl(): boolean {
  const active = document.activeElement;
  return active !== null && active !== document.body && active.isConnected;
}

// Read from the field's `value`, as the sort choice does: happy-dom does not match `:checked`, so a bound field
// could never be picked in a component test. The field then shows the page's version again until a new page shows
// the one chosen: the user may stay on this one (the leave question), and `value` alone would not put it back, since
// `selected` did not change.
function pick(event: Event & { currentTarget: HTMLSelectElement }) {
  const picked = event.currentTarget.value;
  event.currentTarget.value = selected ?? "";
  choose(picked === "" ? undefined : picked);
}
</script>

<label class="versions">
  <span>Version</span>
  <select bind:this={field} value={selected ?? ""} onchange={pick}>
    <option value="">Latest</option>
    {#each releases as release (release.commit + release.version)}
      <option value={release.version}>{release.version}</option>
    {/each}
    {#if unknown}
      <option value={selected}>Version not found</option>
    {/if}
  </select>
</label>

<style>
.versions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  margin-bottom: var(--space-3);
  font-size: var(--text-sm);
  font-weight: 600;
}
select {
  min-width: 0;
  max-width: 100%;
  font-weight: normal;
}
</style>
