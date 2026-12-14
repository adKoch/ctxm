//! `ctxm templates` and `ctxm show <template>[@<version>]`: the template as of one of its versions
//! (REQ-010 A1.3), through the core's `flatten_at` that the API reads a version with, with format-2
//! target preview via presets and `--var` values (REQ-014 §1.3).

use std::collections::BTreeMap;

use ctxm_core::library::{
    check_variable_name, escaped, flatten_at, open_release, Flattened, Library, LibraryError,
    LibraryStore, Manifest, PresetScope, PreviewEntry, ReadFrom, Release, Releases, TemplateName,
    TemplateReference,
};
use ctxm_core::rendering::{RenderContext, Renderer, VariableLayers};

use super::named::TemplateWithPresets;
use super::open_library;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

/// The command-line inputs to `ctxm show`.
pub struct ShowInput<'a> {
    pub template: &'a str,
    pub presets: &'a [String],
    pub values: &'a [(String, String)],
}

pub fn list(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    for name in library.list_templates()? {
        output.line(&listed(&name, output))?;
    }
    Ok(ExitStatus::Ok)
}

pub fn show(
    input: &ShowInput<'_>,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let parsed = TemplateWithPresets::parse(input.template, input.presets)?;
    let values = checked_values(input.values)?;
    let library = open_library(environment, output)?;
    let flattened_at = flatten_at(Library::of(&library), &parsed.reference)?;
    let preset_values = resolve_presets(
        Library::of(&library),
        &parsed,
        flattened_at.release.as_ref(),
    )?;
    let preview = preview_entries(&flattened_at.flattened, preset_values.as_ref(), &values)?;
    let releases = Releases::of_template(&library, &TemplateName::parse(parsed.reference.name())?)?;
    if output.is_porcelain() {
        porcelain::preview_flattened(&flattened_at.flattened, &preview)
            .iter()
            .chain(&porcelain::versions(parsed.reference.name(), &releases))
            .try_for_each(|line| output.line(line))?;
    } else {
        print_preview(&flattened_at.flattened, &preview, output)?;
        print_versions(&releases, output)?;
    }
    Ok(ExitStatus::Ok)
}

fn checked_values(raw: &[(String, String)]) -> Result<BTreeMap<String, String>, CliError> {
    let values: BTreeMap<String, String> = raw.iter().cloned().collect();
    for name in values.keys() {
        if let Err(problem) = check_variable_name(name) {
            return Err(CliError::Failed(format!(
                "project value `{}` is refused: {problem}",
                escaped(name)
            )));
        }
    }
    Ok(values)
}

fn resolve_presets(
    library: Library<'_>,
    parsed: &TemplateWithPresets,
    release: Option<&Release>,
) -> Result<Option<BTreeMap<String, String>>, CliError> {
    if parsed.presets.is_empty() {
        return Ok(None);
    }
    let from = match release {
        Some(release) => ReadFrom::Release {
            reference: parsed.reference.clone(),
            release: release.clone(),
        },
        None => ReadFrom::Now,
    };
    let manifest = read_manifest_at(library, &parsed.reference, release)?;
    let resolved = PresetScope::of_manifest(library, &manifest, &from)
        .resolve(&parsed.presets)
        .map_err(|error| CliError::Failed(error.to_string()))?;
    Ok(Some(resolved))
}

fn read_manifest_at(
    library: Library<'_>,
    reference: &TemplateReference,
    release: Option<&Release>,
) -> Result<Manifest, CliError> {
    let opened = match release {
        Some(release) => Some(open_release(library.releases, reference, release)?),
        None => None,
    };
    let store: &dyn LibraryStore = opened.as_deref().unwrap_or(library.store);
    let name = reference.name();
    let text = store
        .read_template(name)?
        .ok_or_else(|| LibraryError::UnknownTemplate {
            template: name.to_string(),
            linked_from: None,
        })?;
    Ok(Manifest::parse(name, &text)?)
}

fn preview_entries(
    flattened: &Flattened,
    preset_values: Option<&BTreeMap<String, String>>,
    cli_values: &BTreeMap<String, String>,
) -> Result<Vec<PreviewEntry>, CliError> {
    let context = RenderContext::from_layers(
        VariableLayers {
            template_defaults: Some(&flattened.variables),
            preset_values,
            project_values: Some(cli_values),
            instance_values: None,
        },
        None,
    );
    flattened
        .preview_targets(&Renderer::new(), &context)
        .map_err(|error| CliError::Failed(error.to_string()))
}

/// The versions, latest first, or `unreleased`. A version's text is grammar-checked and a
/// commit is hex, so neither needs escaping.
fn print_versions(releases: &Releases, output: &Output) -> Result<(), CliError> {
    if releases.latest().is_none() {
        return output.line("unreleased");
    }
    output.line("versions, latest first:")?;
    for release in releases.latest_first() {
        output.line(&format!(
            "  {} (commit {})",
            release.version, release.commit
        ))?;
    }
    Ok(())
}

fn listed(name: &str, output: &Output) -> String {
    if output.is_porcelain() {
        porcelain::template(name)
    } else {
        escaped(name)
    }
}

/// Prints the template heading (bold), every previewed entry, and the template's variable defaults.
fn print_preview(
    flattened: &Flattened,
    entries: &[PreviewEntry],
    output: &Output,
) -> Result<(), CliError> {
    let heading = format!("template {}", flattened.template);
    output.line(&output.stdout_style().bold(&heading))?;
    for item in entries {
        output.line(&preview_entry_line(item))?;
    }
    for (name, value) in &flattened.variables {
        output.line(&format!(
            "variable {} = \"{}\"",
            escaped(name),
            escaped(value)
        ))?;
    }
    Ok(())
}

fn preview_entry_line(item: &PreviewEntry) -> String {
    let entry = &item.entry;
    let merge_type = entry
        .merge_type
        .map_or("default", |merge_type| merge_type.name());
    let render = if entry.render { ", rendered" } else { "" };
    let unrendered = if item.unrendered { " (unrendered)" } else { "" };
    format!(
        "{} -> {}{unrendered} ({merge_type}{render}) from {}",
        escaped(&entry.fragment),
        escaped(&entry.target),
        escaped(&entry.source)
    )
}
