//! Reading a draft through the port, and the write plans that store or remove it. Every path is
//! inside `.ctxm/`, and the port writes a plan all or nothing (ADR-004).

use std::collections::BTreeSet;

use serde::Deserialize;

use super::error::DraftError;
use super::format::{parse_draft, render_draft};
use super::model::{Draft, OwnFragment};
use crate::history::{own_fragment_path, FileChange, ProjectFiles, WritePlan, DRAFT_PATH};
use crate::library::check_relative;

/// The project's draft, or `None` when it has none. Reading writes nothing.
pub fn read_draft(files: &dyn ProjectFiles) -> Result<Option<Draft>, DraftError> {
    let Some(file) = files.read(DRAFT_PATH)? else {
        return Ok(None);
    };
    let text = String::from_utf8(file.bytes)
        .map_err(|_| DraftError::Unreadable("the file is not UTF-8 text".to_string()))?;
    let mut draft = parse_draft(&text)?;
    for fragment in &mut draft.own {
        fragment.content = read_content(files, &fragment.target)?;
    }
    Ok(Some(draft))
}

/// The plan that stores `draft` in place of the project's current one: `draft.toml`, each own
/// fragment's content, and the removal of contents the current draft has and this one does not.
pub fn compose_draft(files: &dyn ProjectFiles, draft: &Draft) -> Result<WritePlan, DraftError> {
    let text = render_draft(draft)?;
    let mut changes = vec![FileChange::write(DRAFT_PATH, text.into_bytes(), false)];
    changes.extend(draft.own.iter().map(content_write));
    let kept: BTreeSet<String> = draft.own.iter().map(|own| folded(&own.target)).collect();
    let dropped = stored_targets(files)?.into_iter();
    let dropped = dropped.filter(|target| !kept.contains(&folded(target)));
    changes.extend(dropped.map(|target| content_removal(&target)));
    Ok(WritePlan::new(changes)?)
}

/// The plan that removes the project's draft, contents included, and leaves the rest of
/// `.ctxm/` as it is. It works on a draft that no longer reads, so a broken draft can be dropped.
pub fn compose_draft_removal(files: &dyn ProjectFiles) -> Result<WritePlan, DraftError> {
    let mut changes = vec![FileChange::remove(DRAFT_PATH)];
    let stored = stored_targets(files)?;
    changes.extend(stored.iter().map(|target| content_removal(target)));
    Ok(WritePlan::new(changes)?)
}

fn read_content(files: &dyn ProjectFiles, target: &str) -> Result<Vec<u8>, DraftError> {
    match files.read(&own_fragment_path(target))? {
        Some(content) => Ok(content.bytes),
        None => Err(DraftError::MissingContent(target.to_string())),
    }
}

fn content_write(fragment: &OwnFragment) -> FileChange {
    let path = own_fragment_path(&fragment.target);
    FileChange::write(&path, fragment.content.clone(), false)
}

fn content_removal(target: &str) -> FileChange {
    FileChange::remove(&own_fragment_path(target))
}

/// The targets the stored `draft.toml` lists, read without its checks: a draft that does not
/// read must still be replaceable and removable. Only canonical targets are kept, each once with
/// case ignored, since no other could have been stored.
fn stored_targets(files: &dyn ProjectFiles) -> Result<Vec<String>, DraftError> {
    let Some(file) = files.read(DRAFT_PATH)? else {
        return Ok(Vec::new());
    };
    let text = String::from_utf8(file.bytes).unwrap_or_default();
    let listed: StoredTargets = toml::from_str(&text).unwrap_or_default();
    let mut seen = BTreeSet::new();
    let targets = listed.own.into_iter().map(|entry| entry.target);
    let storable = |target: &String| check_relative(target).is_ok() && seen.insert(folded(target));
    Ok(targets.filter(storable).collect())
}

/// Case ignored, as on macOS and Windows file systems, where these name one file.
fn folded(target: &str) -> String {
    target.to_lowercase()
}

#[derive(Deserialize, Default)]
struct StoredTargets {
    #[serde(default)]
    own: Vec<StoredTarget>,
}

#[derive(Deserialize)]
struct StoredTarget {
    target: String,
}
