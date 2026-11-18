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
        commit: "c1".to_string(),
    }
}

#[test]
fn a_file_given_back_is_restored_or_removed_as_an_unapply_says() {
    let restored = updated(UpdateChange::Drop);
    let removed = UpdatedFile {
        content: None,
        ..updated(UpdateChange::Drop)
    };
    assert_eq!(TakenOutFile { file: &restored }.change_word(), "restore");
    assert_eq!(TakenOutFile { file: &removed }.change_word(), "remove");
    let modified = updated(UpdateChange::Modify);
    assert_eq!(TakenOutFile { file: &modified }.change_word(), "modify");
}

#[test]
fn a_kept_file_is_no_longer_managed() {
    let kept = updated(UpdateChange::Keep);
    let lines = file_lines(&TakenOutFile { file: &kept }, plain());
    assert_eq!(lines[1].trim(), "kept as it is; no longer managed");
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
