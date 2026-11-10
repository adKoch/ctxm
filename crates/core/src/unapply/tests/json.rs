//! Scenarios of TSK-107: a `.json` file gets its original back key by key and entry by entry,
//! with the project's own keys, entries and edits (ADR-020 §6, ADR-016).

use super::{apply, edit, file, plan, text, write};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::library::tests::memory_store::MemoryStore;
use crate::unapply::{KeptReason, UnapplyChange};

const TEMPLATE: &str = r#"
[[entry]]
fragment = "mcp.json"
target = ".mcp.json"

[[entry]]
fragment = "settings.json"
target = ".claude/settings.json"
merge-type = "json-override"
"#;

const MCP: &str = "{\n  \"mcpServers\": {\n    \"a\": {\"command\": \"a-server\"}\n  }\n}\n";
const MCP_FRAGMENT: &str = "{\"mcpServers\": {\"b\": {\"command\": \"b-server\"}}}\n";
const SETTINGS: &str = "{\n  \"model\": \"mine\",\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(make)\"\n    ]\n  }\n}\n";
const SETTINGS_FRAGMENT: &str =
    "{\"model\": \"theirs\", \"permissions\": {\"allow\": [\"Bash(git status)\", \"Read\"]}}\n";

/// A project with its own `.mcp.json` and settings, after the template was applied to both.
fn applied() -> MemoryProject {
    let library = MemoryStore::default()
        .with_template("go", TEMPLATE)
        .with_fragment_bytes("mcp.json", MCP_FRAGMENT.as_bytes())
        .with_fragment_bytes("settings.json", SETTINGS_FRAGMENT.as_bytes());
    let mut project = MemoryProject::default();
    write(&mut project, ".mcp.json", MCP.as_bytes(), false);
    write(
        &mut project,
        ".claude/settings.json",
        SETTINGS.as_bytes(),
        false,
    );
    apply(&library, project)
}

#[test]
fn an_unedited_file_gets_its_original_back_byte_for_byte() {
    let mut project = applied();

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(file(&plan, ".mcp.json").change, UnapplyChange::Restore);
    assert_eq!(project.text(".mcp.json").unwrap(), MCP);
    assert_eq!(project.text(".claude/settings.json").unwrap(), SETTINGS);
}

#[test]
fn the_templates_server_goes_and_the_users_new_server_stays() {
    let mut project = applied();
    edit(&mut project, ".mcp.json", |text| {
        let at = text.find("    \"b\"").unwrap();
        let user_server = "    \"c\": {\"command\": \"c-server\"},\n";
        format!("{}{user_server}{}", &text[..at], &text[at..])
    });

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let mcp = file(&plan, ".mcp.json");
    assert_eq!(mcp.change, UnapplyChange::Restore);
    let expected = MCP.replace(
        "\"a-server\"}\n",
        "\"a-server\"},\n    \"c\": {\"command\": \"c-server\"}\n",
    );
    assert_eq!(text(mcp.content.as_ref()), expected);
    assert_eq!(project.text(".mcp.json").unwrap(), expected);
}

#[test]
fn the_templates_entries_go_the_users_stay_and_the_overridden_value_comes_back() {
    let mut project = applied();
    edit(&mut project, ".claude/settings.json", |text| {
        text.replace("\"Read\"", "\"Read\",\n      \"Bash(cargo test)\"")
    });

    let plan = plan(&project);

    let settings = file(&plan, ".claude/settings.json");
    assert_eq!(settings.change, UnapplyChange::Restore);
    let expected = SETTINGS.replace(
        "\"Bash(make)\"\n",
        "\"Bash(make)\",\n      \"Bash(cargo test)\"\n",
    );
    assert_eq!(text(settings.content.as_ref()), expected);
}

#[test]
fn an_edit_of_the_overridden_value_is_a_conflict_with_the_original_held() {
    let mut project = applied();
    edit(&mut project, ".claude/settings.json", |text| {
        text.replace("\"theirs\"", "\"edited\"")
    });
    let edited = project.text(".claude/settings.json").unwrap();

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let kept = UnapplyChange::Keep(KeptReason::Conflict);
    assert_eq!(file(&plan, ".claude/settings.json").change, kept);
    assert_eq!(project.text(".claude/settings.json").unwrap(), edited);
    let held = project.text(".ctxm/base/.claude/settings.json").unwrap();
    assert_eq!(held, SETTINGS);
}

#[test]
fn an_edit_inside_the_templates_server_is_a_conflict_never_dropped() {
    let mut project = applied();
    edit(&mut project, ".mcp.json", |text| {
        text.replace("b-server", "b-server --verbose")
    });
    let edited = project.text(".mcp.json").unwrap();

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let kept = UnapplyChange::Keep(KeptReason::Conflict);
    assert_eq!(file(&plan, ".mcp.json").change, kept);
    assert_eq!(project.text(".mcp.json").unwrap(), edited);
}

/// TSK-115: the template wrote "a" and "permissions" (`replace`) and the user edited both. The
/// per-key merge cannot mark them, and the line merge alone would come out clean.
#[test]
fn a_conflict_the_merge_cannot_mark_keeps_the_file_and_holds_the_original() {
    let library = MemoryStore::default()
        .with_template("go", REPLACE_TEMPLATE)
        .with_fragment_bytes("settings.json", UNMARKABLE_RENDER.as_bytes());
    let mut project = MemoryProject::default();
    let path = ".claude/settings.json";
    write(&mut project, path, UNMARKABLE_ORIGINAL.as_bytes(), false);
    let mut project = apply(&library, project);
    write(&mut project, path, UNMARKABLE_EDITED.as_bytes(), false);

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let kept = UnapplyChange::Keep(KeptReason::Conflict);
    assert_eq!(file(&plan, path).change, kept);
    assert_eq!(project.text(path).unwrap(), UNMARKABLE_EDITED);
    let held = project.text(".ctxm/base/.claude/settings.json").unwrap();
    assert_eq!(held, UNMARKABLE_ORIGINAL);
}

const REPLACE_TEMPLATE: &str = r#"
[[entry]]
fragment = "settings.json"
target = ".claude/settings.json"
merge-type = "replace"
"#;
const UNMARKABLE_RENDER: &str = include_str!(
    "../../../../../tests/vectors/json/unapply-unmarkable-conflict-keeps-the-file/base"
);
const UNMARKABLE_EDITED: &str = include_str!(
    "../../../../../tests/vectors/json/unapply-unmarkable-conflict-keeps-the-file/ours"
);
const UNMARKABLE_ORIGINAL: &str = include_str!(
    "../../../../../tests/vectors/json/unapply-unmarkable-conflict-keeps-the-file/theirs"
);
