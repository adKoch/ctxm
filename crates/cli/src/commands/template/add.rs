//! `ctxm template add <name> <file> --target … --merge-type … [--render] [--as <path>]`: the
//! template as stored, its entries kept as they are, plus one entry whose content is the named
//! file, written at `local/fragments/<name>/<path>` (ADR-019 §1).

use std::path::Path;

use ctxm_core::library::{
    escaped, plan_template_edit, AuthorPlan, AuthorRequest, AuthoredEntry, AuthoredFile,
    FragmentSource, Item, LibraryStore, Manifest, WrittenFragment,
};
use ctxm_library_git::GitLibrary;

use super::stored::{self, Added};
use super::{refused, store};
use crate::cli::TemplateAddArguments;
use crate::commands::open_library;
use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::exit::ExitStatus;
use crate::output::Output;

pub fn run(
    arguments: &TemplateAddArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let fragment = read_named_file(arguments)?;
    let executable = fragment.executable;
    let mut request = stored_request(&library, &arguments.template);
    let kept = kept_fragments(&request);
    request.entries.push(added_entry(arguments, fragment));
    let plan = plan_template_edit(&library, &request).map_err(refused)?;
    refuse_changed_entries(&library, &plan, &kept)?;
    let commit = store(&library, &plan)?;
    stored::print_added(&Added::last_of(&plan, executable), &commit, output)?;
    Ok(ExitStatus::Ok)
}

/// The only file the command reads: its bytes and its executable bit.
fn read_named_file(arguments: &TemplateAddArguments) -> Result<WrittenFragment, CliError> {
    let file = arguments.file.as_path();
    let path = match &arguments.fragment {
        Some(path) => path.clone(),
        None => file_name(file)?,
    };
    let bytes = std::fs::read(file).map_err(|error| CliError::io("read", file, &error))?;
    let metadata = std::fs::metadata(file).map_err(|error| CliError::io("read", file, &error))?;
    Ok(WrittenFragment {
        path,
        bytes,
        executable: is_executable(&metadata),
    })
}

fn file_name(file: &Path) -> Result<String, CliError> {
    let name = file.file_name().and_then(|name| name.to_str());
    name.map(str::to_string).ok_or_else(|| {
        CliError::Failed(format!(
            "cannot name a fragment after {}; give its path with --as",
            shown(file)
        ))
    })
}

#[cfg(unix)]
fn is_executable(metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_metadata: &std::fs::Metadata) -> bool {
    false
}

/// The template as stored: its description, variables and entries, each fragment kept where it
/// is. A template that cannot be read gives an empty request: the planner reads it again and
/// names the reason (unknown, malformed, unreadable).
fn stored_request(library: &GitLibrary, name: &str) -> AuthorRequest {
    let mut request = AuthorRequest {
        name: name.to_string(),
        description: None,
        variables: Default::default(),
        entries: Vec::new(),
    };
    if let Some(manifest) = stored_manifest(library, name) {
        request.description = manifest.description;
        request.variables = manifest.variables;
        request.entries = manifest.items.into_iter().map(kept).collect();
    }
    request
}

fn stored_manifest(library: &GitLibrary, name: &str) -> Option<Manifest> {
    let text = library.read_template(name).ok().flatten()?;
    Manifest::parse(name, &text).ok()
}

fn kept(item: Item) -> AuthoredEntry {
    match item {
        Item::Link(name) => AuthoredEntry::Link(name),
        Item::Fragment(fragment) => AuthoredEntry::File(AuthoredFile {
            target: fragment.target,
            merge_type: fragment.merge_type,
            render: fragment.render,
            fragment: FragmentSource::Kept(fragment.fragment),
        }),
    }
}

fn added_entry(arguments: &TemplateAddArguments, fragment: WrittenFragment) -> AuthoredEntry {
    AuthoredEntry::File(AuthoredFile {
        target: arguments.target.clone(),
        merge_type: Some(arguments.merge_type.clone()),
        render: arguments.render,
        fragment: FragmentSource::Written(fragment),
    })
}

/// The fragment paths the template's entries use now, files and folders.
fn kept_fragments(request: &AuthorRequest) -> Vec<String> {
    let kept = request.entries.iter().filter_map(|entry| match entry {
        AuthoredEntry::File(AuthoredFile {
            fragment: FragmentSource::Kept(path),
            ..
        }) => Some(path.clone()),
        _ => None,
    });
    kept.collect()
}

/// Adding never changes another entry (editing one is out of the command's reach, REQ-004
/// §3.1). An edit plan may replace a file the template's entries use, or put a new file into a
/// folder one of them uses, which that entry would then deliver too; both are refused.
fn refuse_changed_entries(
    library: &GitLibrary,
    plan: &AuthorPlan,
    kept: &[String],
) -> Result<(), CliError> {
    for write in &plan.writes {
        if library.fragment_exists(&write.path)? {
            return Err(replaced_fragment(&write.path));
        }
        if let Some(folder) = kept.iter().find(|folder| is_inside(&write.path, folder)) {
            return Err(entered_folder(&write.path, folder));
        }
    }
    Ok(())
}

fn is_inside(path: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('/');
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('/'))
}

fn replaced_fragment(path: &str) -> CliError {
    CliError::Failed(format!(
        "the template already has the fragment `{}`; give another path with --as, nothing was \
         written",
        escaped(path)
    ))
}

fn entered_folder(path: &str, folder: &str) -> CliError {
    CliError::Failed(format!(
        "the fragment `{}` would land in the folder `{}`, which an entry of the template already \
         uses; give another path with --as, nothing was written",
        escaped(path),
        escaped(folder)
    ))
}

#[cfg(test)]
mod tests;
