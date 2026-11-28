use ctxm_core::apply::ApplyError;
use ctxm_core::library::LibraryError;
use ctxm_core::update::UpdateTo;

use super::*;

fn named(name: &str) -> Named {
    Named {
        name: name.to_string(),
        to: UpdateTo::Latest,
    }
}

fn unknown(template: &str, linked_from: Option<&str>) -> ApplyError {
    ApplyError::Library(LibraryError::UnknownTemplate {
        template: template.to_string(),
        linked_from: linked_from.map(str::to_string),
    })
}

fn message(error: CliError) -> String {
    error.to_string()
}

// catches: the `@` hint opening a refusal about a linked template, or another one, and not only
// the user's own name.
#[test]
fn the_at_sign_hint_leads_only_a_refusal_of_the_name_the_user_gave() {
    let team = named("team@x");

    assert!(message(team.refused(&unknown("team@x", None))).starts_with("`team@x` is read"));
    let linked = message(team.refused(&unknown("team@x", Some("coding"))));
    assert!(!linked.contains("is read as one name"), "{linked}");
    let other = message(team.refused(&unknown("nix", None)));
    assert!(!other.contains("is read as one name"), "{other}");
}

// catches: the note "nothing was written" glued to the last line of a multi-line refusal, or
// said twice.
#[test]
fn the_note_comes_once_after_the_core_text_on_its_own_line_for_several_lines() {
    let one = message(planning_refused("", &"cannot plan"));
    assert_eq!(one, "cannot plan; nothing was written");

    let several = message(planning_refused(
        "",
        &"rendering failed:\n  first\n  second",
    ));
    assert_eq!(
        several,
        "rendering failed:\n  first\n  second\nnothing was written"
    );
}
