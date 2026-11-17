---
covers: [web/src/lib/network/LibraryNetwork.svelte, web/src/lib/network/NetworkBox.svelte, web/src/lib/network/dragging.ts, web/tests/network-view.test.ts]
reviewed: 2026-11-17
---
# The Library network: gotchas

What building the Library's network (`network.md`) ran into: pointer capture, dimming, hidden lines and the checks.

- Pointer capture on the box sent the click to the `foreignObject`, not the button, so a mouse click never opened:
  moves and releases are followed on the window instead.
- A dimmed box keeps its background and dims its content and border: lines pass behind boxes here and must not show
  through, as they did with the graph's `opacity` on the whole box. A `:global(*)` reaches the `Badge` inside,
  which carries another component's scoped class.
- Lines may pass behind other boxes, and a "forked" label can be hidden that way; labels stay under the boxes so
  they never cover a name. Dragging the box aside shows them.
- The click that ends a drag is not an open; a keyboard's click (`detail` 0) always is, so Enter never meets a stale
  drag.
- The component test picks the motion setting by stubbing `window.matchMedia` with `vi.spyOn`; the animated case
  waits the 1.5 s out with `vi.waitFor`.
- Chrome check (TSK-146): a throwaway page mounting the component on the Vite dev server with hand-made templates,
  driven through the DevTools protocol (`Emulation.setEmulatedMedia` for `prefers-reduced-motion`,
  `Input.dispatchMouseEvent` for a drag); see `../checks/browser-drivers-0-6.md` for the short `TMPDIR`. It found
  the same positions on reload and after the animation, no sideways page scroll at 400 px in either theme, a drag
  moving every box without opening, and Tab, Enter and a click opening.
