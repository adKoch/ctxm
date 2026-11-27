//! How each source is joined: a copy keeps the executable bit of each source file (TSK-025), and a
//! template may follow some sources and copy others, in order (TSK-069, ADR-017).

use super::copying::request;
use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{
    compose, compose_copy, flatten, ComposeRequest, ComposeSource, FragmentItem, Item, Manifest,
};

pub const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn uses(fragment: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"t/{fragment}\"\n")
}

/// A request for `name` from `(source, follow)` pairs, without a description.
pub fn mixed(name: &str, sources: &[(&str, bool)]) -> ComposeRequest {
    ComposeRequest {
        name: name.to_string(),
        sources: sources
            .iter()
            .map(|(template, follow)| ComposeSource {
                template: template.to_string(),
                follow: *follow,
            })
            .collect(),
        commit: COMMIT.to_string(),
        description: None,
    }
}

/// Templates `a`, `b` and `c`, each with one fragment and one variable of its own.
fn three_templates(b_text: &str) -> MemoryStore {
    let own = |name: &str| {
        format!(
            "[variables]\nv_{name} = \"{name}\"\n\n{}",
            uses(&format!("{name}.md"))
        )
    };
    MemoryStore::default()
        .with_template("a", &own("a"))
        .with_template("b", b_text)
        .with_template("c", &own("c"))
        .with_fragment_bytes("a.md", b"a")
        .with_fragment_bytes("b.md", b"b")
        .with_fragment_bytes("c.md", b"c")
}

fn b_text() -> String {
    format!("[variables]\nv_b = \"b\"\n\n{}", uses("b.md"))
}

#[test]
fn a_copied_file_and_a_directory_helper_stay_executable() {
    let template = format!("{}{}", uses("hooks/check.sh"), uses("skills/s"));
    let store = MemoryStore::default()
        .with_template("a", &template)
        .with_directory("hooks")
        .with_fragment_bytes("hooks/check.sh", b"#!/bin/sh")
        .with_executable("hooks/check.sh")
        .with_directory("skills")
        .with_directory("skills/s")
        .with_fragment_bytes("skills/s/SKILL.md", b"skill")
        .with_fragment_bytes("skills/s/run.sh", b"#!/bin/sh")
        .with_executable("skills/s/run.sh");

    let plan = compose_copy(Library::of(&store), &request("new", &["a"])).unwrap();

    let modes: Vec<_> = plan
        .fragments
        .iter()
        .map(|fragment| (fragment.path.as_str(), fragment.executable))
        .collect();
    assert_eq!(
        modes,
        [
            ("new/hooks/check.sh", true),
            ("new/skills/s/SKILL.md", false),
            ("new/skills/s/run.sh", true),
        ]
    );
}

#[test]
fn followed_sources_are_links_and_a_copied_one_owns_its_entries_in_place() {
    let store = three_templates(&b_text());

    let plan = compose(
        Library::of(&store),
        &mixed("t", &[("a", true), ("b", false), ("c", true)]),
    )
    .unwrap();

    let manifest = Manifest::parse("t", &plan.manifest).unwrap();
    let copied_b = Item::Fragment(FragmentItem {
        fragment: "t/b.md".to_string(),
        target: "t/b.md".to_string(),
        merge_type: None,
        render: false,
    });
    let links = |name: &str| Item::Link(name.to_string());
    assert_eq!(manifest.items, [links("a"), copied_b, links("c")]);
    assert_eq!(manifest.forked_from, [format!("b@{COMMIT}")]);
    assert_eq!(manifest.variables.keys().collect::<Vec<_>>(), ["v_b"]);
    let paths: Vec<_> = plan.fragments.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["t/b.md"]);
    assert_eq!(plan.message, "Link a, c and copy b into template t");
}

#[test]
fn a_followed_source_s_later_change_reaches_the_new_template_and_a_copied_one_s_does_not() {
    let store = three_templates(&b_text());
    let plan = compose(
        Library::of(&store),
        &mixed("t", &[("a", true), ("b", false)]),
    )
    .unwrap();
    let later_a = format!("{}{}", uses("a.md"), uses("a2.md"));
    let later_b = format!("{}{}", uses("b.md"), uses("b2.md"));

    let stored = three_templates(&later_b)
        .with_template("a", &later_a)
        .with_fragment("a2.md")
        .with_fragment("b2.md")
        .with_template("t", &plan.manifest)
        .with_fragment_bytes("t/b.md", b"b");

    let targets: Vec<_> = (flatten(Library::of(&stored), "t").unwrap().entries)
        .into_iter()
        .map(|entry| entry.target)
        .collect();
    assert_eq!(targets, ["t/a.md", "t/a2.md", "t/b.md"]);
}

#[test]
fn a_description_of_several_markdown_lines_is_stored_exactly() {
    let description = "\n# Game\r\n\n- follows `a`\t\n- copies \"b\" '''\n\n  \"\"\"indented\\ \n";
    let mut request = mixed("t", &[("a", true), ("b", false)]);
    request.description = Some(description.to_string());

    let plan = compose(Library::of(&three_templates(&b_text())), &request).unwrap();

    let manifest = Manifest::parse("t", &plan.manifest).unwrap();
    assert_eq!(manifest.description.as_deref(), Some(description));
}

/// The `description = ...` line a save writes into an empty `template.toml`.
fn saved_description_line(description: &str) -> String {
    let saved = Manifest::replace_description("other", "", description).unwrap();
    let parsed = Manifest::parse("other", &saved).unwrap();
    assert_eq!(parsed.description.as_deref(), Some(description));
    saved.strip_prefix("[template]\n").unwrap().to_string()
}

#[test]
fn compose_stores_a_description_escaped_as_a_save_does() {
    let hostile = [
        "rlo\u{202E}cod.exe, esc\u{1b}[31m, nul\u{0}, \"quoted\"",
        "# Game\r\n\n- \u{200B}zero width \"\"\" quotes\\\n- tab\tkept\u{7f}\n\"",
    ];
    for description in hostile {
        let mut request = mixed("t", &[("a", true), ("b", false)]);
        request.description = Some(description.to_string());

        let plan = compose(Library::of(&three_templates(&b_text())), &request).unwrap();

        let manifest = Manifest::parse("t", &plan.manifest).unwrap();
        assert_eq!(manifest.description.as_deref(), Some(description));
        let line = saved_description_line(description);
        assert!(plan.manifest.contains(&line), "{:?}", plan.manifest);
    }
}
