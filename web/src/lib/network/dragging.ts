// A press on a network box: a small movement is still a click that opens the template, a larger one is a drag that
// moves it (`motion.ts`) and does not open it.

import type { Point } from "../graph/geometry";
import type { NetworkMotion } from "./motion";

/** How far a pointer moves before a press becomes a drag. */
const DRAG_THRESHOLD = 4;

export interface Press {
  key: string;
  motion: NetworkMotion;
  /** Where the pointer went down, in page pixels. */
  pointer: Point;
  /** The box's centre then. */
  centre: Point;
}

export class BoxDrag {
  #press: Press | null = null;
  #moving = false;
  #lastPressDragged = false;

  press(press: Press): void {
    this.#press = press;
    this.#moving = false;
    this.#lastPressDragged = false;
  }

  /** Moves the pressed box with the pointer, once it has gone further than a click's jitter. */
  move(pointer: Point): void {
    const press = this.#press;
    if (press === null) {
      return;
    }
    const shift = { x: pointer.x - press.pointer.x, y: pointer.y - press.pointer.y };
    if (!this.#moving && Math.hypot(shift.x, shift.y) < DRAG_THRESHOLD) {
      return;
    }
    if (!this.#moving) {
      this.#moving = true;
      press.motion.grab(press.key);
    }
    press.motion.drag(press.key, { x: press.centre.x + shift.x, y: press.centre.y + shift.y });
  }

  release(): void {
    if (this.#moving) {
      this.#press?.motion.drop();
    }
    this.#lastPressDragged = this.#moving;
    this.#press = null;
    this.#moving = false;
  }

  /** Whether a click opens its template: not the click that ends a drag. A keyboard's click (`detail` 0) always does. */
  opens(click: MouseEvent): boolean {
    return click.detail === 0 || !this.#lastPressDragged;
  }
}
