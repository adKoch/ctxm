//! The clash warning as people and scripts read it, wherever a command prints it: `ctxm status`
//! and the reviews of a plan (REQ-010 d). One `warning:` headline per pair of pins with its
//! entries indented, or the `clash` record. A plan whose clashes could not be read says so in one
//! `note:` and prints no group, so "not read" never looks like "no clash". That note's words
//! (`left_out_note`) are also `status`'s for version facts it could not read, so both read alike.

use std::path::Path;

use ctxm_core::library::{escaped, ClashGroup, PlanClashes};

use crate::error::{note_reason, shown};
use crate::output::Output;

/// The group's headline, then each entry the two pins share, indented.
pub fn group_lines(group: &ClashGroup) -> Vec<String> {
    let mut lines = vec![format!("warning: {}", group.headline())];
    for entry in &group.entries {
        let (fragment, target) = (escaped(&entry.fragment), escaped(&entry.target));
        lines.push(format!("    `{fragment}` to `{target}`"));
    }
    lines
}

/// The lines a plan's review shows for its clashes: none where there are none or they were not
/// read (`note_unread` says so).
pub fn lines(clashes: &PlanClashes) -> Vec<String> {
    match clashes {
        PlanClashes::Read(groups) => groups.iter().flat_map(group_lines).collect(),
        PlanClashes::Unread(_) => Vec::new(),
    }
}

/// Says on stderr that the clashes could not be read; the plan, the question and the exit code
/// are as they would be.
pub fn note_unread(clashes: &PlanClashes, output: &Output) {
    if let Some(note) = unread_note(clashes, None) {
        output.note(&note);
    }
}

/// `note: version clashes left out: <why>` when the clashes could not be read. `project` is named
/// in `update --all`, where the heading naming it is on stdout, so stderr alone could not tell
/// whose clashes were left out.
pub fn unread_note(clashes: &PlanClashes, project: Option<&str>) -> Option<String> {
    let PlanClashes::Unread(error) = clashes else {
        return None;
    };
    let place = project.map(|project| shown(Path::new(project)));
    Some(left_out_note(
        "version clashes",
        place.as_deref(),
        &error.to_string(),
    ))
}

/// `note: <what> left out: <why>`, or `note: <what> left out in project <place>: <why>`; the reason
/// is put on one line and cut.
pub fn left_out_note(what: &str, project: Option<&str>, reason: &str) -> String {
    let reason = note_reason(reason);
    match project {
        Some(project) => format!("note: {what} left out in project {project}: {reason}"),
        None => format!("note: {what} left out: {reason}"),
    }
}

#[cfg(test)]
mod tests;
