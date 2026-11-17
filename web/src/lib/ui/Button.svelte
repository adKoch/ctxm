<script lang="ts">
// A button of the UI's look: `primary` for the screen's main action, `danger` for one that cannot be taken back,
// `secondary` for the rest, `link` for one that reads as a link. A link is underlined `always`, or on `hover`: only
// while the pointer is over it or it has focus (the outline's names, REQ-008 amendment 1). It takes a
// button's attributes except `class` and `style` (no inline style: the page's CSP); its type is `button` unless set.
import type { Snippet } from "svelte";
import type { HTMLButtonAttributes } from "svelte/elements";

type Variant = "primary" | "secondary" | "danger" | "link";

interface Props extends Omit<HTMLButtonAttributes, "class" | "style" | "children"> {
  variant?: Variant;
  /** When a `link` is underlined. */
  underline?: "always" | "hover";
  children: Snippet;
}

let { variant = "secondary", underline = "always", type = "button", children, ...rest }: Props = $props();
</script>

<button {...rest} {type} class={["btn", `btn-${variant}`, { "underline-hover": underline === "hover" }]}>
  {@render children()}
</button>

<style>
.btn {
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
  font: inherit;
  font-size: var(--text-sm);
  font-weight: 600;
  line-height: var(--leading-tight);
  min-height: 2rem;
  padding: var(--space-1) var(--space-3);
  border: 1px solid transparent;
  border-radius: var(--radius-sm);
  cursor: pointer;
}
.btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
.btn-primary {
  background: var(--color-primary);
  color: var(--color-on-primary);
}
.btn-primary:hover:not(:disabled) {
  background: var(--color-primary-hover);
}
.btn-secondary {
  background: var(--color-button);
  color: var(--color-on-button);
  border-color: var(--color-border-strong);
}
.btn-secondary:hover:not(:disabled) {
  background: var(--color-button-hover);
}
.btn-danger {
  background: var(--color-danger);
  color: var(--color-on-danger);
}
.btn-danger:hover:not(:disabled) {
  background: var(--color-danger-hover);
}
.btn-link {
  background: none;
  color: var(--color-link);
  padding: 0;
  min-height: 0;
  font-weight: inherit;
  font-size: inherit;
  text-decoration: underline;
}
.btn-link.underline-hover:not(:hover, :focus) {
  text-decoration: none;
}
</style>
