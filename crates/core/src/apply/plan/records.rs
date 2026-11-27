//! What an apply records: the history after it and the files the write stores (ADR-008).

use std::collections::BTreeMap;

use crate::history::{AppliedFile, AppliedTemplate, BaseCopy, History, ManagedFile, TemplatePin};

use super::super::targets::Target;
use super::super::ApplyRequest;

pub(super) fn history_of(
    request: &ApplyRequest,
    values: BTreeMap<String, String>,
    targets: &[Target],
) -> History {
    let template = AppliedTemplate {
        name: request.template.to_string(),
        source: request.source.to_string(),
        pin: TemplatePin::Commit(request.commit.to_string()),
    };
    let files = targets
        .iter()
        .filter_map(|target| managed_file(&[request.template.to_string()], target))
        .collect();
    History {
        templates: vec![template],
        values,
        // The first template of a project: there is no own layer yet to keep defaults for.
        defaults: BTreeMap::new(),
        files,
        folders: Vec::new(),
    }
    .sorted()
}

/// The history's record of `target`, which `templates` write; `None` for a skipped target.
pub(crate) fn managed_file(templates: &[String], target: &Target) -> Option<ManagedFile> {
    Some(ManagedFile {
        path: target.path.clone(),
        templates: templates.to_vec(),
        merge_type: target.merge_type?,
        executable: target.executable,
        has_base: target.before.is_some(),
        base_executable: target.before.as_ref().map(|file| file.executable),
        conflicted: false,
    })
}

pub(super) fn applied_files(targets: &[Target]) -> Vec<AppliedFile> {
    let managed = targets.iter().filter(|target| target.merge_type.is_some());
    managed.map(applied_file).collect()
}

/// An apply's output has no local edits yet, so what goes on disk is the rendered copy too.
pub(crate) fn applied_file(target: &Target) -> AppliedFile {
    AppliedFile {
        path: target.path.clone(),
        merged: target.content.clone(),
        base: match &target.before {
            Some(file) => BaseCopy::Store(file.bytes.clone()),
            None => BaseCopy::None,
        },
        rendered: target.content.clone(),
    }
}
