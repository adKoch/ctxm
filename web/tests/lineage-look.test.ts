// Only a forked source carries a pill (REQ-006 §2a.1, amendment 2): the section title says direct or indirect, and the
// pill's word says forked, so the kind is never told by colour alone. Its colour is a badge tone, whose text and
// background pairs `ui-contrast.test.ts` checks for WCAG AA in both themes.

import { expect, it } from "vitest";
import { KIND_PILLS } from "../src/lib/lineage/kinds.ts";
import { TONES } from "../src/lib/ui/status.ts";

it("gives direct and indirect ancestors no pill", () => {
  expect(KIND_PILLS.direct).toBeUndefined();
  expect(KIND_PILLS.indirect).toBeUndefined();
});

it("gives a forked source a pill that says forked, in the copy badge's tone", () => {
  expect(KIND_PILLS.forked).toEqual({ tone: "accent", word: "forked" });
  expect(TONES).toContain(KIND_PILLS.forked?.tone);
});
