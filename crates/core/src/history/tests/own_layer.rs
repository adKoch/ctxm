//! Lock format 6 and `.ctxm/own.toml` (TSK-167, REQ-009 §2a.8): a file names the own layer by
//! its mark after its templates, and the layer's fragments are kept in `.ctxm/` byte for byte.

use super::applied_history;
use super::memory_files::MemoryProject;
use crate::draft::OwnFragment;
use crate::history::{
    compose_own_layer, own_layer_content_path, parse_lock, read_own_layer, render_lock, FileChange,
    History, HistoryError, ProjectFiles, WritePlan, OWN_LAYER_PATH,
};

/// `applied_history` with the own layer on CLAUDE.md, after `go`.
fn with_own_part() -> History {
    let mut history = applied_history();
    history.files[1].templates.push(".".to_string());
    history
}

fn fragment(target: &str, content: &[u8]) -> OwnFragment {
    OwnFragment {
        target: target.to_string(),
        merge_type: None,
        render: false,
        content: content.to_vec(),
    }
}

fn stored(own: &[OwnFragment]) -> MemoryProject {
    let mut project = MemoryProject::default();
    let changes = compose_own_layer(&project, own).unwrap();
    project
        .write_all(&WritePlan::new(changes).unwrap())
        .unwrap();
    project
}

#[test]
fn a_file_of_the_own_layer_reads_back_with_its_mark_last() {
    let history = with_own_part();

    let read = parse_lock(&render_lock(&history).unwrap()).unwrap();

    assert_eq!(read.file("CLAUDE.md").unwrap().templates, ["go", "."]);
}

#[test]
fn the_own_layers_mark_is_refused_before_format_6_and_before_a_template() {
    let older = render_lock(&with_own_part())
        .unwrap()
        .replace("version = 8", "version = 5");
    let mut first = with_own_part();
    first.files[1].templates.reverse();

    let older = parse_lock(&older).unwrap_err();
    let first = render_lock(&first).unwrap_err();

    assert!(matches!(
        &older,
        HistoryError::NeedsVersion { version: 6, .. }
    ));
    assert!(
        matches!(first, HistoryError::Inconsistent { .. }),
        "{first:?}"
    );
}

#[test]
fn an_own_layer_reads_back_byte_for_byte_in_its_order() {
    let own = [
        fragment("z.md", b"\xEF\xBB\xBFlast\r\n"),
        fragment("a.md", b"first"),
    ];

    let project = stored(&own);

    assert_eq!(read_own_layer(&project, &History::default()).unwrap(), own);
}

#[test]
fn an_own_fragment_whose_content_is_missing_is_a_broken_history() {
    let mut project = stored(&[fragment("a.md", b"first")]);
    let removal = vec![FileChange::remove(&own_layer_content_path("a.md"))];
    project
        .write_all(&WritePlan::new(removal).unwrap())
        .unwrap();

    let error = read_own_layer(&project, &History::default()).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::MissingCopy { copy: "own", .. }
    ));
}

#[test]
fn an_own_layer_of_another_version_or_inside_ctxm_is_refused() {
    let newer = "version = 2\n";
    let inside = "version = 1\n\n[[own]]\ntarget = \".CTXM/ctxm.lock\"\n";

    for text in [newer, inside] {
        let project = MemoryProject::default().with_file(OWN_LAYER_PATH, text);

        assert!(
            read_own_layer(&project, &History::default()).is_err(),
            "{text}"
        );
    }
}

#[test]
fn an_empty_own_layer_removes_the_stored_one() {
    let mut project = stored(&[fragment("a.md", b"first")]);

    let changes = compose_own_layer(&project, &[]).unwrap();
    project
        .write_all(&WritePlan::new(changes).unwrap())
        .unwrap();

    assert_eq!(project.text(OWN_LAYER_PATH), None);
    assert_eq!(project.text(&own_layer_content_path("a.md")), None);
}
