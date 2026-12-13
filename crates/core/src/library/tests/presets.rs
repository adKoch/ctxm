//! Preset name grammar, preset TOML validation, ordered composition, template-local overrides,
//! and pinned preset reads (`apply-with-presets`, `pin-template-to-commit`).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use crate::library::{
    check_preset_list, check_preset_name, parse_preset_list, Library, Manifest, PresetError,
    PresetFile, PresetNameProblem, PresetScope, PresetSource, ReadFrom, VariableProblem,
};

// catches: untrusted preset names with path traversal, separators, control, or bidi/zero-width
// characters slipping past `[A-Za-z0-9_-]+`.
#[test]
fn preset_name_grammar_refuses_hostile_and_empty_names() {
    assert_eq!(check_preset_name(""), Err(PresetNameProblem::Empty));
    for valid in ["claude", "claude-code", "p_1", "A09"] {
        assert_eq!(check_preset_name(valid), Ok(()), "{valid}");
    }
    let hostile = [
        "..",
        "a/b",
        "a\\b",
        "a b",
        "a(b)",
        "a,b",
        "a\nb",
        "a\0b",
        "a\u{202E}b",
        "a\u{200B}b",
    ];
    for name in hostile {
        assert_eq!(
            check_preset_name(name),
            Err(PresetNameProblem::InvalidCharacter),
            "{name}"
        );
    }
}

// catches: empty or duplicate preset lists (`""`, `p1,p1`, `p1,`) being accepted.
#[test]
fn preset_list_refuses_empty_and_duplicate_entries() {
    assert_eq!(check_preset_list(&[]), Err(PresetError::EmptyList));
    assert_eq!(parse_preset_list(""), Err(PresetError::EmptyList));
    assert_eq!(
        parse_preset_list("p1,p1"),
        Err(PresetError::Duplicate {
            name: "p1".to_string()
        })
    );
    assert_eq!(
        parse_preset_list("p1,"),
        Err(PresetError::InvalidName {
            name: String::new(),
            problem: PresetNameProblem::Empty,
        })
    );
    assert_eq!(parse_preset_list("p1,p2").unwrap(), vec!["p1", "p2"]);
}

// catches: unknown keys or reserved variable names (`project`, `true`) accepted in preset TOML.
#[test]
fn preset_file_refuses_unknown_keys_and_reserved_variables() {
    let unknown_top = "[extra]\nx = \"1\"\n";
    assert!(matches!(
        PresetFile::parse("bad", unknown_top),
        Err(PresetError::Unreadable { ref name, .. }) if name == "bad"
    ));

    let unknown_header = "[preset]\ndescription = \"ok\"\nowner = \"nope\"\n";
    assert!(matches!(
        PresetFile::parse("bad", unknown_header),
        Err(PresetError::Unreadable { .. })
    ));

    for reserved in ["project", "true", "false", "none", "not"] {
        let text = format!("[variables]\n{reserved} = \"x\"\n");
        assert_eq!(
            PresetFile::parse("bad", &text),
            Err(PresetError::InvalidVariable {
                preset: "bad".to_string(),
                name: reserved.to_string(),
                problem: VariableProblem::Reserved,
            })
        );
    }
}

// catches: ordered preset composition applying presets in the wrong order or failing to let
// template-local `[presets.<name>]` override a library preset of the same name.
#[test]
fn template_local_preset_overrides_library_and_later_preset_wins() {
    let template_text = r#"
[template]
format = 2

[presets.p1]
x = "from-template-p1"
y = "from-p1"
"#;
    let manifest = Manifest::parse("agent", template_text).unwrap();
    let store = MemoryStore::default()
        .with_template("agent", template_text)
        .with_preset("p1", "[variables]\nx = \"from-library-p1\"\n")
        .with_preset(
            "p2",
            "[preset]\ndescription = \"second\"\n[variables]\nx = \"from-p2\"\n",
        );

    let scope = PresetScope::of_manifest(Library::of(&store), &manifest, &ReadFrom::Now);
    let resolved = scope
        .resolve(&["p1".to_string(), "p2".to_string()])
        .unwrap();
    assert_eq!(resolved.get("x").map(String::as_str), Some("from-p2"));
    assert_eq!(resolved.get("y").map(String::as_str), Some("from-p1"));

    let available = scope.list_available().unwrap();
    assert_eq!(available.len(), 2);
    assert_eq!(available[0].name, "p1");
    assert_eq!(available[0].source, PresetSource::Template);
    assert_eq!(available[1].name, "p2");
    assert_eq!(available[1].source, PresetSource::Library);
    assert_eq!(available[1].description.as_deref(), Some("second"));
}

// catches: pinned template reading library preset from HEAD instead of its pinned commit.
#[test]
fn pinned_template_reads_library_preset_at_pinned_commit() {
    let v1_store = MemoryStore::default()
        .with_template("agent", "[template]\nformat = 2\n")
        .with_preset("claude", "[variables]\nagent_dir = \".claude-v1\"\n");
    let v2_store = MemoryStore::default()
        .with_template("agent", "[template]\nformat = 2\n")
        .with_preset("claude", "[variables]\nagent_dir = \".claude-v2\"\n");
    let library = MemoryLibrary::new(v1_store);
    let v1_commit = library.commit();
    let library = library.with_commit(v2_store.clone());
    let manifest = Manifest::parse("agent", "[template]\nformat = 2\n").unwrap();

    let pinned = ReadFrom::Commit(v1_commit);
    let handle = Library {
        store: &v2_store,
        releases: &library,
    };
    let scope = PresetScope::of_manifest(handle, &manifest, &pinned);
    let resolved = scope.resolve(&["claude".to_string()]).unwrap();

    assert_eq!(
        resolved.get("agent_dir").map(String::as_str),
        Some(".claude-v1")
    );
}
