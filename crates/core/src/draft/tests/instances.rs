//! Draft format 3 round-trip, scoped variable edits, bare-name ambiguity, and boundary abuse
//! cases (REQ-014 §11, §15; behaviours `apply-multiple-instances`, `set a draft's value`).

use super::{project_with, stored};
use crate::draft::{read_draft, Draft, DraftError, DraftInstance};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{TemplateInstance, TemplatePin, DRAFT_PATH};

fn inst(template: &str, presets: &[&str]) -> TemplateInstance {
    TemplateInstance::new(template, presets.iter().map(|s| s.to_string()).collect())
}

fn multi_instance_draft() -> Draft {
    let mut claude = DraftInstance::with_presets(
        "agent",
        vec!["claude".to_string()],
        Some(TemplatePin::Commit("c0ffee1".to_string())),
    );
    claude
        .values
        .insert("role".to_string(), "planner".to_string());
    let antigravity = DraftInstance::with_presets("agent", vec!["antigravity".to_string()], None);
    Draft {
        instances: vec![claude, antigravity],
        values: [("team".to_string(), "core".to_string())].into(),
        commit: "c0ffee1".to_string(),
        own: Vec::new(),
    }
}

// catches: draft v3 losing per-instance presets, pins, or scoped values on round-trip.
#[test]
fn draft_v3_round_trips_instances_presets_pins_and_scoped_values() {
    let draft = multi_instance_draft();
    let project = project_with(&draft);
    let text = project.text(DRAFT_PATH).unwrap();

    assert!(text.starts_with("version = 3\n"), "{text}");
    assert!(text.contains("[[instances]]\n"), "{text}");
    assert!(text.contains("presets = [\"claude\"]\n"), "{text}");
    assert!(text.contains("role = \"planner\"\n"), "{text}");
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}

// catches: draft v2 containing v3 `[[instances]]`, draft v3 containing v2 `templates`/`pins`,
// or draft v4 accepted instead of refused.
#[test]
fn draft_refuses_version_mismatched_keys_and_future_versions() {
    let text = project_with(&multi_instance_draft())
        .text(DRAFT_PATH)
        .unwrap();

    let v2_with_instances = text.replacen("version = 3", "version = 2", 1);
    let project = MemoryProject::default().with_file(DRAFT_PATH, &v2_with_instances);
    assert_eq!(
        read_draft(&project).unwrap_err(),
        DraftError::NeedsVersion {
            key: "instances",
            version: 3,
        }
    );

    let v3_with_templates = "version = 3\ncommit = \"c1\"\ntemplates = [\"a\"]\n";
    let project = MemoryProject::default().with_file(DRAFT_PATH, v3_with_templates);
    assert_eq!(
        read_draft(&project).unwrap_err(),
        DraftError::KeyReplaced {
            key: "templates",
            by: "instances",
            version: 3,
        }
    );

    let v4 = "version = 4\ncommit = \"c1\"\n";
    let project = MemoryProject::default().with_file(DRAFT_PATH, v4);
    assert_eq!(
        read_draft(&project).unwrap_err(),
        DraftError::UnsupportedVersion(4)
    );
}

// catches: duplicate `(template, presets)` or hostile preset names accepted in a draft.
#[test]
fn draft_refuses_duplicate_instances_and_hostile_presets_escaped() {
    let mut dup = multi_instance_draft();
    dup.instances[1].presets = vec!["claude".to_string()];
    assert_eq!(
        dup.validate().unwrap_err(),
        DraftError::DuplicateTemplate("agent(claude)".to_string())
    );

    let mut bad = multi_instance_draft();
    bad.instances[0].presets = vec!["bad\u{202e}\x1b[31m".to_string()];
    let msg = bad.validate().unwrap_err().to_string();
    assert!(!msg.contains('\x1b') && !msg.contains('\u{202e}'));
}

// catches: `set_var`, `remove_var`, and `remove_instance` ignoring instance scope or failing to
// refuse ambiguous bare names.
#[test]
fn draft_scoped_edits_and_bare_name_ambiguity_work_across_instances() {
    let mut draft = multi_instance_draft();
    let claude = inst("agent", &["claude"]);
    let antigravity = inst("agent", &["antigravity"]);

    draft
        .set_var(None, "team".to_string(), "platform".to_string())
        .unwrap();
    draft
        .set_var(Some(&antigravity), "role".to_string(), "worker".to_string())
        .unwrap();
    assert_eq!(draft.values["team"], "platform");
    assert_eq!(draft.instances[0].values["role"], "planner");
    assert_eq!(draft.instances[1].values["role"], "worker");

    assert!(matches!(
        draft.set_var(
            Some(&TemplateInstance::plain("agent")),
            "k".into(),
            "v".into()
        ),
        Err(DraftError::Ambiguous(_))
    ));
    assert!(matches!(
        draft.remove_template("agent"),
        Err(DraftError::Ambiguous(_))
    ));

    assert!(draft.remove_var(Some(&claude), "role").unwrap());
    assert!(!draft.instances[0].values.contains_key("role"));
    draft.remove_instance(&claude).unwrap();
    assert_eq!(draft.template_labels(), ["agent(antigravity)"]);

    let mut project = MemoryProject::default();
    stored(&mut project, &draft);
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}
