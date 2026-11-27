//! Code marks of a release's review (ADR-008 §2, `.claude/rules/network-security.md` 10): why a
//! file the release creates or modifies can run code where an apply lands it, from the same
//! `risks_of` an apply and `template add` use (`library/author/marks.rs`). The release is the
//! gate to projects, so its review marks what `template add` marked and what came in by hand.

use super::review::{review_since, ReleasedTemplate};
use super::template_files::{fragment_file_paths, read_file};
use super::{CodeMark, ReviewedFile, TemplateFile};
use crate::apply::risks_of;
use crate::library::handle::Library;
use crate::library::manifest::{FragmentItem, Item, Manifest};
use crate::library::releases::{Release, TemplateName};
use crate::library::{LibraryError, LibraryStore, StoreError};

/// One reason a fragment file can run code where one entry lands it.
struct Landed {
    entry: usize,
    file: String,
    mark: CodeMark,
}

/// The review since `since` (`review_since`), each file it creates or modifies marked over the
/// template as `released`.
pub(super) fn marked_review_since(
    library: Library<'_>,
    released: &ReleasedTemplate,
    since: Option<&Release>,
) -> Result<Vec<ReviewedFile>, LibraryError> {
    let review = review_since(library, released, since)?;
    let template = &released.name;
    let manifest = Manifest::parse(template.as_str(), &released.manifest)?;
    let landed = landed_marks(library.store, &manifest)?;
    let changed = changed_entries(template, &manifest, &review)?;
    let marked = |file: ReviewedFile| ReviewedFile {
        marks: marks_of(&file, &landed, &changed),
        ..file
    };
    Ok(review.into_iter().map(marked).collect())
}

fn landed_marks(store: &dyn LibraryStore, manifest: &Manifest) -> Result<Vec<Landed>, StoreError> {
    let mut landed = Vec::new();
    for (entry, item) in manifest.items.iter().enumerate() {
        if let Item::Fragment(fragment) = item {
            landed.extend(entry_marks(store, entry, fragment)?);
        }
    }
    Ok(landed)
}

/// A directory fragment lands as one file per file below it, each marked on its own target.
fn entry_marks(
    store: &dyn LibraryStore,
    entry: usize,
    fragment: &FragmentItem,
) -> Result<Vec<Landed>, StoreError> {
    let mut landed = Vec::new();
    for file in fragment_file_paths(store, &fragment.fragment)? {
        let Some(state) = read_file(store, &file)? else {
            continue;
        };
        let target = landing_target(fragment, &file);
        for risk in risks_of(&target, &state.bytes, state.executable) {
            let mark = CodeMark {
                target: target.clone(),
                risk,
            };
            let file = file.clone();
            landed.push(Landed { entry, file, mark });
        }
    }
    Ok(landed)
}

/// The fragment's target, and below it a directory fragment's file at its path in the folder.
fn landing_target(fragment: &FragmentItem, file: &str) -> String {
    let below = file.strip_prefix(&fragment.fragment).unwrap_or_default();
    format!("{}{below}", fragment.target)
}

/// The entries of `released` that the reviewed `template.toml` adds or changes: every one for a
/// template that had none, none when its `template.toml` is unchanged (not reviewed).
fn changed_entries(
    template: &TemplateName,
    released: &Manifest,
    review: &[ReviewedFile],
) -> Result<Vec<usize>, LibraryError> {
    let Some(manifest) = review
        .iter()
        .find(|file| file.file == TemplateFile::Manifest)
    else {
        return Ok(Vec::new());
    };
    let earlier = match &manifest.before {
        Some(state) => Manifest::parse(template.as_str(), &String::from_utf8_lossy(&state.bytes))?,
        None => return Ok((0..released.items.len()).collect()),
    };
    let entries = released.items.iter().enumerate();
    let changed = entries.filter(|(_, item)| !earlier.items.contains(item));
    Ok(changed.map(|(entry, _)| entry).collect())
}

/// A fragment file's marks wherever an entry lands it; the `template.toml`'s, wherever a changed
/// entry lands a file. A removed file lands nowhere.
fn marks_of(file: &ReviewedFile, landed: &[Landed], changed: &[usize]) -> Vec<CodeMark> {
    if file.after.is_none() {
        return Vec::new();
    }
    let lands = |landing: &&Landed| match &file.file {
        TemplateFile::Manifest => changed.contains(&landing.entry),
        TemplateFile::Fragment(path) => &landing.file == path,
    };
    let mut marks = Vec::new();
    for landing in landed.iter().filter(lands) {
        if !marks.contains(&landing.mark) {
            marks.push(landing.mark.clone());
        }
    }
    marks
}
