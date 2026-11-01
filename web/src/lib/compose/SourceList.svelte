<script lang="ts">
// Compose's sources in the order they apply (REQ-003 §2.4–2.5): each moves by its ⋮⋮ handle, dragged with the pointer
// or lifted with Space, moved with the arrow keys and dropped with Space (Escape puts it back); each has its own
// "Follow source template changes" toggle (ADR-017, off when added). While a source moves, its keys go to the move, so
// no shortcut fires; each move is announced.
import { onDestroy, tick } from "svelte";
import Shown from "../Shown.svelte";
import Button from "../ui/Button.svelte";
import Announcement from "./Announcement.svelte";
import { followDrag, type StopDrag } from "./drag";
import { dropIndex, moved, placeOf, type SourceChoice } from "./order";

let { sources = $bindable() }: { sources: SourceChoice[] } = $props();

/** The source on the move: its name, how it moves, and the order before (put back by Escape or a cancelled drag). */
let moving: { raw: string; before: SourceChoice[]; by: "keys" | "pointer" } | null = $state(null);
let announced = $state("");
let host: HTMLOListElement;
// While the list's elements move, the moved handle loses the focus for a moment: that is no leave.
let refocusing = false;
let stopDrag: StopDrag = () => {};
onDestroy(() => stopDrag());

const indexOf = (raw: string) => sources.findIndex((source) => source.template.raw === raw);
const placeNow = (raw: string) => placeOf(sources[indexOf(raw)]?.template.shown ?? "", indexOf(raw), sources.length);
const STEPS: Record<string, -1 | 1> = { ArrowUp: -1, ArrowLeft: -1, ArrowDown: 1, ArrowRight: 1 };

function remove(index: number) {
  sources = sources.filter((_, at) => at !== index);
}

function lift(raw: string, by: "keys" | "pointer") {
  moving = { raw, before: [...sources], by };
  const keys = by === "keys" ? " The arrow keys move it, Space drops it, Escape puts it back." : "";
  announced = `Moving ${placeNow(raw)}.${keys}`;
}

/** Drops the moving source; after a drag its handle takes the focus back, as the list's elements moved. */
function drop() {
  if (moving !== null) {
    const { raw, by } = moving;
    announced = `Dropped ${placeNow(raw)}.`;
    moving = null;
    return by === "pointer" ? focusHandle(raw) : undefined;
  }
}

async function putBack() {
  if (moving !== null) {
    const { raw, before } = moving;
    moving = null;
    sources = before;
    announced = `Put back ${placeNow(raw)}.`;
    await focusHandle(raw);
  }
}

/** The list's elements move with the order, and a moved element loses the focus: its handle takes it back. */
async function focusHandle(raw: string) {
  refocusing = true;
  await tick();
  host.querySelectorAll<HTMLButtonElement>(".handle")[indexOf(raw)]?.focus();
  refocusing = false;
}

function keyed(event: KeyboardEvent, raw: string) {
  if (moving === null && (event.key === " " || event.key === "Enter")) {
    event.preventDefault();
    lift(raw, "keys");
  } else if (moving !== null && event.key !== "Tab") {
    // Every key but Tab (which leaves, dropping the source) belongs to the move: none is a shortcut (REQ-002 §2.3).
    event.preventDefault();
    event.stopPropagation();
    keyedWhileMoving(event.key, raw);
  }
}

async function keyedWhileMoving(key: string, raw: string) {
  const to = indexOf(raw) + (STEPS[key] ?? 0);
  if (key === " " || key === "Enter") {
    drop();
  } else if (key === "Escape") {
    await putBack();
  } else if (to !== indexOf(raw) && to >= 0 && to < sources.length) {
    sources = moved(sources, indexOf(raw), to);
    announced = `Moved ${placeNow(raw)}.`;
    await focusHandle(raw);
  } else if (key in STEPS) {
    announced = `${placeNow(raw)}: already the ${to < 0 ? "first" : "last"}.`;
  }
}

/** A drag by the handle: the source passes each other one whose middle the pointer passes, and stays where let go. */
function grabbed(event: PointerEvent, raw: string) {
  if (event.button !== 0 || moving !== null) {
    return;
  }
  event.preventDefault();
  (event.currentTarget as HTMLButtonElement).focus();
  lift(raw, "pointer");
  stopDrag = followDrag({ move: (pointerY) => dragTo(raw, pointerY), drop, cancel: putBack });
}

function dragTo(raw: string, pointerY: number) {
  const middles = [...host.querySelectorAll<HTMLLIElement>(":scope > li")].map((item) => {
    const box = item.getBoundingClientRect();
    return box.top + box.height / 2;
  });
  sources = moved(sources, indexOf(raw), dropIndex(middles, indexOf(raw), pointerY));
}

/** Leaving the handle while moving it by the keys (Tab, a click elsewhere) drops the source where it is. */
function left(raw: string) {
  if (!refocusing && moving?.by === "keys" && moving.raw === raw) {
    drop();
  }
}
</script>

<ol class="sources" class:dragging={moving?.by === "pointer"} bind:this={host}>
  {#each sources as source, index (source.template.raw)}
    <li class:moving={moving?.raw === source.template.raw}>
      <button
        type="button"
        class="handle"
        aria-label={`move ${source.template.shown}`}
        aria-describedby="compose-move-help"
        aria-pressed={moving?.raw === source.template.raw}
        onkeydown={(event) => keyed(event, source.template.raw)}
        onpointerdown={(event) => grabbed(event, source.template.raw)}
        onblur={() => left(source.template.raw)}
      >
        ⋮⋮
      </button>
      <span class="name"><Shown label={source.template} wrap="anywhere" /></span>
      <label class="follow">
        <input
          type="checkbox"
          aria-label={`Follow source template changes of ${source.template.shown}`}
          bind:checked={source.follow}
        >
        Follow source template changes
      </label>
      <Button aria-label={`remove ${source.template.shown}`} onclick={() => remove(index)}>Remove</Button>
    </li>
  {/each}
</ol>
<p id="compose-move-help" class="muted help">
  Drag a source by its ⋮⋮ handle, or focus the handle and press Space, an arrow key, then Space.
</p>
<Announcement text={announced} />

<style>
.sources {
  list-style: none;
  padding: 0;
  margin: 0;
}
.sources li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-1) 0;
}
.sources li.moving {
  outline: 2px dashed var(--color-border-strong);
  outline-offset: 2px;
}
.dragging {
  user-select: none;
  cursor: grabbing;
}
.name {
  flex: 1 1 8rem;
  min-width: 0;
}
.handle {
  font: inherit;
  font-weight: 700;
  min-height: 2rem;
  min-width: 2rem;
  border: 1px solid var(--color-border-strong);
  border-radius: var(--radius-sm);
  background: var(--color-button);
  color: var(--color-on-button);
  cursor: grab;
  touch-action: none;
}
.follow {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
}
.help {
  font-size: var(--text-sm);
}
</style>
