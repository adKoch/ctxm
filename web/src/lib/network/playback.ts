// The network's opening animation (REQ-008 §2a.5): the recorded frames of the settling, shown in a fixed time. It
// only replays where the layout went, so it ends on the same picture as showing the settled one at once, which is
// what users who ask for less motion get.

import type { Positions } from "./layout";

const DURATION_MS = 1500;

export interface Playback {
  stop(): void;
}

/** Whether the user asked the system for less motion. */
export function prefersReducedMotion(): boolean {
  return window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
}

/** Shows `frames` one after another over the animation's time, ending on the last. */
export function play(frames: readonly Positions[], show: (positions: Positions) => void): Playback {
  let started: number | undefined;
  let request = 0;
  const step = (now: number) => {
    started ??= now;
    const index = Math.min(Math.floor(((now - started) / DURATION_MS) * frames.length), frames.length - 1);
    const frame = frames[index];
    if (frame !== undefined) {
      show(frame);
    }
    if (index < frames.length - 1) {
      request = requestAnimationFrame(step);
    }
  };
  request = requestAnimationFrame(step);
  return { stop: () => cancelAnimationFrame(request) };
}
