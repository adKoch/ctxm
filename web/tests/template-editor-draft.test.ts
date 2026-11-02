// What a draft sends (ADR-019 §1): a file is written back only when the page may and the user changed it; anything
// else is kept where and as it is stored.

import { describe, expect, it } from "vitest";
import type { EditableFile, EditableTemplate } from "../src/lib/api/types.ts";
import { type DraftFile, draftOf, newFile, requestOf } from "../src/lib/template-editor/draft.ts";
import { label } from "../stub/contract.ts";

function stored(change: Partial<EditableFile>): EditableFile {
  const placement = { fragment: label("t/a.md"), ownPath: label("a.md"), target: label("a.md"), mergeType: null };
  const content = { encoding: "utf-8" as const, text: "text" };
  return {
    ...placement,
    render: false,
    marks: [],
    kind: "file",
    executable: false,
    withheld: false,
    content,
    ...change,
  };
}

function template(file: EditableFile): EditableTemplate {
  return { name: label("t"), commit: "c0", description: null, variables: [], entries: [file] };
}

/** The kind of entry sent for `file` after `edit`. */
function sentKind(file: EditableFile, edit: (draft: DraftFile) => void): string | undefined {
  const draft = draftOf(template(file));
  edit(draft.entries[0] as DraftFile);
  return requestOf(draft).entries[0]?.kind;
}

describe("a stored file in the draft", () => {
  it("is kept while it is as read, and written once its content or path changes", () => {
    expect(sentKind(stored({}), () => undefined)).toBe("kept");
    expect(sentKind(stored({}), (file) => (file.text = "new"))).toBe("written");
    expect(sentKind(stored({}), (file) => (file.path = "b.md"))).toBe("written");
  });

  it("is kept whatever changes when its content cannot be written here", () => {
    const binary = { encoding: "base64" as const, text: "AA==" };
    for (const file of [stored({ withheld: true, content: null }), stored({ content: binary })]) {
      expect(sentKind(file, (draft) => (draft.text = "new"))).toBe("kept");
    }
  });

  it("is written into the template's folder once changed when it is kept outside it (ADR-019 §1)", () => {
    const outside = stored({ fragment: label("team/a.md"), ownPath: null });
    expect(sentKind(outside, () => undefined)).toBe("kept");
    const draft = draftOf(template(outside));
    (draft.entries[0] as DraftFile).text = "new";

    expect(requestOf(draft).entries[0]).toMatchObject({ kind: "written", path: "a.md", content: { text: "new" } });
  });

  it("sends a new file at its target's path when it is given none", () => {
    const draft = draftOf({ ...template(stored({})), entries: [] });
    draft.entries.push({ ...newFile(), target: "a.md", path: " " });

    expect(requestOf(draft).entries[0]).toMatchObject({ kind: "written", path: "a.md", target: "a.md" });
  });
});
