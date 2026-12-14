// Template Editor default fragment path guard for format-2 `{{ ... }}` targets (REQ-014): `authoredEntryOf` must not
// copy a target expression into the fragment path when the path field is left blank.

import { describe, expect, it } from "vitest";
import { emptyDraft, hasTemplateExpression, newFile, requestOf } from "../src/lib/template-editor/draft.ts";

describe("template editor default fragment path for template-expression targets", () => {
  // catches: `authoredEntryOf` auto-copying `{{ ... }}` target expressions into the default fragment path.
  it("leaves the fragment path empty when blank and target contains {{ or }}", () => {
    for (const target of ["{{ agent_file }}", "docs/{{ project.name }}-notes.md", "a{{b", "a}}b"]) {
      expect(hasTemplateExpression(target), target).toBe(true);
      const draft = emptyDraft("c0");
      draft.name = "agent";
      draft.entries.push({ ...newFile(), target, path: "  " });
      expect(requestOf(draft).entries[0]).toMatchObject({ kind: "written", path: "", target });
    }
  });

  // catches: the `{{ ... }}` guard discarding an explicit fragment path or breaking literal targets.
  it("keeps an explicit fragment path on a template target and still copies literal targets", () => {
    const draft = emptyDraft("c0");
    draft.name = "agent";
    draft.entries.push(
      { ...newFile(), target: "{{ agent_file }}", path: "agent.md" },
      { ...newFile(), target: "CLAUDE.md", path: "" },
    );
    expect(requestOf(draft).entries).toMatchObject([
      { kind: "written", path: "agent.md", target: "{{ agent_file }}" },
      { kind: "written", path: "CLAUDE.md", target: "CLAUDE.md" },
    ]);
  });
});
