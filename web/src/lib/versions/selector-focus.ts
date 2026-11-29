// The version selector's focus across a version change (web-ui rule 11). The app mounts a new screen for every
// version, so the field the user changed is gone; the new screen's field takes the focus as though it had stayed.
// Asked only once the version is opened, never after Stay; the next template screen forgets it at mount, so a page
// opened another way later keeps the focus where it is.

let asked = false;

/** The template screen about to be shown was opened by a change of the version selector. */
export function askSelectorFocus(): void {
  asked = true;
}

/** Whether the template screen being mounted was opened by a change of the version selector. */
export function selectorFocusAsked(): boolean {
  return asked;
}

/** Forgets the request, once a template screen has read it. */
export function forgetSelectorFocus(): void {
  asked = false;
}
