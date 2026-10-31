// The filter field of the screen shown, so the filter shortcut can focus it (REQ-002 §2.3). A screen has at most one;
// its field is kept while it is mounted.

let filterField: HTMLInputElement | null = null;

/** Keeps `field` as the screen's filter field; the function returned lets it go (on unmount). */
export function keepFilterField(field: HTMLInputElement): () => void {
  filterField = field;
  return () => {
    if (filterField === field) {
      filterField = null;
    }
  };
}

/** Whether the screen shown has a filter field. */
export function hasFilterField(): boolean {
  return filterField?.isConnected === true;
}

/** Moves the focus into the filter field, its text selected so typing replaces it. */
export function focusFilterField() {
  filterField?.focus();
  filterField?.select();
}
