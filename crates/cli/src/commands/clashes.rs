//! The clash warning as people and scripts read it, wherever a command prints it: `ctxm status`
//! and the reviews of a plan (REQ-010 d). One `warning:` headline per pair of pins with its
//! entries indented, or the `clash` record. A plan whose clashes could not be read says so in one
//! `note:` and prints no group, so "not read" never looks like "no clash".

use ctxm_core::library::{escaped, ClashGroup, PlanClashes};

use crate::error::one_line;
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
    if let PlanClashes::Unread(error) = clashes {
        let reason = one_line(&error.to_string());
        output.note(&format!("note: version clashes left out: {reason}"));
    }
}
