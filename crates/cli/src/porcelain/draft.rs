//! The records of `ctxm draft` (TSK-161): the draft's setup after each edit, its preview file by
//! file, and one file's lines with where each comes from; and the review of applying it (TSK-170).
//! It also holds the human wording of a file left behind (`KEPT_UNMANAGED`), which `unapply
//! --template` reads too.

use ctxm_core::draft::{Draft, DraftPlan, DraftPreview, OwnFragment, PreviewFile};
use ctxm_core::history::{History, TemplatePin};
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};

use super::plan::update_files;
use super::plan_clashes;
use super::record;

/// `draft-template <name>` per template in the draft's order, then `draft-own <target>
/// <merge-type|default> <rendered|plain>` per file of the project's own, in the order added, then
/// `draft-value <name> <value>` per value, by name, then `draft-pin` per pinned template, by name.
pub fn draft_setup(draft: &Draft) -> Vec<String> {
    let mut lines: Vec<String> = draft
        .instances
        .iter()
        .map(|instance| record("draft-template", &[&instance.label()]))
        .collect();
    lines.extend(draft.own.iter().map(own));
    lines.extend(draft.values.iter().map(value));
    for instance in &draft.instances {
        let label = instance.label();
        lines.extend(
            instance
                .values
                .iter()
                .map(|(name, val)| record("draft-value", &[name, val, &label])),
        );
    }
    let mut pinned: Vec<(String, &TemplatePin)> = draft
        .instances
        .iter()
        .filter_map(|instance| Some((instance.label(), instance.pin.as_ref()?)))
        .collect();
    pinned.sort_by(|a, b| a.0.cmp(&b.0));
    lines.extend(pinned.into_iter().map(|(name, p)| pin((&name, p))));
    lines
}

/// `draft-pin <name> version <version> <commit>` or `draft-pin <name> commit  <commit>` (the version
/// field empty): the pin the draft holds for a template it lists.
fn pin((name, pin): (&String, &TemplatePin)) -> String {
    let (kind, version) = match pin.version() {
        Some(version) => ("version", version.to_string()),
        None => ("commit", String::new()),
    };
    record("draft-pin", &[name, kind, &version, pin.commit()])
}

/// `draft-value <name> <value>`: a value the draft holds for a variable.
fn value((name, value): (&String, &String)) -> String {
    record("draft-value", &[name, value])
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
/// draft's setup, as `draft show` prints them, the `clash` records, then an update's records file
/// by file, then a `no-longer-managed` record per file kept as it is that the lock no longer
/// names.
pub fn draft_apply_plan(plan: &DraftPlan, draft: &Draft) -> Vec<String> {
    let whole = plan.plan();
    let fields = [&plan.draft_commit, &plan.commit, whole.id()];
    let mut lines = vec![record("draft", &fields)];
    lines.extend(draft_setup(draft));
    lines.extend(plan_clashes(whole.clashes()));
    lines.extend(update_files(whole));
    lines.extend(no_longer_managed_files(whole));
    lines
}

fn no_longer_managed_files(plan: &UpdatePlan) -> impl Iterator<Item = String> + '_ {
    let history = plan.history();
    let files = plan.files().iter();
    let left = files.filter(|file| kept_unmanaged_after(file, history));
    left.map(|file| no_longer_managed(&file.path))
}

/// `draft-file <path> <change> <conflicted|clean> [<source>]...`: one file applying the draft
/// would write, with the sources of its lines in the order they first occur (a template's name,
/// `.` for the project's own); then `no-longer-managed <path>` when it is kept as it is and the
/// lock no longer names it (`PreviewFile::managed`).
pub fn draft_file(file: &PreviewFile, sources: &[&str]) -> Vec<String> {
    let updated = &file.file;
    let state = if updated.conflicted {
        "conflicted"
    } else {
        "clean"
    };
    let mut fields = vec![updated.path.as_str(), updated.change.name(), state];
    fields.extend(sources);
    let mut lines = vec![record("draft-file", &fields)];
    let left = kept_unmanaged(updated, file.managed);
    lines.extend(left.then(|| no_longer_managed(&updated.path)));
    lines
}

/// `no-longer-managed <path>`: a file a dropped template or own part leaves behind, kept as it
/// is (TSK-171).
fn no_longer_managed(path: &str) -> String {
    record("no-longer-managed", &[path])
}

/// What a plan says of a file it keeps as it is that the lock no longer names after it: one a
/// dropped template or own part leaves behind (TSK-171, `dropped-files.md`). The one wording
/// `draft show`, the apply review and `unapply --template` use.
pub const KEPT_UNMANAGED: &str = "kept as it is; no longer managed";

/// Whether a planned file is kept as it is and not managed after the plan (`managed`: the
/// history after it names the file). The one test behind `KEPT_UNMANAGED` and `no-longer-managed`.
pub fn kept_unmanaged(file: &UpdatedFile, managed: bool) -> bool {
    file.change == UpdateChange::Keep && !managed
}

/// `kept_unmanaged` asked of the history after the plan: the one way to tell whether it names
/// the file.
pub fn kept_unmanaged_after(file: &UpdatedFile, after: &History) -> bool {
    kept_unmanaged(file, after.file(&file.path).is_some())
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
