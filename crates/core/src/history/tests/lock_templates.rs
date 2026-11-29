//! Lock format 5 (TSK-152, ADR-022 §3): a managed file lists every template it belongs to, and
//! a lock of format 4 or older, with one `template` per file, still reads.

use super::{applied_history, older_lock, template};
use crate::history::{parse_lock, render_lock, History, HistoryError};

/// `applied_history` with `rust` applied too, and CLAUDE.md belonging to both, `rust` first.
fn shared_history() -> History {
    let mut history = applied_history();
    history.templates.push(template("rust"));
    history.files[1].templates = vec!["rust".to_string(), "go".to_string()];
    history
}

#[test]
fn a_format_4_lock_reads_each_file_as_belonging_to_its_one_template() {
    let history = parse_lock(&older_lock(4)).unwrap();

    assert_eq!(history, applied_history());
    assert!(history.files.iter().all(|file| file.templates == ["go"]));
}

#[test]
fn a_history_read_from_a_format_4_lock_is_written_as_the_current_format() {
    let history = parse_lock(&older_lock(4)).unwrap();

    let text = render_lock(&history).unwrap();

    assert!(text.starts_with("version = 8\n"), "{text}");
    assert!(text.contains("\ntemplates = [\"go\"]\n"), "{text}");
    assert!(!text.contains("\ntemplate = "), "{text}");
}

#[test]
fn a_file_of_several_templates_reads_back_with_them_in_their_order() {
    let history = shared_history();

    let text = render_lock(&history).unwrap();
    let read = parse_lock(&text).unwrap();

    assert!(
        text.contains("\ntemplates = [\"rust\", \"go\"]\n"),
        "{text}"
    );
    assert_eq!(read.file("CLAUDE.md").unwrap().templates, ["rust", "go"]);
    assert_eq!(read, history.sorted());
}

#[test]
fn a_file_naming_a_template_the_project_does_not_have_is_refused_with_both_names() {
    let text = render_lock(&shared_history())
        .unwrap()
        .replace("\nname = \"rust\"", "\nname = \"other\"");

    let error = parse_lock(&text).unwrap_err();

    let expected = HistoryError::UnknownTemplate {
        file: "CLAUDE.md".to_string(),
        template: "rust".to_string(),
    };
    assert_eq!(error, expected);
    let message = error.to_string();
    assert!(
        message.contains("CLAUDE.md") && message.contains("rust"),
        "{message}"
    );
}

#[test]
fn a_file_with_no_template_is_refused_with_its_name() {
    let text = render_lock(&applied_history()).unwrap();
    let empty = text.replacen("templates = [\"go\"]", "templates = []", 1);
    let missing = text.replacen("templates = [\"go\"]\n", "", 1);
    let older_missing = older_lock(4).replacen("template = \"go\"\n", "", 1);

    for broken in [empty, missing, older_missing] {
        let error = parse_lock(&broken).unwrap_err();

        assert_eq!(
            error,
            HistoryError::NoTemplate(".claude/settings.json".into())
        );
        assert!(error.to_string().contains(".claude/settings.json"));
    }
}

#[test]
fn a_file_listing_one_template_twice_is_refused_on_save_and_read() {
    let mut history = applied_history();
    history.files[1].templates = vec!["go".to_string(), "go".to_string()];
    let text = render_lock(&applied_history())
        .unwrap()
        .replace("templates = [\"go\"]", "templates = [\"go\", \"go\"]");

    let saved = render_lock(&history).unwrap_err();
    let read = parse_lock(&text).unwrap_err();

    assert!(matches!(&saved, HistoryError::Inconsistent { path, .. } if path == "CLAUDE.md"));
    assert!(
        matches!(&read, HistoryError::Inconsistent { .. }),
        "{read:?}"
    );
}

#[test]
fn each_template_key_is_read_only_in_its_own_format_versions() {
    let single_in_5 = older_lock(4).replace("version = 4", "version = 5");
    let list_in_4 = render_lock(&applied_history())
        .unwrap()
        .replace("version = 8", "version = 4");

    let single = parse_lock(&single_in_5).unwrap_err();
    let list = parse_lock(&list_in_4).unwrap_err();

    assert!(matches!(
        &single,
        HistoryError::KeyReplaced {
            by: "templates",
            ..
        }
    ));
    assert!(matches!(
        &list,
        HistoryError::NeedsVersion { version: 5, .. }
    ));
}
