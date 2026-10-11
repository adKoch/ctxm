//! The `section-merge` strategy (ADR-003, ADR-006): a fragment's sections go into the matching
//! heading of the file instead of duplicating it.
//!
//! The merge only plans edits (insert here, replace there) against the untouched file text, so
//! everything it does not touch stays byte-identical.

use super::edits::{EditPlan, Rank};
use super::lines::{content_end, strip_front_matter, trim_blank_lines};
use super::outline::{Outline, Section};

/// A fragment section whose first line after the heading is this comment replaces the file's
/// section (heading kept) instead of adding to it. The comment itself is not written.
pub const REPLACE_MARKER: &str = "<!-- ctxm:replace -->";

pub(super) fn section_merge(existing: &str, fragment: &str) -> String {
    let mut merger = Merger::new(existing, fragment);
    merger.merge_children(None, None);
    merger.add_preamble();
    merger.plan.apply()
}

struct Merger<'a> {
    file: Outline<'a>,
    fragment: Outline<'a>,
    /// File sections already matched or replaced; a section takes part once.
    used: Vec<bool>,
    plan: EditPlan<'a>,
}

impl<'a> Merger<'a> {
    fn new(existing: &'a str, fragment: &'a str) -> Self {
        let file = Outline::parse(existing);
        Self {
            used: vec![false; file.sections().len()],
            file,
            fragment: Outline::parse(fragment),
            plan: EditPlan::new(existing),
        }
    }

    fn merge_children(&mut self, file_scope: Option<usize>, fragment_scope: Option<usize>) {
        for child in self.fragment.children(fragment_scope) {
            match self.find_match(file_scope, child) {
                Some(matched) => self.merge_matched(matched, child),
                None => self.add_new(file_scope, child),
            }
        }
    }

    fn find_match(&self, scope: Option<usize>, child: usize) -> Option<usize> {
        let wanted = &self.fragment.sections()[child];
        let (low, high) = self.scope_range(scope);
        let sections = self.file.sections().iter().enumerate();
        sections
            .filter(|(index, _)| !self.used[*index])
            .find(|(_, section)| {
                (low..high).contains(&section.start)
                    && section.level == wanted.level
                    && section.title == wanted.title
            })
            .map(|(index, _)| index)
    }

    fn scope_range(&self, scope: Option<usize>) -> (usize, usize) {
        match scope {
            None => (0, self.file.text().len()),
            Some(index) => {
                let section = &self.file.sections()[index];
                (section.body_start, section.end)
            }
        }
    }

    fn merge_matched(&mut self, matched: usize, child: usize) {
        if self.is_replace(child) {
            self.replace(matched, child);
            return;
        }
        self.used[matched] = true;
        self.append_body(matched, child);
        self.merge_children(Some(matched), Some(child));
    }

    fn is_replace(&self, child: usize) -> bool {
        let first = trim_blank_lines(self.body_of(child)).lines().next();
        first.map(str::trim) == Some(REPLACE_MARKER)
    }

    fn body_of(&self, child: usize) -> &'a str {
        let section = &self.fragment.sections()[child];
        &self.fragment.text()[section.body_start..section.own_end]
    }

    fn append_body(&mut self, matched: usize, child: usize) {
        let block = trim_blank_lines(self.body_of(child));
        let section = &self.file.sections()[matched];
        let at = content_end(self.file.text(), section.start, section.own_end);
        self.plan.insert_joining_lists(at, Rank::Matched, block);
    }

    fn add_preamble(&mut self) {
        let block = trim_blank_lines(strip_front_matter(self.fragment.preamble()));
        let at = self.scope_content_end(None);
        self.plan.insert_joining_lists(at, Rank::Preamble, block);
    }

    fn add_new(&mut self, scope: Option<usize>, child: usize) {
        let section = &self.fragment.sections()[child];
        let text = self.fragment.text();
        let block = &text[section.start..content_end(text, section.start, section.end)];
        let at = self.scope_content_end(scope);
        let (heading, body) = block.split_at(section.body_start - section.start);
        let written = format!("{heading}{}", without_leading_marker(body));
        self.plan.insert_set_apart(at, Rank::Added, &written);
    }

    fn scope_content_end(&self, scope: Option<usize>) -> usize {
        let (from, to) = match scope {
            None => (0, self.file.text().len()),
            Some(index) => {
                let section = &self.file.sections()[index];
                (section.start, section.end)
            }
        };
        content_end(self.file.text(), from, to)
    }

    fn replace(&mut self, matched: usize, child: usize) {
        let ours = self.file.sections()[matched].clone();
        let theirs = &self.fragment.sections()[child];
        let text = self.fragment.text();
        let body = &text[theirs.body_start..content_end(text, theirs.start, theirs.end)];
        let end = content_end(self.file.text(), ours.start, ours.end);
        self.mark_used(&ours);
        self.plan
            .replace(ours.body_start, end, &without_leading_marker(body));
    }

    fn mark_used(&mut self, replaced: &Section) {
        let sections = self.file.sections().iter().enumerate();
        for (index, section) in sections {
            if section.start >= replaced.start && section.start < replaced.end {
                self.used[index] = true;
            }
        }
    }
}

/// The body without its replace marker: the first non-blank line, when it is the marker.
fn without_leading_marker(body: &str) -> String {
    let mut seen_content = false;
    let kept = body.split_inclusive('\n').filter(|line| {
        let is_marker = !seen_content && line.trim() == REPLACE_MARKER;
        seen_content |= !line.trim().is_empty();
        !is_marker
    });
    kept.collect()
}
