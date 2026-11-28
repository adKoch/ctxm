//! A draft's preview and its apply plan carry the clash warning of the templates the draft
//! reads at its pins (REQ-010 d).

use crate::draft::{plan_draft, preview_draft, Draft, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::plan_clash_support::{builtins, library, opened, read_groups, released};

fn clashing_draft() -> (
    crate::library::tests::two_versions_support::TwoVersions,
    Draft,
) {
    let library = library();
    let pins = ["python", "godot"].map(|name| {
        let applied = released(&library, name, "1.0");
        (name.to_string(), applied.pin)
    });
    let draft = Draft {
        templates: vec!["python".to_string(), "godot".to_string()],
        pins: pins.into(),
        commit: opened(&library),
        ..Draft::default()
    };
    (library, draft)
}

// catches: a draft's preview or apply plan without the warning for two versions its templates
// read at the pins the draft holds, or a preview that says other than the plan it previews.
#[test]
fn a_draft_preview_and_its_plan_warn_of_the_same_clash() {
    let (library, draft) = clashing_draft();
    let (project, project_builtins) = (MemoryProject::default(), builtins());
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: &draft.commit,
        project: &project_builtins,
    };

    let preview = preview_draft(library.library(), &project, &request).unwrap();
    let planned = plan_draft(library.library(), &project, &request).unwrap();

    let [group] = read_groups(&preview.clashes) else {
        panic!("one pair of pins: {:?}", preview.clashes)
    };
    assert_eq!(group.replaced, library.pin("coding", "2.0"));
    assert_eq!(group.used, library.pin("coding", "3.0"));
    assert_eq!(&preview.clashes, planned.plan().clashes());
}
