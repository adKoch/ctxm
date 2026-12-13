//! Helpers for the rendering tests: entries, contexts and one-call rendering of a text.

use std::collections::BTreeMap;

use ctxm_core::library::{FlatEntry, ReadFrom};
use ctxm_core::rendering::{FragmentText, ProjectBuiltins, RenderContext, RenderError, Renderer};

pub fn entry(fragment: &str, render: bool) -> FlatEntry {
    FlatEntry {
        fragment: fragment.to_string(),
        target: "OUT.md".to_string(),
        merge_type: None,
        render,
        target_format: ctxm_core::library::TemplateFormat::V1,
        source: "t".to_string(),
        read_from: ReadFrom::Now,
    }
}

pub fn variables(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

/// Template defaults and project values on top of the built-in `project` (`ctxm` at `/work/ctxm`).
pub fn context(template: &[(&str, &str)], project: &[(&str, &str)]) -> RenderContext {
    let builtins = ProjectBuiltins {
        name: "ctxm".to_string(),
        path: "/work/ctxm".to_string(),
    };
    RenderContext::new(&variables(template), &variables(project), &builtins)
}

/// Renders `text` as an opted-in fragment named `a.md`.
pub fn render(text: &[u8], context: &RenderContext) -> Result<Vec<u8>, RenderError> {
    let flat = entry("a.md", true);
    Renderer::new().render_entry(
        FragmentText {
            entry: &flat,
            bytes: text,
        },
        context,
    )
}

pub fn render_text(text: &str, context: &RenderContext) -> String {
    String::from_utf8(render(text.as_bytes(), context).expect("renders")).expect("UTF-8")
}

/// The error of a fragment the renderer must refuse (with `lang = "rust"` defined).
pub fn refusal(text: &str) -> RenderError {
    render(text.as_bytes(), &context(&[("lang", "rust")], &[])).expect_err("refused")
}
