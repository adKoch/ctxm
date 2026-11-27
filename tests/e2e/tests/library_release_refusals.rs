//! A release the library refuses before anything is written, for a reason any write can have:
//! the user's uncommitted work on the template's `template.toml`, no branch checked out, or a
//! name that is no local template (REQ-010 §2.2; the versions port, `store_release`;
//! `.claude/rules/network-security.md` rules 3 and 13).

use ctxm_core::library::{NewRelease, ReleaseError, TemplateName, WriteError};
use ctxm_e2e::library_repo::manifest_path;
use ctxm_e2e::release_writing::{
    game_linking_coding, manifest_on_disk, planned, refused_writing_nothing,
};
use git2::Oid;

const EDITED: &[u8] = b"# the user's edit, not committed\n";

fn unsaved_game() -> ReleaseError {
    ReleaseError::Write(WriteError::Unsaved(manifest_path("game")))
}

// catches: a release that overwrites the user's uncommitted edit of `template.toml` with the
// released text, or commits over it.
#[test]
fn an_uncommitted_edit_of_the_templates_file_is_refused_and_kept() {
    let library = game_linking_coding();
    let release = planned(&library, "game", "1.0");
    library.write(&manifest_path("game"), EDITED);

    let refused = refused_writing_nothing(&library, &release);

    assert_eq!(refused, unsaved_game());
    assert_eq!(manifest_on_disk(&library, "game").as_bytes(), EDITED);
}

// catches: a staged edit of `template.toml` lost because the disk shows the committed text.
#[test]
fn a_staged_edit_of_the_templates_file_is_refused_and_kept_staged() {
    let library = game_linking_coding();
    let release = planned(&library, "game", "1.0");
    let committed = manifest_on_disk(&library, "game");
    library.write(&manifest_path("game"), EDITED);
    library.stage(&manifest_path("game"));
    library.write(&manifest_path("game"), committed.as_bytes());

    let refused = refused_writing_nothing(&library, &release);

    assert_eq!(refused, unsaved_game());
}

// catches: a release committed on a detached `HEAD`, where it belongs to no branch.
#[test]
fn a_library_without_a_branch_checked_out_is_refused() {
    let library = game_linking_coding();
    let release = planned(&library, "game", "1.0");
    let head = Oid::from_str(&library.head()).expect("an id");
    library
        .repository()
        .set_head_detached(head)
        .expect("detached");

    let refused = refused_writing_nothing(&library, &release);

    assert_eq!(refused, ReleaseError::Write(WriteError::DetachedHead));
}

// catches: a release given for a name the library holds no template of, stored as a new
// template or tagged without one.
#[test]
fn a_release_of_a_template_the_library_lacks_is_refused() {
    let library = game_linking_coding();
    let planned_game = planned(&library, "game", "1.0");
    let release = NewRelease {
        template: TemplateName::parse("ghost").expect("a name"),
        ..planned_game
    };

    let refused = refused_writing_nothing(&library, &release);

    let expected = WriteError::UnknownTemplate("ghost".to_string());
    assert_eq!(refused, ReleaseError::Write(expected));
}
