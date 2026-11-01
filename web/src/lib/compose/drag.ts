// A pointer drag that follows the pointer over the whole window until it is let go, cancelled, or Escape is pressed.

/** What a drag does as the pointer moves, when it is dropped, and when it is cancelled. */
export interface DragSteps {
  move: (pointerY: number) => void;
  drop: () => void;
  cancel: () => void;
}

/** Ends a drag at once, doing nothing more: for a list that goes away mid-drag. */
export type StopDrag = () => void;

/**
 * Follows a drag that started with a pointer press. Every key pressed meanwhile belongs to the drag: its default is
 * prevented, so no shortcut fires while dragging (REQ-002 §2.3), and Escape cancels it.
 */
export function followDrag(steps: DragSteps): StopDrag {
  const listeners = listenersOf(steps, () => stop);
  const stop = listen(listeners);
  return stop;
}

type Listeners = Record<"pointermove" | "pointerup" | "pointercancel" | "keydown", (event: Event) => void>;

/** Each listener ends the drag (`stopOf()`) before its last step, so the step runs with the window quiet again. */
function listenersOf(steps: DragSteps, stopOf: () => StopDrag): Listeners {
  const finish = (then: () => void) => {
    stopOf()();
    then();
  };
  return {
    pointermove: (event) => steps.move((event as PointerEvent).clientY),
    pointerup: () => finish(steps.drop),
    pointercancel: () => finish(steps.cancel),
    keydown: (event) => {
      event.preventDefault();
      event.stopPropagation();
      if ((event as KeyboardEvent).key === "Escape") {
        finish(steps.cancel);
      }
    },
  };
}

/** Adds the listeners to the window (keys in the capture phase, ahead of the shortcuts) and answers their removal. */
function listen(listeners: Listeners): StopDrag {
  const entries = Object.entries(listeners);
  for (const [type, listener] of entries) {
    window.addEventListener(type, listener, type === "keydown");
  }
  return () => {
    for (const [type, listener] of entries) {
      window.removeEventListener(type, listener, type === "keydown");
    }
  };
}
