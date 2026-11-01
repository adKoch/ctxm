// The level a Markdown `#` heading takes on the page, so a rendered text's headings sit one level below the heading
// it is shown under (the outline a screen reader lists). A screen sets it for the views below it; on a screen that
// sets nothing the text sits under the `h2` title, so `#` is an `h3`.
import { getContext, setContext } from "svelte";

/** Below a screen's `h2` title. */
export const SCREEN_HEADING = 3;

const KEY = Symbol("markdown heading level");

/** Every `MarkdownView` below the calling component renders `#` as an `h<level>`. Call it while the component starts. */
export function setMarkdownHeading(level: number): void {
  setContext(KEY, level);
}

/** The level of `#` for the calling component's views. */
export function markdownHeading(): number {
  return getContext<number | undefined>(KEY) ?? SCREEN_HEADING;
}
