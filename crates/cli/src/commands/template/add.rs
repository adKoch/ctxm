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
    request.entries.push(added_entry(arguments, fragment));
    let plan = plan_template_edit(&library, &request).map_err(refused)?;
    refuse_replaced_fragments(&library, &plan)?;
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

/// Adding never changes a file the template already has: an edit plan may replace the content of
/// one of the template's own fragments, which would change another entry (out of the command's
/// reach, REQ-004 §3.1).
fn refuse_replaced_fragments(library: &GitLibrary, plan: &AuthorPlan) -> Result<(), CliError> {
    for write in &plan.writes {
        if library.fragment_exists(&write.path)? {
            return Err(replaced_fragment(&write.path));
        }
    }
    Ok(())
}

fn replaced_fragment(path: &str) -> CliError {
    CliError::Failed(format!(
        "the template already has the fragment `{}`; give another path with --as, nothing was \
         written",
        escaped(path)
    ))
}
