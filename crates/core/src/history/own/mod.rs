//! The project's own layer once a draft is applied (REQ-009 §2a.7–2a.8, ADR-022 §4): its
//! fragments' settings in `.ctxm/own.toml`, each content byte for byte at
//! `own_layer_content_path(target)`. The lock marks the files it writes with `OWN_LAYER`; every
//! plan reads the layer back and flattens it on top of the templates, so it stays managed.
//!
//! ```toml
//! version = 1
//!
//! [[own]]
//! target = "CLAUDE.md"
//! merge_type = "markdown-merge"
//! render = false
//! ```

mod entry;
mod format;
mod listed;

pub(crate) use entry::OwnEntry;
pub(crate) use listed::{folded, listed_targets};

use std::collections::BTreeSet;

use super::error::HistoryError;
use super::layout::{own_layer_content_path, OWN_LAYER_PATH};
use super::plan::FileChange;
use super::port::ProjectFiles;
use crate::draft::OwnFragment;
use format::{parse_own_layer, render_own_layer};

/// The project's own layer, contents read; empty when it has none. Reading writes nothing.
pub fn read_own_layer(files: &dyn ProjectFiles) -> Result<Vec<OwnFragment>, HistoryError> {
    let Some(file) = files.read(OWN_LAYER_PATH)? else {
        return Ok(Vec::new());
    };
    let mut own = parse_own_layer(&file.bytes)?;
    for fragment in &mut own {
        fragment.content = read_content(files, &fragment.target)?;
    }
    Ok(own)
}

/// The changes that make `own` the project's own layer: `own.toml` (removed when `own` is empty),
/// each content, and the removal of contents the stored layer lists and `own` does not.
pub fn compose_own_layer(
    files: &dyn ProjectFiles,
    own: &[OwnFragment],
) -> Result<Vec<FileChange>, HistoryError> {
    let mut changes = vec![layer_change(own)?];
    changes.extend(own.iter().map(content_write));
    let kept: BTreeSet<String> = own
        .iter()
        .map(|fragment| folded(&fragment.target))
        .collect();
    let dropped = listed_targets(files, OWN_LAYER_PATH)?.into_iter();
    let dropped = dropped.filter(|target| !kept.contains(&folded(target)));
    changes.extend(dropped.map(|target| FileChange::remove(&own_layer_content_path(&target))));
    Ok(changes)
}

fn layer_change(own: &[OwnFragment]) -> Result<FileChange, HistoryError> {
    if own.is_empty() {
        return Ok(FileChange::remove(OWN_LAYER_PATH));
    }
    let text = render_own_layer(own)?;
    Ok(FileChange::write(OWN_LAYER_PATH, text.into_bytes(), false))
}

fn content_write(fragment: &OwnFragment) -> FileChange {
    let path = own_layer_content_path(&fragment.target);
    FileChange::write(&path, fragment.content.clone(), false)
}

/// A content `own.toml` lists but `.ctxm/` lacks is a broken history, never an empty fragment.
fn read_content(files: &dyn ProjectFiles, target: &str) -> Result<Vec<u8>, HistoryError> {
    match files.read(&own_layer_content_path(target))? {
        Some(content) => Ok(content.bytes),
        None => Err(HistoryError::MissingCopy {
            copy: "own",
            path: target.to_string(),
        }),
    }
}
