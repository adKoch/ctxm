//! `ctxm draft show [<file> | --out <dir>]`: the stored draft previewed by the core
//! (`preview_draft`, the plan an apply runs) at the library's current commit. Writes nothing in
//! the project.

use ctxm_core::draft::{
    preview_draft, read_draft, Draft, DraftPreview, PreviewFile, PreviewRequest,
};
use ctxm_core::library::{escaped, escaped_keeping_lines, Library};

use super::arguments::DraftShowArguments;
use super::lines::{marked_lines, MarkedLine};
use super::printed::{self, left_behind, named, print};
use super::{failed, no_draft, out};
use crate::commands::apply::{project_builtins, SOURCE};
use crate::commands::open_library;
use crate::commands::status::project;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain::{self, DraftLine};

pub fn run(
    arguments: &DraftShowArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let draft = read_draft(&project())
        .map_err(failed)?
        .ok_or_else(no_draft)?;
    let preview = previewed(&draft, environment, output)?;
    match (&arguments.file, &arguments.out) {
        (Some(path), _) => print_file(file_of(&preview, path)?, output)?,
        (None, Some(folder)) => out::write(&preview, folder, output)?,
        (None, None) => printed::preview(&preview, &draft, output)?,
    }
    Ok(ExitStatus::Ok)
}

/// The preview at the library's current commit; a draft that cannot be planned (no template, an
/// unknown one) is refused with the core's reason.
fn previewed(
    draft: &Draft,
    environment: &Environment,
    output: &Output,
) -> Result<DraftPreview, CliError> {
    let library = open_library(environment, output)?;
    let builtins = project_builtins()?;
    let request = PreviewRequest {
        draft,
        source: SOURCE,
        commit: &library.commit(),
        project: &builtins,
    };
    preview_draft(Library::of(&library), &project(), &request).map_err(failed)
}

fn file_of<'a>(preview: &'a DraftPreview, path: &str) -> Result<&'a PreviewFile, CliError> {
    preview.file(path).ok_or_else(|| {
        CliError::Failed(format!(
            "`{}` is not a file applying the draft would write; `ctxm draft show` lists them",
            escaped(path)
        ))
    })
}

/// The file's change, then each line with where it comes from; a file that is not text, or
/// absent after, has no lines.
fn print_file(file: &PreviewFile, output: &Output) -> Result<(), CliError> {
    let updated = &file.file;
    let text = updated.content.as_deref().map(std::str::from_utf8);
    let lines = match text {
        Some(Ok(text)) => marked_lines(text, &file.marks),
        _ => Vec::new(),
    };
    if output.is_porcelain() {
        return print_records(file, &lines, output);
    }
    let width = label_width(&lines);
    let mut printed = vec![heading(file, matches!(text, Some(Err(_))))];
    printed.extend(lines.iter().map(|line| marked(line, width)));
    print(&printed, output)
}

fn print_records(
    file: &PreviewFile,
    lines: &[MarkedLine],
    output: &Output,
) -> Result<(), CliError> {
    let path = &file.file.path;
    let records = lines.iter().map(|line| {
        porcelain::draft_line(&DraftLine {
            path,
            number: line.number,
            source: line.origin.source(),
            text: line.text,
        })
    });
    let mut printed = printed::file_records(file);
    printed.extend(records);
    print(&printed, output)
}

/// `CLAUDE.md: create`, `notes.md: keep, kept as it is; no longer managed`, with what keeps its
/// lines from being shown.
fn heading(file: &PreviewFile, not_text: bool) -> String {
    let updated = &file.file;
    let mut heading = format!("{}: {}", escaped(&updated.path), updated.change.name());
    if updated.conflicted {
        heading.push_str(", conflicted");
    }
    if let Some(words) = left_behind(file) {
        heading.push_str(&format!(", {words}"));
    }
    match (&updated.content, not_text) {
        (None, _) => heading.push_str(" (absent after applying the draft)"),
        (Some(bytes), true) => heading.push_str(&format!(" (not text: {} bytes)", bytes.len())),
        _ => {}
    }
    heading
}

/// The widest origin label, so the lines start in one column.
fn label_width(lines: &[MarkedLine]) -> usize {
    let widths = lines.iter().map(|line| named(line.origin).chars().count());
    widths.max().unwrap_or(0)
}

/// `  game-code          | # A`: the text escaped as `ctxm diff` escapes file content (ADR-014);
/// an empty line ends at the bar.
fn marked(line: &MarkedLine, width: usize) -> String {
    let label = named(line.origin);
    let marked = format!("  {label:<width$} |");
    if line.text.is_empty() {
        return marked;
    }
    format!("{marked} {}", escaped_keeping_lines(line.text))
}
