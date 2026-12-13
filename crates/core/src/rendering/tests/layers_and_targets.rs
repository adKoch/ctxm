//! 5-layer `RenderContext` precedence, strict format-2 target rendering, and `Flattened`
//! target-preview helpers (`render-target-paths`, `apply-with-presets`).

use super::*;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::{flatten, Library, TemplateFormat};

// catches: 5-layer variable precedence letting an earlier layer beat a later one, or letting
// any variable layer shadow `project` built-ins.
#[test]
fn five_layer_context_applies_precedence_and_protects_project_builtins() {
    let defaults = map(&[
        ("a", "default"),
        ("b", "default"),
        ("c", "default"),
        ("d", "default"),
    ]);
    let presets = map(&[("b", "preset"), ("c", "preset"), ("d", "preset")]);
    let project_vals = map(&[("c", "project-wide"), ("d", "project-wide")]);
    let instance_vals = map(&[("d", "instance"), ("project", "spoofed")]);
    let builtins = ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    };

    let ctx = RenderContext::from_layers(
        VariableLayers {
            template_defaults: Some(&defaults),
            preset_values: Some(&presets),
            project_values: Some(&project_vals),
            instance_values: Some(&instance_vals),
        },
        Some(&builtins),
    );
    let rendered = Renderer::new()
        .render_entry(
            FragmentText {
                entry: &entry("f.md", true),
                bytes: b"{{ a }}|{{ b }}|{{ c }}|{{ d }}|{{ project.name }}",
            },
            &ctx,
        )
        .unwrap();

    assert_eq!(
        String::from_utf8(rendered).unwrap(),
        "default|preset|project-wide|instance|demo"
    );
}

// catches: format-2 target rendering respecting `entry.render = false` instead of rendering every
// format-2 target, or format-1 target getting rendered instead of staying literal.
#[test]
fn render_target_renders_format_two_even_when_content_render_is_false() {
    let renderer = Renderer::new();
    let defaults = map(&[("agent_dir", ".claude")]);
    let ctx = RenderContext::from_layers(
        VariableLayers {
            template_defaults: Some(&defaults),
            ..Default::default()
        },
        None,
    );

    let v1 = FlatEntry {
        target: "a/{{ agent_dir }}".to_string(),
        target_format: TemplateFormat::V1,
        ..entry("f.md", false)
    };
    let v2 = FlatEntry {
        target: "{{ agent_dir }}/agents/planner.md".to_string(),
        target_format: TemplateFormat::V2,
        ..entry("f.md", false)
    };

    assert_eq!(
        renderer.render_target(&v1, &ctx).unwrap(),
        "a/{{ agent_dir }}"
    );
    assert_eq!(
        renderer.render_target(&v2, &ctx).unwrap(),
        ".claude/agents/planner.md"
    );
}

// catches: `Flattened::preview_targets` failing on unfilled variables like `project.name`
// instead of marking them unrendered, or hiding syntax errors as unrendered.
#[test]
fn preview_targets_renders_filled_and_marks_unfilled_without_failing() {
    let template = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"

[[entry]]
fragment = "planner.md"
target = "{{ agent_dir }}/agents/planner.md"

[[entry]]
fragment = "readme.md"
target = "{{ project.name }}/README.md"
"#;
    let store = MemoryStore::default()
        .with_template("agent", template)
        .with_fragment("planner.md")
        .with_fragment("readme.md");
    let flattened = flatten(Library::of(&store), "agent").unwrap();
    let presets = map(&[("agent_dir", ".agent")]);
    let ctx = RenderContext::from_layers(
        VariableLayers {
            template_defaults: Some(&flattened.variables),
            preset_values: Some(&presets),
            ..Default::default()
        },
        None,
    );

    let preview = flattened.preview_targets(&Renderer::new(), &ctx).unwrap();

    assert_eq!(preview[0].entry.target, ".agent/agents/planner.md");
    assert!(!preview[0].unrendered);
    assert_eq!(preview[1].entry.target, "{{ project.name }}/README.md");
    assert!(preview[1].unrendered);
}

// catches: `preview_targets` silently marking a broken target expression (syntax/sandbox error)
// as unrendered instead of returning `RenderError`.
#[test]
fn preview_targets_still_fails_on_syntax_or_sandbox_errors() {
    let template = r#"
[template]
format = 2

[[entry]]
fragment = "bad.md"
target = "{% include 'secret' %}"
"#;
    let store = MemoryStore::default()
        .with_template("broken", template)
        .with_fragment("bad.md");
    let flattened = flatten(Library::of(&store), "broken").unwrap();
    let ctx = RenderContext::from_layers(VariableLayers::default(), None);

    let error = flattened
        .preview_targets(&Renderer::new(), &ctx)
        .unwrap_err();
    assert!(!error.has_unfilled());
}
