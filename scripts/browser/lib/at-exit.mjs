// What the check started is stopped when it ends, however it ends: by itself, by an error, or by a signal that
// check.mjs turns into an exit. Each port hands its stop here; nothing is ever stopped by name.

const stops = new Set();
process.once("exit", () => {
  for (const stop of stops) stop();
});

/**
 * @param {() => void} stop synchronous, and safe to call when the thing has already ended
 * @returns {() => void} stops now and forgets the stop
 */
export function stoppedAtExit(stop) {
  stops.add(stop);
  return () => {
    stops.delete(stop);
    stop();
  };
}
