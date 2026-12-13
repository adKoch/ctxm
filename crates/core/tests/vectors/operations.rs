//! Maps a case's `operation:` to calls into the core. Warnings are not part of a case's output;
//! unit tests of the handlers cover them.

use std::collections::BTreeMap;

use ctxm_core::library::{FlatEntry, ReadFrom};
use ctxm_core::rendering::{FragmentText, ProjectBuiltins, RenderContext, Renderer};
use ctxm_core::{
    Combination, FormatHandler, JsonHandler, MarkdownHandler, MergeOutcome, MergeType, TextHandler,
    TomlHandler, WholeFileHandler,
};

use crate::case::{Case, Outcome};

pub fn run(case: &Case) -> Result<Outcome, String> {
    match case.operation.as_str() {
        "combine-text" => combine(case, &TextHandler::new()),
        "combine-whole-file" => combine(case, &WholeFileHandler),
        "combine-markdown" => combine(case, &MarkdownHandler),
        "three-way-merge" => three_way_merge(case, &TextHandler::new()),
        "three-way-merge-markdown" => three_way_merge(case, &MarkdownHandler),
        "restore-markdown" => restore_markdown(case),
        "combine-toml" => combine(case, &TomlHandler::new()),
        "three-way-merge-toml" => three_way_merge(case, &TomlHandler::new()),
        "combine-json" => combine(case, &JsonHandler::new()),
        "three-way-merge-json" => three_way_merge(case, &JsonHandler::new()),
        // The unapply restores a JSON file with the update's merge per key (TSK-107): `base` the
        // stored render, `ours` the file on disk, `theirs` the original.
        "restore-json" => three_way_merge(case, &JsonHandler::new()),
        "render-opted-in" => render_opted_in(case),
        "render-not-opted-in" => render_entry(case, vector_entry()),
        other => Err(format!("unknown operation `{other}`")),
    }
}

fn combine(case: &Case, handler: &dyn FormatHandler) -> Result<Outcome, String> {
    let combination = Combination {
        target: "target",
        existing: input(case, "existing")?,
        fragment: input(case, "fragment")?,
        merge_type: merge_type(case)?,
    };
    let combined = handler
        .combine(&combination)
        .map_err(|error| error.to_string())?;
    Ok(Outcome::Merged(combined.content))
}

/// Merging works on text, so the three inputs must be UTF-8.
fn three_way_merge(case: &Case, handler: &dyn FormatHandler) -> Result<Outcome, String> {
    let (base, ours, theirs) = (
        text_input(case, "base")?,
        text_input(case, "ours")?,
        text_input(case, "theirs")?,
    );
    Ok(outcome_of(handler.merge(base, ours, theirs)))
}

/// The unapply's restore (TSK-042): `base` the stored render, `ours` the file on disk, `theirs`
/// the original.
fn restore_markdown(case: &Case) -> Result<Outcome, String> {
    let (base, ours, theirs) = (
        text_input(case, "base")?,
        text_input(case, "ours")?,
        text_input(case, "theirs")?,
    );
    Ok(outcome_of(MarkdownHandler.restore(base, ours, theirs)))
}

fn outcome_of(merged: MergeOutcome) -> Outcome {
    match merged {
        MergeOutcome::Clean(merged) => Outcome::Merged(merged.into_bytes()),
        MergeOutcome::Conflicted(marked) => Outcome::Conflicted(marked.into_bytes()),
    }
}

fn merge_type(case: &Case) -> Result<Option<MergeType>, String> {
    case.merge_type.as_deref().map(str::parse).transpose()
}

fn text_input<'a>(case: &'a Case, name: &str) -> Result<&'a str, String> {
    std::str::from_utf8(input(case, name)?)
        .map_err(|_| format!("input file `{name}` is not UTF-8 text"))
}

fn input<'a>(case: &'a Case, name: &str) -> Result<&'a [u8], String> {
    case.inputs.get(name).map(Vec::as_slice).ok_or_else(|| {
        format!(
            "operation `{}` needs the input file `{name}`",
            case.operation
        )
    })
}

/// Renders `fragment` with the optional `variables` (template defaults) and `project-values`
/// files, each a list of `name=value` lines. The project is always `ctxm` at `/work/ctxm`.
fn render_opted_in(case: &Case) -> Result<Outcome, String> {
    let entry = FlatEntry {
        render: true,
        ..vector_entry()
    };
    render_entry(case, entry)
}

fn vector_entry() -> FlatEntry {
    FlatEntry {
        fragment: "fragment".to_string(),
        target: "target".to_string(),
        merge_type: None,
        render: false,
        target_format: ctxm_core::library::TemplateFormat::V1,
        source: "vector".to_string(),
        read_from: ReadFrom::Now,
    }
}

fn render_entry(case: &Case, entry: FlatEntry) -> Result<Outcome, String> {
    let project = ProjectBuiltins {
        name: "ctxm".to_string(),
        path: "/work/ctxm".to_string(),
    };
    let context = RenderContext::new(
        &variables(case, "variables")?,
        &variables(case, "project-values")?,
        &project,
    );
    let fragment = FragmentText {
        entry: &entry,
        bytes: input(case, "fragment")?,
    };
    let rendered = Renderer::new()
        .render_entry(fragment, &context)
        .map_err(|error| error.to_string())?;
    Ok(Outcome::Merged(rendered))
}

fn variables(case: &Case, name: &str) -> Result<BTreeMap<String, String>, String> {
    let Some(bytes) = case.inputs.get(name) else {
        return Ok(BTreeMap::new());
    };
    let text = String::from_utf8(bytes.clone()).map_err(|_| format!("`{name}` is not UTF-8"))?;
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| match line.split_once('=') {
            Some((key, value)) => Ok((key.to_string(), value.to_string())),
            None => Err(format!("`{name}` line without `name=value`: `{line}`")),
        })
        .collect()
}
