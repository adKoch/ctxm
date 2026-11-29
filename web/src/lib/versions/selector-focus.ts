// The version selector's focus across a version change (web-ui rule 11). The app mounts a new screen for every
// version, so the control that asked (the selector, "Show the latest") is gone; the new screen's selector takes the
// focus as though it had stayed. Asked by `open`'s `then`, which runs only once the version is opened (never after
// Stay) and before the next screen is built (`ScreenContext.open`), so the new screen reads it at mount and forgets
// it: a page opened another way later keeps the focus where it is.

let asked = false;

/** The template screen about to be shown was opened by a version control. */
export function askSelectorFocus(): void {
  asked = true;
}

/** Whether the template screen being mounted was opened by a version control. */
export function selectorFocusAsked(): boolean {
  return asked;
}

/** Forgets the request, once a template screen has read it. */
export function forgetSelectorFocus(): void {
  asked = false;
}
