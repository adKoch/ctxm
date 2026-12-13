//! Each target file with its fragments combined onto it, in template order (REQ-001 §1,
//! ADR-011). A target that does not exist yet gets its first fragment as it is.

use std::collections::HashMap;

use crate::handler::{Combination, Warning};
use crate::history::ProjectFile;
use crate::merge_type::MergeType;

use super::attribution::{carried, marked_alike, LineMark};
use super::error::ApplyError;
use super::format::{default_merge_type, handler_for};
use super::fragments::RenderedFragment;

/// One target file after the apply.
#[derive(Debug)]
pub(crate) struct Target {
    pub path: String,
    /// The file before the apply; `None` when the apply creates it.
    pub before: Option<ProjectFile>,
    pub content: Vec<u8>,
    /// The merge type of the first fragment that took effect. `None` when every fragment was
    /// skipped: ctxm then leaves the file alone and does not manage it.
    pub merge_type: Option<MergeType>,
    /// The file's own flag, or any fragment that took effect being executable: an apply never
    /// clears the bit of a user's script.
    pub executable: bool,
    pub warnings: Vec<Warning>,
    /// Where each line of `content` comes from, one mark per line.
    pub marks: Vec<LineMark>,
}

/// Gives the file a target's fragments are combined onto: for an apply the file on disk, for an
/// update the stored base of a managed file.
pub(crate) type ReadBefore<'a> = dyn Fn(&str) -> Result<Option<ProjectFile>, ApplyError> + 'a;

/// The targets of `fragments` in the order they first appear, each combined onto the file
/// `read_before` gives.
pub(crate) fn combine(
    read_before: &ReadBefore,
    fragments: &[RenderedFragment],
) -> Result<Vec<Target>, ApplyError> {
    group_by_target(fragments)
        .into_iter()
        .map(|group| combine_target(read_before, group))
        .collect()
}

/// A target path and its fragments in template order.
struct Group<'a> {
    path: &'a str,
    fragments: Vec<&'a RenderedFragment>,
}

fn group_by_target(fragments: &[RenderedFragment]) -> Vec<Group<'_>> {
    let mut groups: Vec<Group> = Vec::new();
    let mut index_of: HashMap<&str, usize> = HashMap::new();
    for fragment in fragments {
        let path = fragment.fragment.entry.target.as_str();
        let index = *index_of.entry(path).or_insert_with(|| {
            groups.push(Group {
                path,
                fragments: Vec::new(),
            });
            groups.len() - 1
        });
        groups[index].fragments.push(fragment);
    }
    groups
}

fn combine_target(read_before: &ReadBefore, group: Group) -> Result<Target, ApplyError> {
    let mut target = Target::new(group.path, read_before(group.path)?);
    for fragment in group.fragments {
        target.add(fragment)?;
    }
    Ok(target)
}

impl Target {
    fn new(path: &str, before: Option<ProjectFile>) -> Self {
        let content: Vec<u8> = before
            .as_ref()
            .map(|file| file.bytes.clone())
            .unwrap_or_default();
        Self {
            path: path.to_string(),
            marks: marked_alike(&content, &LineMark::Existing),
            content,
            executable: before.as_ref().is_some_and(|file| file.executable),
            before,
            merge_type: None,
            warnings: Vec::new(),
        }
    }

    fn add(&mut self, fragment: &RenderedFragment) -> Result<(), ApplyError> {
        if self.before.is_none() && self.merge_type.is_none() {
            self.check_supported(fragment)?;
            self.content = fragment.rendered.clone();
            self.marks = marked_alike(&self.content, &mark_of(fragment));
            self.take_effect(fragment);
            return Ok(());
        }
        self.combine_onto_content(fragment)
    }

    /// A new file takes the fragment as it is, but its merge type must still be one the target's
    /// handler offers (ADR-011), or the same template would be refused only where the file exists,
    /// and the lock would record a merge type no handler can merge. A template save asks the same
    /// handler method (`library::author`).
    fn check_supported(&self, fragment: &RenderedFragment) -> Result<(), ApplyError> {
        let Some(merge_type) = fragment.fragment.entry.merge_type else {
            return Ok(());
        };
        let handler = handler_for(&self.path, &[], &fragment.rendered);
        handler.check_merge_type(&self.path, &fragment.rendered, merge_type)?;
        Ok(())
    }

    /// A handler warns only when it left the content as it was (skipped or unreadable input), so
    /// a fragment without a warning took effect.
    fn combine_onto_content(&mut self, fragment: &RenderedFragment) -> Result<(), ApplyError> {
        let combination = Combination {
            target: &self.path,
            existing: &self.content,
            fragment: &fragment.rendered,
            merge_type: fragment.fragment.entry.merge_type,
        };
        let handler = handler_for(&self.path, &self.content, &fragment.rendered);
        let combined = handler.combine(&combination)?;
        if combined.warnings.is_empty() {
            self.mark_lines(fragment, &combined.content);
            self.take_effect(fragment);
        }
        self.content = combined.content;
        self.warnings.extend(combined.warnings);
        Ok(())
    }

    /// A `replace` makes the fragment the whole file, so every line is its own, even one the file
    /// had too; any other merge type keeps the marks of the lines it kept.
    fn mark_lines(&mut self, fragment: &RenderedFragment, combined: &[u8]) {
        let mark = mark_of(fragment);
        self.marks = match fragment.fragment.entry.merge_type {
            Some(MergeType::Replace) => marked_alike(combined, &mark),
            _ => carried((&self.content, &self.marks), combined, &mark),
        };
    }

    /// The content and its marks, kept for the file's marks after the target is merged three ways
    /// with the file on disk (`update::merge`).
    pub(crate) fn marked_lines(&self) -> MarkedLines {
        MarkedLines {
            content: self.content.clone(),
            marks: self.marks.clone(),
        }
    }

    fn take_effect(&mut self, fragment: &RenderedFragment) {
        self.executable |= fragment.fragment.executable;
        let merge_type = self.merge_type_of(fragment);
        self.merge_type.get_or_insert(merge_type);
    }

    /// The template's merge type, else the format's default, else `replace` for a file the
    /// fragment created (it became the whole file).
    fn merge_type_of(&self, fragment: &RenderedFragment) -> MergeType {
        fragment
            .fragment
            .entry
            .merge_type
            .or_else(|| default_merge_type(&self.path))
            .unwrap_or(MergeType::Replace)
    }
}

/// A target's content with one mark per line.
pub(crate) struct MarkedLines {
    content: Vec<u8>,
    marks: Vec<LineMark>,
}

impl MarkedLines {
    /// The marks of `merged`, the content merged with the file on disk: a line found in the
    /// content keeps its mark, any other line (the owner's, or a conflict marker) was already in
    /// the file (REQ-009 §2.4).
    pub(crate) fn after_merge(&self, merged: &[u8]) -> Vec<LineMark> {
        carried((&self.content, &self.marks), merged, &LineMark::Existing)
    }
}

/// The mark of the lines `fragment` adds: the emitting instance label (when presets are used),
/// the entry's source template (for plain templates), or `OWN_LAYER` for the own layer.
fn mark_of(fragment: &RenderedFragment) -> LineMark {
    LineMark::Layer(fragment.mark.clone())
}
