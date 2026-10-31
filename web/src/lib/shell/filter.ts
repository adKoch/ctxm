// The filter of Library and Projects (REQ-002 §2.3). Matching follows what is shown: a name's `shown` form, its
// hidden characters written `\u{X}`, so what a user reads on a card is what the filter finds. Case is ignored.

/** Whether a name as shown holds the filter's text; every name holds an empty filter. */
export function showsFilter(shown: string, filter: string): boolean {
  return shown.toLowerCase().includes(filter.toLowerCase());
}

/** The items whose shown name holds the filter's text, in their order. */
export function narrowed<T>(items: readonly T[], filter: string, shownOf: (item: T) => string): T[] {
  return items.filter((item) => showsFilter(shownOf(item), filter));
}
