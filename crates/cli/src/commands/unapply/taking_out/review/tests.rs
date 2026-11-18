use super::*;

use ctxm_core::history::ManagedFile;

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

fn managing_nix_md() -> History {
    let file = ManagedFile {
        path: "nix.md".to_string(),
        templates: vec!["nix".to_string()],
        merge_type: MergeType::Replace,
        executable: false,
        has_base: true,
        base_executable: Some(false),
        conflicted: false,
    };
    History {
        files: vec![file],
        ..History::default()
    }
}

#[test]
fn a_file_given_back_is_restored_or_removed_as_an_unapply_says() {
    let restored = updated(UpdateChange::Drop);
    let removed = UpdatedFile {
        content: None,
        ..updated(UpdateChange::Drop)
    };
    let after = History::default();
    assert_eq!(told(&restored, &after).change_word(), "restore");
    assert_eq!(told(&removed, &after).change_word(), "remove");
    let modified = updated(UpdateChange::Modify);
    assert_eq!(told(&modified, &after).change_word(), "modify");
}

#[test]
fn a_kept_file_says_whether_its_original_stays() {
    let kept = updated(UpdateChange::Keep);
    let held = file_lines(&told(&kept, &managing_nix_md()), plain());
    let released = file_lines(&told(&kept, &History::default()), plain());
    assert_eq!(
        held[1].trim(),
        "kept as it is; its original stays in .ctxm/"
    );
    assert_eq!(released[1].trim(), "kept as it is; no longer managed");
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
