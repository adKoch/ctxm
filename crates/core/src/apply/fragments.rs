//! The fragments of a flattened template, one per target file, read and rendered (ADR-007:
//! render first, then merge).

use crate::history::{is_in_history_folder, HistoryError, ProjectError};
use crate::library::{
    check_relative, escaped, FlatEntry, Library, LibraryStore, OpenedOnce, StoreError,
};
use crate::rendering::{FragmentText, RenderContext, RenderError, Renderer};

use super::error::ApplyError;

/// One fragment file going to one target file. A directory fragment (a skill) yields one per
/// file below it, its target the entry's target plus the file's path inside the directory.
#[derive(Debug, Clone)]
pub(crate) struct Fragment {
    pub entry: FlatEntry,
    /// The fragment as stored in the library.
    pub bytes: Vec<u8>,
    /// From the library (TSK-025); the written file gets it.
    pub executable: bool,
}

/// A fragment with the bytes that are merged into its target, plus the canonical instance label
/// that emitted it (`owner`) and the attribution label for `LineMark::Layer` (`mark`).
#[derive(Debug, Clone)]
pub(crate) struct RenderedFragment {
    pub fragment: Fragment,
    pub rendered: Vec<u8>,
    pub owner: String,
    pub mark: String,
}

/// Renders every format-2 `entry.target` with the strict sandbox regardless of `entry.render`,
/// collecting all render failures before failing, then checks every rendered target with
/// `check_relative` and `.ctxm/` exclusion before directory expansion or grouping (REQ-014 §1.2).
pub(crate) fn render_targets(
    entries: &[FlatEntry],
    context: &RenderContext,
) -> Result<Vec<FlatEntry>, ApplyError> {
    let renderer = Renderer::new();
    let results: Vec<Result<FlatEntry, RenderError>> = entries
        .iter()
        .map(|entry| render_entry_target(&renderer, entry, context))
        .collect();
    if !results.iter().all(Result::is_ok) {
        let errors = results.into_iter().filter_map(Result::err).collect();
        return Err(ApplyError::Render(errors));
    }
    let rendered: Vec<FlatEntry> = results.into_iter().flatten().collect();
    for entry in &rendered {
        check_target_path(&entry.target)?;
    }
    Ok(rendered)
}

fn render_entry_target(
    renderer: &Renderer,
    entry: &FlatEntry,
    context: &RenderContext,
) -> Result<FlatEntry, RenderError> {
    let target = renderer.render_target(entry, context)?;
    Ok(FlatEntry {
        target,
        ..entry.clone()
    })
}

/// Refuses any target path that is not canonical relative or lies inside `.ctxm/`.
pub(crate) fn check_target_path(path: &str) -> Result<(), ApplyError> {
    check_relative(path).map_err(|problem| ProjectError::UnsafePath {
        path: path.to_string(),
        problem,
    })?;
    if is_in_history_folder(path) {
        return Err(HistoryError::InsideHistoryFolder(path.to_string()).into());
    }
    Ok(())
}

/// Every fragment file of `entries`, in template order, each read where its entry says
/// (`FlatEntry::read_from`): an entry a versioned link brought is read as at that release.
pub(crate) fn read(
    library: Library<'_>,
    entries: &[FlatEntry],
) -> Result<Vec<Fragment>, ApplyError> {
    let mut opened = OpenedOnce::of(library);
    let mut fragments = Vec::new();
    for entry in entries {
        let store = opened.open(&entry.read_from)?;
        fragments.extend(read_entry(store, entry)?);
    }
    Ok(fragments)
}

fn read_entry(library: &dyn LibraryStore, entry: &FlatEntry) -> Result<Vec<Fragment>, ApplyError> {
    if let Some(bytes) = library.read_fragment(&entry.fragment)? {
        return Ok(vec![fragment_of(library, entry.clone(), bytes)?]);
    }
    library
        .list_fragment_files(&entry.fragment)?
        .iter()
        .map(|file| read_file(library, entry_for_file(entry, file)?))
        .collect()
}

fn read_file(library: &dyn LibraryStore, entry: FlatEntry) -> Result<Fragment, ApplyError> {
    match library.read_fragment(&entry.fragment)? {
        Some(bytes) => fragment_of(library, entry, bytes),
        None => Err(missing_file(&entry.fragment).into()),
    }
}

fn fragment_of(
    library: &dyn LibraryStore,
    entry: FlatEntry,
    bytes: Vec<u8>,
) -> Result<Fragment, ApplyError> {
    let executable = library.is_executable(&entry.fragment)?;
    Ok(Fragment {
        entry,
        bytes,
        executable,
    })
}

/// The entry of one file below a directory fragment. The store names the file; the target is
/// checked here, as `flatten` checked only the directory's.
fn entry_for_file(directory: &FlatEntry, file: &str) -> Result<FlatEntry, ApplyError> {
    let inside = file
        .strip_prefix(&directory.fragment)
        .and_then(|rest| rest.strip_prefix('/'))
        .ok_or_else(|| outside_directory(file))?;
    let target = format!("{}/{inside}", directory.target);
    check_target_path(&target)?;
    Ok(FlatEntry {
        fragment: file.to_string(),
        target,
        ..directory.clone()
    })
}

fn missing_file(path: &str) -> StoreError {
    let path = escaped(path);
    StoreError(format!(
        "fragment file `{path}` is listed but cannot be read"
    ))
}

fn outside_directory(path: &str) -> StoreError {
    let path = escaped(path);
    StoreError(format!(
        "fragment file `{path}` is listed outside its directory"
    ))
}

/// Renders every opted-in fragment; when any fails, every failure and no output (ADR-007).
pub(crate) fn render(
    fragments: Vec<Fragment>,
    context: &RenderContext,
) -> Result<Vec<RenderedFragment>, ApplyError> {
    let texts: Vec<FragmentText> = fragments.iter().map(text_of).collect();
    let outputs = Renderer::new()
        .render_all(&texts, context)
        .map_err(ApplyError::Render)?;
    Ok(fragments
        .into_iter()
        .zip(outputs)
        .map(|(fragment, rendered)| {
            let source = fragment.entry.source.clone();
            RenderedFragment {
                fragment,
                rendered,
                owner: source.clone(),
                mark: source,
            }
        })
        .collect())
}

fn text_of(fragment: &Fragment) -> FragmentText<'_> {
    FragmentText {
        entry: &fragment.entry,
        bytes: &fragment.bytes,
    }
}
