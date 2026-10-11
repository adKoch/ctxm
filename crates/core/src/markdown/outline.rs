//! The heading outline of a Markdown document (ADR-006): where each section starts and ends.
//! `pulldown-cmark` finds the headings, so a `#` line inside a code fence is not one.

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// A heading and its content. Offsets are bytes into the document text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Section {
    pub level: usize,
    /// The heading text with inner whitespace collapsed; sections match by it.
    pub title: String,
    /// Start of the heading's first line.
    pub start: usize,
    /// First byte after the heading.
    pub body_start: usize,
    /// Start of the next heading of any level: the end of the section's own text.
    pub own_end: usize,
    /// Start of the next heading of the same or a higher level: the end with its subsections.
    pub end: usize,
}

pub(super) struct Outline<'a> {
    text: &'a str,
    sections: Vec<Section>,
}

impl<'a> Outline<'a> {
    pub fn parse(text: &'a str) -> Self {
        let headings = find_headings(text);
        let sections = (0..headings.len())
            .map(|index| close(&headings, index, text.len()))
            .collect();
        Self { text, sections }
    }

    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// The text before the first heading.
    pub fn preamble(&self) -> &'a str {
        let end = self.sections.first().map_or(self.text.len(), |s| s.start);
        &self.text[..end]
    }

    /// Indices of the direct subsections of `parent`, or of the top-level ones for `None`.
    pub fn children(&self, parent: Option<usize>) -> Vec<usize> {
        let limit = parent.map_or(self.text.len(), |index| self.sections[index].end);
        let mut children = Vec::new();
        let mut index = parent.map_or(0, |index| index + 1);
        while index < self.sections.len() && self.sections[index].start < limit {
            children.push(index);
            index = self.after_subtree(index);
        }
        children
    }

    fn after_subtree(&self, index: usize) -> usize {
        let end = self.sections[index].end;
        (index + 1..self.sections.len())
            .find(|&next| self.sections[next].start >= end)
            .unwrap_or(self.sections.len())
    }
}

struct Heading {
    level: usize,
    title: String,
    start: usize,
    body_start: usize,
}

fn close(headings: &[Heading], index: usize, text_len: usize) -> Section {
    let heading = &headings[index];
    let own_end = headings.get(index + 1).map_or(text_len, |next| next.start);
    let end = headings[index + 1..]
        .iter()
        .find(|next| next.level <= heading.level)
        .map_or(text_len, |next| next.start);
    Section {
        level: heading.level,
        title: heading
            .title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        start: heading.start,
        body_start: heading.body_start,
        own_end,
        end,
    }
}

fn find_headings(text: &str) -> Vec<Heading> {
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut collector = Collector::default();
    let skipped = text
        .strip_prefix('\u{feff}')
        .map_or(0, |_| '\u{feff}'.len_utf8());
    for (event, range) in Parser::new_ext(&text[skipped..], options).into_offset_iter() {
        collector.accept(text, event, range.start + skipped..range.end + skipped);
    }
    collector.headings
}

/// Collects the headings that are not inside a quote, list or footnote.
#[derive(Default)]
struct Collector {
    depth: usize,
    headings: Vec<Heading>,
    open: Option<Heading>,
}

impl Collector {
    fn accept(&mut self, text: &str, event: Event, range: Range<usize>) {
        match event {
            Event::Start(Tag::Heading { level, .. }) if self.depth == 0 => {
                self.open = Some(begin(text, level, &range));
            }
            Event::End(TagEnd::Heading(_)) => self.headings.extend(self.open.take()),
            Event::Start(tag) if is_container(&tag) => self.depth += 1,
            Event::End(tag) if is_container_end(&tag) => {
                self.depth = self.depth.saturating_sub(1);
            }
            Event::Text(words) | Event::Code(words) => self.add_title(&words),
            _ => {}
        }
    }

    fn add_title(&mut self, words: &str) {
        if let Some(heading) = &mut self.open {
            heading.title.push_str(words);
        }
    }
}

fn begin(text: &str, level: HeadingLevel, range: &Range<usize>) -> Heading {
    Heading {
        level: level as usize,
        title: String::new(),
        start: line_start(text, range.start),
        body_start: after_line(text, range.end),
    }
}

fn is_container(tag: &Tag) -> bool {
    matches!(
        tag,
        Tag::BlockQuote(_) | Tag::List(_) | Tag::Item | Tag::FootnoteDefinition(_)
    )
}

fn is_container_end(tag: &TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item | TagEnd::FootnoteDefinition
    )
}

fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |newline| newline + 1)
}

fn after_line(text: &str, offset: usize) -> usize {
    if offset >= text.len() || text[..offset].ends_with('\n') {
        return offset;
    }
    text[offset..]
        .find('\n')
        .map_or(text.len(), |newline| offset + newline + 1)
}
