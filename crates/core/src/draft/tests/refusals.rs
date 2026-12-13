//! What a draft may not say, refused on store and on read with an error naming the part.

use super::{game_draft, own, project_with};
use crate::draft::{compose_draft, read_draft, DraftError};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{own_fragment_path, DRAFT_PATH};
use crate::library::PathProblem;

/// The stored `game_draft` with its text edited by hand, its content file kept.
fn read_edited(from: &str, to: &str) -> DraftError {
    let stored = project_with(&game_draft());
    let text = stored.text(DRAFT_PATH).unwrap().replacen(from, to, 1);
    let content = String::from_utf8_lossy(super::CLAUDE_SECTION).to_string();
    let project = MemoryProject::default()
        .with_file(DRAFT_PATH, &text)
        .with_file(&own_fragment_path("CLAUDE.md"), &content);
    read_draft(&project).unwrap_err()
}

fn refused_target(target: &str) -> DraftError {
    let mut draft = game_draft();
    draft.own.push(own(target, b"x"));
    let on_store = compose_draft(&MemoryProject::default(), &draft).unwrap_err();
    let added = format!("render = true\n\n[[own]]\ntarget = {target:?}\nrender = true");
    let on_read = read_edited("render = true", &added);
    assert_eq!(on_store, on_read);
    on_store
}

#[test]
fn a_target_outside_the_project_is_refused_naming_it() {
    let error = refused_target("../CLAUDE.md");
    let problem = PathProblem::LeavesProject;
    let target = "../CLAUDE.md".to_string();
    assert_eq!(error, DraftError::UnsafeTarget { target, problem });
    assert!(error.to_string().contains("`../CLAUDE.md`"), "{error}");
}

#[test]
fn an_absolute_target_is_refused() {
    let error = refused_target("/etc/passwd");
    assert!(matches!(
        error,
        DraftError::UnsafeTarget {
            problem: PathProblem::Absolute,
            ..
        }
    ));
}

#[test]
fn a_target_inside_ctxm_is_refused_naming_it_whatever_its_case() {
    for target in [".ctxm/ctxm.lock", ".CTXM/draft/draft.toml"] {
        let error = refused_target(target);
        assert_eq!(
            error,
            DraftError::TargetInsideHistoryFolder(target.to_string())
        );
        assert!(error.to_string().contains(target), "{error}");
    }
}

#[test]
fn two_fragments_for_one_file_with_case_ignored_are_refused() {
    let error = refused_target("claude.md");
    assert_eq!(error, DraftError::DuplicateTarget("claude.md".to_string()));
}

#[test]
fn a_target_that_is_the_folder_of_another_is_refused() {
    let error = refused_target("CLAUDE.md/inner.md");
    assert!(matches!(error, DraftError::TargetIsFolder(_)), "{error:?}");
}

#[test]
fn a_template_named_twice_is_refused_naming_it() {
    let mut draft = game_draft();
    draft
        .instances
        .push(crate::draft::DraftInstance::plain("nix", None));
    let on_store = compose_draft(&MemoryProject::default(), &draft).unwrap_err();
    let on_read = read_edited(r#""game-code"]"#, r#""game-code", "nix"]"#);
    assert_eq!(on_store, on_read);
    assert_eq!(on_store, DraftError::DuplicateTemplate("nix".to_string()));
    assert!(
        on_store.to_string().contains("`nix` is listed twice"),
        "{on_store}"
    );
}

#[test]
fn an_unknown_merge_type_is_refused_naming_the_fragment() {
    let error = read_edited("markdown-merge", "markdown-mix");
    let target = "CLAUDE.md".to_string();
    let merge_type = "markdown-mix".to_string();
    assert_eq!(error, DraftError::UnknownMergeType { target, merge_type });
}

#[test]
fn an_empty_commit_is_refused() {
    let error = read_edited("0123abc", "");
    assert_eq!(error, DraftError::InvalidCommit(String::new()));
}

#[test]
fn a_newer_format_version_is_named_as_such() {
    let error = read_edited("version = 1", "version = 4\nnew_key = true");
    assert_eq!(error, DraftError::UnsupportedVersion(4));
}

#[test]
fn an_unknown_key_is_refused_as_unreadable() {
    let error = read_edited("render = true", "render = true\nexecutable = true");
    assert!(matches!(error, DraftError::Unreadable(_)), "{error:?}");
}

#[test]
fn a_fragment_whose_content_is_missing_is_refused_naming_it() {
    let stored = project_with(&game_draft());
    let text = stored.text(DRAFT_PATH).unwrap();
    let project = MemoryProject::default().with_file(DRAFT_PATH, &text);
    let error = read_draft(&project).unwrap_err();
    assert_eq!(error, DraftError::MissingContent("CLAUDE.md".to_string()));
}
