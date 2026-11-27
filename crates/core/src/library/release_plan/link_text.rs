//! Writing a link's version into the text of a `template.toml`, keeping every other byte, as a
//! description is written in place (`manifest/description.rs`).

use std::cmp::Reverse;
use std::ops::Range;

use toml_edit::{ImDocument, Item as TomlItem, Value};

use super::ReleasePlanError;
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::TemplateName;
use crate::library::version::TemplateReference;

/// A link without a version, by its entry's place among all entries (from 0), and the latest
/// version of the template it names, which the released text links instead.
pub(super) struct PinnedLink {
    pub entry: usize,
    pub latest: TemplateReference,
}

/// The text with each pinned link's value replaced by its latest version as a TOML string, in
/// an `[[entry]]` table or in an inline table of an `entry = [...]` array. Refused when a value
/// cannot be found, or the text does not read back as the same template with only those links
/// changed.
pub(super) fn write_links(
    template: &TemplateName,
    written: &str,
    pinned: &[PinnedLink],
) -> Result<String, ReleasePlanError> {
    if pinned.is_empty() {
        return Ok(written.to_string());
    }
    let spans = link_spans(written, pinned).ok_or_else(|| unwritable(template))?;
    let edited = splice(written, spans);
    let expected = with_links(Manifest::parse(template.as_str(), written)?, pinned);
    match Manifest::parse(template.as_str(), &edited) {
        Ok(manifest) if manifest == expected => Ok(edited),
        _ => Err(unwritable(template)),
    }
}

/// Where each pinned link's value is written, with the text that replaces it.
fn link_spans(written: &str, pinned: &[PinnedLink]) -> Option<Vec<(Range<usize>, String)>> {
    let document = ImDocument::parse(written).ok()?;
    let entries = document.get("entry")?;
    let span_of = |link: &PinnedLink| {
        let span = link_span(entries, link.entry)?;
        Some((span, toml_string(&link.latest.to_string())))
    };
    pinned.iter().map(span_of).collect()
}

/// Where the `link` value of the entry at `entry` is written: in its `[[entry]]` table, or in
/// its inline table of an `entry = [...]` array. Decor around the value is not in the span.
fn link_span(entries: &TomlItem, entry: usize) -> Option<Range<usize>> {
    match entries {
        TomlItem::ArrayOfTables(tables) => tables.get(entry)?.get("link")?.span(),
        TomlItem::Value(Value::Array(inline)) => {
            inline.get(entry)?.as_inline_table()?.get("link")?.span()
        }
        _ => None,
    }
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

/// The manifest with each pinned link at its latest version. The pinned entries were read from
/// the same text, so each is one of its entries.
fn with_links(mut manifest: Manifest, pinned: &[PinnedLink]) -> Manifest {
    for link in pinned {
        let item = manifest.items.get_mut(link.entry);
        *item.expect("a pinned entry is read from the same text") =
            Item::Link(link.latest.to_string());
    }
    manifest
}

/// A name written as a TOML string, as `compose_link` writes one, so no name adds a key.
fn toml_string(text: &str) -> String {
    Value::from(text).to_string()
}

fn unwritable(template: &TemplateName) -> ReleasePlanError {
    ReleasePlanError::LinksUnwritable {
        template: template.to_string(),
    }
}

#[cfg(test)]
mod tests;
