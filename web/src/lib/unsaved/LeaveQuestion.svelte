<script lang="ts">
// Asks before unsaved changes are dropped (REQ-004 §2.4): a modal dialog, Stay focused first, Esc stays; and the
// browser's own question before a reload or closing the tab, which a page cannot word or style.
import Button from "../ui/Button.svelte";
import type { LeaveGuard } from "./leave-guard.svelte";
import { hasUnsaved } from "./unsaved";

let { guard }: { guard: LeaveGuard } = $props();

// `bind:this` sets it back to null once the dialog is gone.
let dialog: HTMLDialogElement | null = $state(null);

$effect(() => {
  if (dialog !== null) {
    return shown(dialog);
  }
});

function warn(event: BeforeUnloadEvent) {
  if (hasUnsaved()) {
    event.preventDefault();
    // Browsers before the standard's preventDefault ask only when this is set.
    event.returnValue = true;
  }
}

/** Shows the dialog modal with Stay focused; gives the focus back where it was once the dialog goes. */
function shown(dialog: HTMLDialogElement) {
  const focusBefore = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  dialog.showModal();
  dialog.querySelector<HTMLButtonElement>("button")?.focus();
  return () => {
    if (focusBefore?.isConnected) {
      focusBefore.focus();
    }
  };
}

/**
 * While the question is shown it is the only thing a key acts on: caught before any other listener (the window's
 * shortcuts, a screen's own keys), Esc stays and any other key does only its default (Tab, Enter on a button).
 */
function pressed(event: KeyboardEvent) {
  if (guard.question === null) {
    return;
  }
  event.stopPropagation();
  if (event.key === "Escape") {
    event.preventDefault();
    guard.refuse();
  }
}

function cancelled(event: Event) {
  event.preventDefault();
  guard.refuse();
}
</script>

<svelte:window onbeforeunload={warn} onkeydowncapture={pressed} />

{#if guard.question !== null}
  <dialog
    class="leave-question"
    aria-labelledby="leave-title"
    aria-describedby="leave-why"
    oncancel={cancelled}
    bind:this={dialog}
  >
    <h3 id="leave-title">Leave without saving?</h3>
    <p id="leave-why">Changes on this screen are not saved. Leaving drops them.</p>
    <p class="answers">
      <Button variant="primary" onclick={() => guard.refuse()}>Stay</Button>
      <Button onclick={() => guard.agree()}>Leave without saving</Button>
    </p>
  </dialog>
{/if}

<style>
.leave-question {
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
.answers {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
  margin-bottom: 0;
}
</style>
