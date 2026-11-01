// A pointer drag that follows the pointer over the whole window until it is let go, cancelled, or Escape is pressed.

/** What a drag does as the pointer moves, when it is dropped, and when it is cancelled. */
export interface DragSteps {
  move: (pointerY: number) => void;
  drop: () => void;
  cancel: () => void;
}

/**
 * Follows a drag that started with a pointer press. Every key pressed meanwhile belongs to the drag: its default is
 * prevented, so no shortcut fires while dragging (REQ-002 §2.3), and Escape cancels it.
 */
export function followDrag(steps: DragSteps): void {
  const moved = (event: PointerEvent) => steps.move(event.clientY);
  const released = () => finish(steps.drop);
  const cancelled = () => finish(steps.cancel);
  const pressed = (event: KeyboardEvent) => {
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      finish(steps.cancel);
    }
  };
  function finish(then: () => void) {
    window.removeEventListener("pointermove", moved);
    window.removeEventListener("pointerup", released);
    window.removeEventListener("pointercancel", cancelled);
    window.removeEventListener("keydown", pressed, true);
    then();
  }
  window.addEventListener("pointermove", moved);
  window.addEventListener("pointerup", released);
  window.addEventListener("pointercancel", cancelled);
  window.addEventListener("keydown", pressed, true);
}
