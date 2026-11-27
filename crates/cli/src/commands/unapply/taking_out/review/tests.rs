use ctxm_core::history::{ManagedFile, TemplatePin};

use super::*;

fn plain() -> Style {
    Style::for_stream(false, false, false)
}

fn updated(change: UpdateChange) -> UpdatedFile {
    UpdatedFile {
        path: "nix.md".to_string(),
        change,
        merge_type: Some(MergeType::Replace),
        before: Some(b"nix\n".to_vec()),
        content: Some(b"mine\n".to_vec()),
        executable: false,
        conflicted: false,
        risks: Vec::new(),
        warnings: Vec::new(),
    }
}

fn applied(name: &str) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c1".to_string()),
    }
}

#[test]
fn a_file_given_back_is_restored_or_removed_as_an_unapply_says() {
    let restored = updated(UpdateChange::Drop);
    let removed = UpdatedFile {
        content: None,
        ..updated(UpdateChange::Drop)
    };
    let modified = updated(UpdateChange::Modify);
    let nothing_managed = History::default();
    let word = |file| {
        TakenOutFile {
            file,
            after: &nothing_managed,
        }
        .change_word()
    };
    assert_eq!(word(&restored), "restore");
    assert_eq!(word(&removed), "remove");
    assert_eq!(word(&modified), "modify");
}

#[test]
fn a_kept_file_is_no_longer_managed() {
    let kept = updated(UpdateChange::Keep);
    let nothing_managed = History::default();
    let lines = review_of(&kept, &nothing_managed);
    assert_eq!(lines[1].trim(), "kept as it is; no longer managed");
}

#[test]
fn a_kept_file_a_template_left_holds_has_the_updates_note() {
    let kept = updated(UpdateChange::Keep);
    let lines = review_of(&kept, &holding_nix_md());
    assert_eq!(
        lines[1].trim(),
        "no longer in the template: kept as it is (edited or deleted here)"
    );
}

#[test]
fn a_file_given_back_has_no_note_of_the_updates() {
    let restored = updated(UpdateChange::Drop);
    let lines = review_of(&restored, &holding_nix_md());
    assert!(!lines
        .iter()
        .any(|line| line.contains("no longer in the template")));
}

fn review_of(file: &UpdatedFile, after: &History) -> Vec<String> {
    file_lines(&TakenOutFile { file, after }, plain())
}

fn holding_nix_md() -> History {
    let held = ManagedFile {
        path: "nix.md".to_string(),
        templates: vec!["game-code".to_string()],
        merge_type: MergeType::Replace,
        executable: false,
        has_base: true,
        base_executable: Some(false),
        conflicted: false,
    };
    History {
        files: vec![held],
        ..History::default()
    }
}

#[test]
fn the_heading_names_the_template_taken_out_and_those_kept() {
    let before = History {
        templates: vec![applied("game-code"), applied("ni\nx")],
        ..History::default()
    };
    let taken_out = TakenOut {
        template: &before.templates[1],
        before: &before,
    };
    assert_eq!(
        heading(&taken_out),
        "unapply template ni\\nx (commit c1, source local), keeping template game-code"
    );
}
