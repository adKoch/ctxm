//! Rendering: opt-in, precedence and per-fragment errors (TSK-011, ADR-007).

use ctxm_core::library::LibraryStore;
use ctxm_core::rendering::{FragmentText, ProjectBuiltins, RenderContext, RenderProblem, Renderer};
use ctxm_e2e::claude_library::{claude_workflow_library, flatten_ok};
use ctxm_e2e::rendering_support::{context, entry, render, render_text, variables};

#[test]
fn an_opted_in_fragment_fills_template_variables_and_builtins() {
    let rendered = render_text(
        "Project: {{ project.name }}, lang: {{ lang }}",
        &context(&[("lang", "rust")], &[]),
    );
    assert_eq!(rendered, "Project: ctxm, lang: rust");
}

#[test]
fn a_fragment_not_opted_in_keeps_every_byte() {
    let workflow: &[u8] = b"run: echo ${{ github.sha }}\r\n{% raw %}\xff\xfe{{ unclosed";
    let flat = entry("ci.yml", false);
    let output = Renderer::new()
        .render_entry(
            FragmentText {
                entry: &flat,
                bytes: workflow,
            },
            &context(&[], &[]),
        )
        .expect("passes through");
    assert_eq!(output, workflow);
}

#[test]
fn project_values_win_over_template_defaults_and_builtins_win_over_both() {
    let context = context(
        &[("lang", "rust"), ("project", "hijack")],
        &[("lang", "go"), ("project", "hijack2")],
    );
    assert_eq!(
        render_text("{{ lang }} {{ project.name }}", &context),
        "go ctxm"
    );
}

#[test]
fn an_undefined_variable_and_a_syntax_error_are_each_reported_with_their_fragment_and_line() {
    let undefined = entry("undefined.md", true);
    let broken = entry("broken.md", true);
    let fine = entry("fine.md", true);
    let fragments = [
        FragmentText {
            entry: &undefined,
            bytes: b"line one\n{{ nope }}\n",
        },
        FragmentText {
            entry: &broken,
            bytes: b"a\nb\n{% if %}\n",
        },
        FragmentText {
            entry: &fine,
            bytes: b"{{ lang }}",
        },
    ];
    let errors = Renderer::new()
        .render_all(&fragments, &context(&[("lang", "x")], &[]))
        .expect_err("no output");
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].fragment, "undefined.md");
    assert!(errors[0].to_string().contains("line 2"), "{}", errors[0]);
    assert_eq!(errors[1].fragment, "broken.md");
    assert!(errors[1].to_string().contains("line 3"), "{}", errors[1]);
}

#[test]
fn a_non_utf8_fragment_marked_for_rendering_is_an_error_not_a_lossy_render() {
    let error = render(b"{{ lang }}\xe9", &context(&[("lang", "x")], &[])).expect_err("not text");
    assert_eq!(error.problem, RenderProblem::NotUtf8);
}

#[test]
fn trailing_newline_and_crlf_pass_through_untouched() {
    assert_eq!(
        render_text("a\r\n{{ lang }}\r\n", &context(&[("lang", "x")], &[])),
        "a\r\nx\r\n"
    );
    assert_eq!(
        render_text("{{ lang }}\n\n", &context(&[("lang", "x")], &[])),
        "x\n\n"
    );
}

#[test]
fn a_library_template_flows_from_git_to_rendered_text_with_project_values_winning() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let flattened = flatten_ok(&opened, "rust");
    let claude_md = flattened
        .entries
        .iter()
        .find(|e| e.fragment == "claude/CLAUDE.md")
        .unwrap();
    let bytes = opened.read_fragment(&claude_md.fragment).unwrap().unwrap();
    let builtins = ProjectBuiltins {
        name: "ctxm".to_string(),
        path: "/p".to_string(),
    };
    let project = variables(&[("lang", "go")]);
    let rendered = Renderer::new()
        .render_entry(
            FragmentText {
                entry: claude_md,
                bytes: &bytes,
            },
            &RenderContext::new(&flattened.variables, &project, &builtins),
        )
        .unwrap();
    assert_eq!(
        rendered,
        b"## Testing\r\n\r\nRun `cargo test` for ctxm (go).\r\n"
    );
    let ci = flattened
        .entries
        .iter()
        .find(|e| e.fragment == "rust/ci.yml")
        .unwrap();
    let ci_bytes = opened.read_fragment(&ci.fragment).unwrap().unwrap();
    let untouched = Renderer::new()
        .render_entry(
            FragmentText {
                entry: ci,
                bytes: &ci_bytes,
            },
            &RenderContext::new(&flattened.variables, &project, &builtins),
        )
        .unwrap();
    assert_eq!(untouched, ci_bytes);
}
