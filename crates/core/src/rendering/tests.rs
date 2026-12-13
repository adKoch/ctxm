use std::collections::BTreeMap;

use super::*;
use crate::library::{FlatEntry, ReadFrom};

mod layers_and_targets;
mod unfilled;

fn entry(fragment: &str, render: bool) -> FlatEntry {
    FlatEntry {
        fragment: fragment.to_string(),
        target: "out".to_string(),
        merge_type: None,
        render,
        target_format: crate::library::TemplateFormat::V1,
        source: "t".to_string(),
        read_from: ReadFrom::Now,
    }
}

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn context(defaults: &[(&str, &str)], project_values: &[(&str, &str)]) -> RenderContext {
    let project = ProjectBuiltins {
        name: "ctxm".to_string(),
        path: "/work/ctxm".to_string(),
    };
    RenderContext::new(&map(defaults), &map(project_values), &project)
}

fn render(text: &[u8], render: bool, context: &RenderContext) -> Result<Vec<u8>, RenderError> {
    render_named("frag.md", text, render, context)
}

fn render_named(
    fragment: &str,
    text: &[u8],
    render: bool,
    context: &RenderContext,
) -> Result<Vec<u8>, RenderError> {
    let entry = entry(fragment, render);
    Renderer::new().render_entry(
        FragmentText {
            entry: &entry,
            bytes: text,
        },
        context,
    )
}

fn error_of(text: &str) -> String {
    let error = render(text.as_bytes(), true, &context(&[], &[])).unwrap_err();
    error.to_string()
}

#[test]
fn values_are_never_escaped_whatever_the_fragment_file_extension() {
    let context = context(&[("v", "a & <b> \"q\" 'x'")], &[]);
    for name in ["a.html", "a.htm", "a.xml", "a.html.j2", "a.jinja2"] {
        let rendered = render_named(name, b"{{ v }}", true, &context).unwrap();
        assert_eq!(rendered, b"a & <b> \"q\" 'x'", "{name}");
    }
}

#[test]
fn an_opted_in_fragment_gets_variables_and_built_ins() {
    let rendered = render(
        b"Project: {{ project.name }}, lang: {{ lang }}",
        true,
        &context(&[("lang", "rust")], &[]),
    );
    assert_eq!(rendered.unwrap(), b"Project: ctxm, lang: rust");
}

#[test]
fn the_project_path_is_a_built_in() {
    let rendered = render(b"{{ project.path }}", true, &context(&[], &[])).unwrap();
    assert_eq!(rendered, b"/work/ctxm");
}

#[test]
fn project_values_win_over_template_defaults() {
    let context = context(&[("lang", "rust")], &[("lang", "go")]);
    assert_eq!(render(b"{{ lang }}", true, &context).unwrap(), b"go");
}

#[test]
fn a_variable_cannot_replace_the_project_built_in() {
    let context = context(&[("project", "x")], &[]);
    assert_eq!(
        render(b"{{ project.name }}", true, &context).unwrap(),
        b"ctxm"
    );
}

#[test]
fn a_fragment_not_opted_in_keeps_its_bytes() {
    let text = b"run: echo ${{ github.sha }} {% raw %}\r\n\xff";
    assert_eq!(render(text, false, &context(&[], &[])).unwrap(), text);
}

#[test]
fn trailing_newlines_and_line_endings_survive_rendering() {
    let rendered = render(b"a\r\n{{ project.name }}\n\n", true, &context(&[], &[]));
    assert_eq!(rendered.unwrap(), b"a\r\nctxm\n\n");
}

#[test]
fn an_undefined_variable_names_the_fragment_and_line() {
    let message = error_of("one\n{{ missing }}\n");
    assert!(
        message.starts_with("fragment `frag.md`, line 2:"),
        "{message}"
    );
}

#[test]
fn a_syntax_error_names_the_fragment_and_line() {
    let message = error_of("one\ntwo\n{% if %}");
    assert!(
        message.starts_with("fragment `frag.md`, line 3:"),
        "{message}"
    );
}

#[test]
fn include_import_and_extends_are_refused() {
    for source in [
        "{% include 'other' %}",
        "{% import 'other' as o %}",
        "{% extends 'other' %}",
    ] {
        assert!(
            error_of(source).starts_with("fragment `frag.md`"),
            "{source}"
        );
    }
}

#[test]
fn an_unknown_function_is_refused() {
    assert!(error_of("{{ read_file('x') }}").starts_with("fragment `frag.md`"));
}

#[test]
fn the_debug_function_is_refused() {
    assert!(error_of("{{ debug() }}").starts_with("fragment `frag.md`"));
}

#[test]
fn only_the_listed_global_functions_exist() {
    let mut names: Vec<_> = Renderer::new()
        .engine
        .globals()
        .map(|(name, _)| name.to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["dict", "namespace", "range"]);
}

#[test]
fn the_listed_global_functions_still_work() {
    let text = b"{{ range(3)|list }}{{ dict(a=1).a }}{{ namespace(b=2).b }}";
    let rendered = render(text, true, &context(&[], &[])).unwrap();
    assert_eq!(rendered, b"[0, 1, 2]12");
}

#[test]
fn engine_functions_that_reach_outside_the_inputs_are_refused() {
    for call in ["lipsum()", "cycler(1)", "joiner()", "system('id')"] {
        let source = format!("{{{{ {call} }}}}");
        assert!(
            error_of(&source).starts_with("fragment `frag.md`"),
            "{call}"
        );
    }
}

#[test]
fn a_non_utf8_opted_in_fragment_has_its_own_error() {
    let error = render(b"\xff{{ lang }}", true, &context(&[], &[])).unwrap_err();
    assert_eq!(error.problem, RenderProblem::NotUtf8);
}

#[test]
fn all_errors_are_reported_and_nothing_is_produced() {
    let (good, undefined, broken) = (
        entry("good", true),
        entry("undefined", true),
        entry("broken", true),
    );
    let fragments = [
        FragmentText {
            entry: &good,
            bytes: b"fine",
        },
        FragmentText {
            entry: &undefined,
            bytes: b"{{ nope }}",
        },
        FragmentText {
            entry: &broken,
            bytes: b"{% if %}",
        },
    ];
    let errors = Renderer::new()
        .render_all(&fragments, &context(&[], &[]))
        .unwrap_err();
    let names: Vec<_> = errors.iter().map(|error| error.fragment.as_str()).collect();
    assert_eq!(names, ["undefined", "broken"]);
}
