// Unsaved changes on the screen shown (REQ-004 §2.4): a part holding text the user has not saved says so here, and the
// shell asks before a sidebar or breadcrumb link, a shortcut, Back or Forward drops it, and lets the browser ask
// before a reload or closing the tab (`../../App.svelte`).

import { onMount } from "svelte";

const holders = new Set<() => boolean>();

/**
 * Called while a component is set up: `isUnsaved` tells, whenever asked, whether it holds changes not saved. It is
 * asked as long as the component is mounted.
 */
export function holdUnsaved(isUnsaved: () => boolean): void {
  onMount(() => {
    holders.add(isUnsaved);
    return () => {
      holders.delete(isUnsaved);
    };
  });
}

/** Whether any part mounted holds changes not saved. */
export function hasUnsaved(): boolean {
  return [...holders].some((isUnsaved) => isUnsaved());
}
