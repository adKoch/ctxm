//! Writing a link's version into the text of a `template.toml`, keeping every other byte, as a
//! description is written in place (`manifest/description.rs`).

use std::cmp::Reverse;
use std::ops::Range;

use toml_edit::{ImDocument, Item as TomlItem};

use crate::library::manifest::{Item, Manifest};
use crate::library::releases::TemplateName;
use crate::library::version::TemplateReference;
use crate::library::LibraryError;

/// A link without a version, by its entry's place among all entries (from 0), and the latest
/// version of the template it names, which the released text links instead.
pub(super) struct PinnedLink {
    pub entry: usize,
    pub latest: TemplateReference,
}

/// The text with each pinned link's value replaced by its latest version as a TOML string.
/// Refused when a link is not a `link` key of an `[[entry]]` table, or the text does not read
/// back as the same template with only those links changed.
pub(super) fn write_links(
    template: &TemplateName,
    written: &str,
    pinned: &[PinnedLink],
) -> Result<String, LibraryError> {
    if pinned.is_empty() {
        return Ok(written.to_string());
    }
    let spans = link_spans(written, pinned).ok_or_else(|| unplaceable(template))?;
    let edited = splice(written, spans);
    let expected = with_links(Manifest::parse(template.as_str(), written)?, pinned);
    match Manifest::parse(template.as_str(), &edited) {
        Ok(manifest) if manifest == expected => Ok(edited),
        _ => Err(unplaceable(template)),
    }
}

/// Where each pinned link's value is written, with the text that replaces it.
fn link_spans(written: &str, pinned: &[PinnedLink]) -> Option<Vec<(Range<usize>, String)>> {
    let document = ImDocument::parse(written).ok()?;
    let TomlItem::ArrayOfTables(entries) = document.get("entry")? else {
        return None;
    };
    let span_of = |link: &PinnedLink| {
        let span = entries.get(link.entry)?.get("link")?.span()?;
        Some((span, toml_string(&link.latest.to_string())))
    };
    pinned.iter().map(span_of).collect()
}

/// Replaces the spans from the last to the first, so each range still points where it did.
fn splice(written: &str, mut spans: Vec<(Range<usize>, String)>) -> String {
    spans.sort_by_key(|(range, _)| Reverse(range.start));
    let mut text = written.to_string();
    for (range, value) in spans {
        text.replace_range(range, &value);
    }
    text
}

fn with_links(mut manifest: Manifest, pinned: &[PinnedLink]) -> Manifest {
    for link in pinned {
        manifest.items[link.entry] = Item::Link(link.latest.to_string());
    }
    manifest
}

/// A name written as a TOML string, as `compose_link` writes one, so no name adds a key.
fn toml_string(text: &str) -> String {
    toml_edit::Value::from(text).to_string()
}

fn unplaceable(template: &TemplateName) -> LibraryError {
    LibraryError::Unreadable {
        template: template.to_string(),
        message: "a link without a version cannot be written as its version in place; write \
                  each entry as an `[[entry]]` table"
            .to_string(),
    }
}
