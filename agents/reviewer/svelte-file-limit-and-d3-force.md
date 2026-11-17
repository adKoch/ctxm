# Svelte file limit, d3-force review (TSK-146)

- The 200-line limit of clean-code rule 11 counts a `.svelte` file whole, its `<style>` included; going over needs
  an exception comment with its reason (precedent: proposed/app-svelte-file-size.md).
- d3-force 3.0.0 seeds its own jitter (`src/simulation.js` uses `lcg.js`; `simulation.randomSource`) and places unpositioned
  nodes on a phyllotaxis spiral, so a fixed tick count gives the same layout on the same engine.
- `forceSimulation()` starts a d3-timer at once; a `.stop()` chained in the same call stops it before any tick.
- d3 packages' `scripts` are test/prepublish only; no install scripts (check with
  `grep '"\(pre\|post\)\?install"' web/node_modules/d3-*/package.json`).
