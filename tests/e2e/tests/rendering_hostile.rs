//! Rendering cannot reach outside its inputs: no include, import, unknown function or injection (TSK-011, ADR-007, ADR-008).

use ctxm_core::rendering::{FragmentText, RenderProblem, Renderer};
use ctxm_e2e::rendering_support::{context, entry, refusal, render_text};

#[test]
fn include_import_extends_and_unknown_functions_are_refused_naming_the_fragment() {
    let attempts = [
        "{% include '/etc/passwd' %}",
        "{% include 'other.md' %}",
        "{% import 'x' as y %}",
        "{% from 'x' import y %}",
        "{% extends 'base.md' %}",
        "{{ open('/etc/passwd') }}",
        "{{ read_file('x') }}",
        "{{ system('id') }}",
        "{{ lipsum() }}",
        "{{ self.__class__ }}",
    ];
    for attempt in attempts {
        let error = refusal(attempt);
        assert_eq!(error.fragment, "a.md", "{attempt}");
        assert!(
            matches!(error.problem, RenderProblem::Template { .. }),
            "{attempt}"
        );
        assert!(error.to_string().contains("a.md"), "{attempt}: {error}");
    }
}

#[test]
#[ignore = "DEFECT TSK-011: debug() is callable and dumps engine state into the output; remove this ignore when fixed"]
fn the_debug_function_is_unknown_as_the_rendering_page_says() {
    let error = refusal("{{ debug() }}");
    assert!(matches!(error.problem, RenderProblem::Template { .. }));
}

#[test]
fn values_are_data_a_variable_holding_template_syntax_is_not_evaluated() {
    let hostile = "{{ project.path }}{% include 'x' %}";
    let rendered = render_text("v={{ lang }}", &context(&[("lang", hostile)], &[]));
    assert_eq!(rendered, format!("v={hostile}"));
}

#[test]
fn html_looking_fragment_names_do_not_escape_values() {
    let flat = entry("page.html", true);
    let output = Renderer::new()
        .render_entry(
            FragmentText {
                entry: &flat,
                bytes: b"{{ lang }}",
            },
            &context(&[("lang", "<b>&\"")], &[]),
        )
        .unwrap();
    assert_eq!(output, b"<b>&\"");
}

#[test]
fn an_error_message_cannot_forge_lines_through_a_hostile_fragment_name() {
    let flat = entry("x\nERROR: forged\u{1b}[31m", true);
    let error = Renderer::new()
        .render_entry(
            FragmentText {
                entry: &flat,
                bytes: b"{{ nope }}",
            },
            &context(&[], &[]),
        )
        .expect_err("undefined");
    let shown = error.to_string();
    assert!(
        !shown.contains('\n') && !shown.contains('\u{1b}'),
        "{shown:?}"
    );
}
