//! Lock format 9 round-trip and boundary abuse cases (REQ-014 §14; behaviour `apply-multiple-instances`).

use std::collections::BTreeMap;

use super::{applied_history, as_older_format};
use crate::history::{
    parse_lock, render_lock, AppliedTemplate, History, HistoryError, ManagedFile, TemplatePin,
};
use crate::MergeType;

fn multi_instance_history() -> History {
    let claude = AppliedTemplate {
        name: "agent".to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c0ffee1".to_string()),
        presets: vec!["claude".to_string()],
        values: [("role".to_string(), "planner".to_string())].into(),
    };
    let antigravity = AppliedTemplate {
        name: "agent".to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c0ffee1".to_string()),
        presets: vec!["antigravity".to_string()],
        values: BTreeMap::new(),
    };
    History {
        templates: vec![claude, antigravity],
        values: [("team".to_string(), "core".to_string())].into(),
        defaults: BTreeMap::new(),
        files: vec![ManagedFile {
            path: ".gitignore".to_string(),
            templates: vec![
                "agent(claude)".to_string(),
                "agent(antigravity)".to_string(),
            ],
            merge_type: MergeType::AppendUnique,
            executable: false,
            has_base: false,
            base_executable: None,
            conflicted: false,
        }],
        folders: Vec::new(),
    }
}

// catches: lock v9 dropping `ctxm_version`, per-instance `presets`, instance `values`, or
// canonical instance labels in `[[files]].templates` on save/read.
#[test]
fn lock_v9_round_trips_ctxm_version_presets_scoped_values_and_instance_labels() {
    let history = multi_instance_history();
    let text = render_lock(&history).unwrap();

    assert!(text.starts_with("version = 9\n"), "{text}");
    let expected_ver = format!("ctxm_version = \"{}\"\n", env!("CARGO_PKG_VERSION"));
    assert!(text.contains(&expected_ver), "{text}");
    assert!(text.contains("presets = [\"claude\"]\n"), "{text}");
    assert!(text.contains("role = \"planner\"\n"), "{text}");
    assert!(
        text.contains("templates = [\"agent(claude)\", \"agent(antigravity)\"]\n"),
        "{text}"
    );
    assert_eq!(parse_lock(&text).unwrap(), history);
}

// catches: lock v8 containing v9 keys (`ctxm_version`, `presets`, `[[templates]].values`) being
// accepted instead of refused as `NeedsVersion { version: 9 }`.
#[test]
fn lock_v8_with_v9_fields_is_refused_as_needs_version_9() {
    let plain_v9 = render_lock(&applied_history()).unwrap();
    let v8_with_ctxm = plain_v9.replace("version = 9", "version = 8");
    assert_eq!(
        parse_lock(&v8_with_ctxm).unwrap_err(),
        HistoryError::NeedsVersion {
            key: "ctxm_version",
            version: 9,
        }
    );

    let v8_with_presets = as_older_format(&render_lock(&multi_instance_history()).unwrap(), 8);
    assert_eq!(
        parse_lock(&v8_with_presets).unwrap_err(),
        HistoryError::NeedsVersion {
            key: "presets",
            version: 9,
        }
    );

    let mut scoped_only = applied_history();
    scoped_only.templates[0]
        .values
        .insert("k".to_string(), "v".to_string());
    let v8_with_values = as_older_format(&render_lock(&scoped_only).unwrap(), 8);
    assert_eq!(
        parse_lock(&v8_with_values).unwrap_err(),
        HistoryError::NeedsVersion {
            key: "values",
            version: 9,
        }
    );
}

// catches: duplicate `(template, presets)` in a lock accepted, or distinct preset orders refused.
#[test]
fn lock_refuses_duplicate_instance_and_allows_distinct_preset_orders() {
    let mut dup = multi_instance_history();
    dup.templates[1].presets = vec!["claude".to_string()];
    assert_eq!(
        render_lock(&dup).unwrap_err(),
        HistoryError::Duplicate {
            kind: "template",
            name: "agent(claude)".to_string(),
        }
    );

    let mut ordered = multi_instance_history();
    ordered.templates[0].presets = vec!["a".to_string(), "b".to_string()];
    ordered.templates[1].presets = vec!["b".to_string(), "a".to_string()];
    ordered.files[0].templates = vec!["agent(a,b)".to_string(), "agent(b,a)".to_string()];
    let text = render_lock(&ordered).unwrap();
    assert_eq!(parse_lock(&text).unwrap(), ordered);
}

// catches: `[[files]].templates` naming an unapplied instance or listing an instance twice.
#[test]
fn lock_refuses_unknown_or_repeated_instance_label_in_files() {
    let mut unknown = multi_instance_history();
    unknown.files[0].templates = vec!["agent".to_string()];
    assert!(matches!(
        render_lock(&unknown).unwrap_err(),
        HistoryError::UnknownTemplate { template, .. } if template == "agent"
    ));

    let mut repeated = multi_instance_history();
    repeated.files[0].templates = vec!["agent(claude)".to_string(), "agent(claude)".to_string()];
    assert!(matches!(
        render_lock(&repeated).unwrap_err(),
        HistoryError::Inconsistent { .. }
    ));
}

// catches: hostile preset names or control/bidi characters in `presets` or `ctxm_version`
// accepted or emitted unescaped in error messages.
#[test]
fn lock_refuses_hostile_presets_and_ctxm_version_with_escaped_errors() {
    let mut bad_preset = multi_instance_history();
    bad_preset.templates[0].presets = vec!["bad\u{202e}\x1b[31m".to_string()];
    let message = render_lock(&bad_preset).unwrap_err().to_string();
    assert!(!message.contains('\x1b') && !message.contains('\u{202e}'));

    let text = render_lock(&applied_history()).unwrap().replace(
        &format!("ctxm_version = \"{}\"", env!("CARGO_PKG_VERSION")),
        "ctxm_version = \"0.9\\u001b[31m\\u202e\"",
    );
    let error = parse_lock(&text).unwrap_err();
    assert!(matches!(error, HistoryError::InvalidCtxmVersion(_)));
    let msg = error.to_string();
    assert!(!msg.contains('\x1b') && !msg.contains('\u{202e}'));
}
