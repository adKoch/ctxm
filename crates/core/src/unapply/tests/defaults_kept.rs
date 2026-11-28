//! The template defaults the lock keeps are for rendered own parts: a history an unapply leaves
//! behind, because it holds a file, keeps them only while a file of the own layer is held too.

use crate::history::{AppliedTemplate, History, ManagedFile, TemplatePin};
use crate::library::OWN_LAYER;
use crate::unapply::remaining::history_after;
use crate::unapply::UnapplyRequest;
use crate::MergeType;

fn held_file(template: &str) -> ManagedFile {
    ManagedFile {
        path: format!("{template}.md"),
        templates: vec![template.to_string()],
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
        base_executable: None,
        conflicted: false,
    }
}

fn holding(template: &str) -> History {
    History {
        templates: vec![AppliedTemplate {
            name: "a".to_string(),
            source: "local".to_string(),
            pin: TemplatePin::Commit("c1c1".to_string()),
        }],
        defaults: [("engine".to_string(), "godot".to_string())].into(),
        files: vec![held_file(template)],
        ..History::default()
    }
}

// catches: an unapply that holds a file of a template keeps `[defaults]` after every rendered own
// part left, so the lock keeps values nothing reads (REQ-011 2C inspection).
#[test]
fn defaults_go_when_no_own_part_is_left() {
    let left = history_after(&holding("a"), UnapplyRequest::Everything, &[]).unwrap();

    assert!(left.defaults.is_empty());
}

// catches: the defaults dropped while a held file still carries an own part, which then could
// not be rendered as it was.
#[test]
fn defaults_stay_while_a_file_of_the_own_layer_is_held() {
    let mut before = holding("a");
    before.files.push(held_file(OWN_LAYER));

    let left = history_after(&before, UnapplyRequest::Everything, &[]).unwrap();

    assert_eq!(left.defaults.len(), 1);
}
