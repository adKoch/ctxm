// The preset selector's focus across a preset change on PreviewScreen (web-ui rule 11): toggling a preset opens the
// new preview address and mounts a fresh screen, so the toggled control regains focus unless the user moved it
// meanwhile. Same pattern as `versions/selector-focus.ts`.

export const FIRST_PRESET = "";

let target: string | null = null;

/** Records which preset control (`raw` preset name, or `FIRST_PRESET` after clearing) should regain focus. */
export function askPresetFocus(preset: string): void {
  target = preset;
}

/** The preset control that asked for focus on this mount, or `null`. */
export function presetFocusAsked(): string | null {
  return target;
}

/** Forgets the focus request once the mounted preview screen has read it. */
export function forgetPresetFocus(): void {
  target = null;
}
