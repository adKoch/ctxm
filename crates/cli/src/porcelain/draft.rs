//! The records of `ctxm draft` (TSK-161): the draft's setup after each edit, its preview file by
//! file, and one file's lines with where each comes from; and the review of applying it (TSK-170).

use ctxm_core::draft::{Draft, DraftPlan, DraftPreview, OwnFragment, PreviewFile};

use super::plan::update_files;
use super::record;

/// `draft-template <name>` per template in the draft's order, then `draft-own <target>
/// <merge-type|default> <rendered|plain>` per file of the project's own, in the order added.
pub fn draft_setup(draft: &Draft) -> Vec<String> {
    let templates = draft.templates.iter();
    let mut lines: Vec<String> = templates
        .map(|name| record("draft-template", &[name]))
        .collect();
    lines.extend(draft.own.iter().map(own));
    lines
}

fn own(fragment: &OwnFragment) -> String {
    let merge_type = fragment.merge_type.map_or("default", |kind| kind.name());
    let rendering = if fragment.render { "rendered" } else { "plain" };
    record("draft-own", &[&fragment.target, merge_type, rendering])
}

/// `draft <commit made at> <commit planned at> <plan identifier>`: the commits differ when the
/// library changed since the draft was made (REQ-009 §2a.2).
pub fn draft_preview(preview: &DraftPreview) -> String {
    let fields = [&preview.draft_commit, &preview.commit, &preview.id];
    record("draft", &fields.map(String::as_str))
}

/// The review of applying the draft (`apply` with no template): the `draft` record and the
/// draft's setup, as `draft show` prints them, then an update's records file by file.
pub fn draft_apply_plan(plan: &DraftPlan, draft: &Draft) -> Vec<String> {
    let fields = [&plan.draft_commit, &plan.commit, plan.plan().id()];
    let mut lines = vec![record("draft", &fields)];
    lines.extend(draft_setup(draft));
    lines.extend(update_files(plan.plan()));
    lines
}

/// `draft-file <path> <change> <conflicted|clean> [<source>]...`: one file applying the draft
/// would write, with the sources of its lines in the order they first occur (a template's name,
/// `.` for the project's own).
pub fn draft_file(file: &PreviewFile, sources: &[&str]) -> String {
    let updated = &file.file;
    let state = if updated.conflicted {
        "conflicted"
    } else {
        "clean"
    };
    let mut fields = vec![updated.path.as_str(), updated.change.name(), state];
    fields.extend(sources);
    record("draft-file", &fields)
}

/// One line of a previewed file.
pub struct DraftLine<'a> {
    pub path: &'a str,
    pub number: usize,
    /// A template's name, `.` for the project's own, empty for a line already in the file.
    pub source: &'a str,
    pub text: &'a str,
}

/// `draft-line <path> <number> <source> <text>`.
pub fn draft_line(line: &DraftLine) -> String {
    let number = line.number.to_string();
    record("draft-line", &[line.path, &number, line.source, line.text])
}

/// `draft-out <folder> <files written>`: `draft show --out` wrote the result there.
pub fn draft_out(folder: &str, files: usize) -> String {
    record("draft-out", &[folder, &files.to_string()])
}

/// `draft-dropped`: the draft is gone from `.ctxm/`.
pub fn draft_dropped() -> String {
    record("draft-dropped", &[])
}
