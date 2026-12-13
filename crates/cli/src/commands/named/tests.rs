use ctxm_core::apply::ApplyError;
use ctxm_core::library::LibraryError;
use ctxm_core::update::UpdateTo;

use super::*;

fn named(name: &str) -> Named {
    Named {
        instance: TemplateInstance::plain(name),
        to: UpdateTo::Latest,
    }
}

fn unknown(template: &str, linked_from: Option<&str>) -> ApplyError {
    ApplyError::Library(LibraryError::UnknownTemplate {
        template: template.to_string(),
        linked_from: linked_from.map(str::to_string),
    })
}

// catches: the `@` hint opening a refusal about a linked template, or another one, and not only
// the user's own name.
#[test]
fn the_at_sign_hint_leads_only_a_refusal_of_the_name_the_user_gave() {
    let team = named("team@x");

    assert!(team
        .refused(&unknown("team@x", None))
        .to_string()
        .starts_with("`team@x` is read"));
    let linked = team.refused(&unknown("team@x", Some("coding"))).to_string();
    assert!(!linked.contains("is read as one name"), "{linked}");
    let other = team.refused(&unknown("nix", None)).to_string();
    assert!(!other.contains("is read as one name"), "{other}");
}

// catches: the note "nothing was written" glued to the last line of a multi-line refusal, or
// said twice.
#[test]
fn the_note_comes_once_after_the_core_text_on_its_own_line_for_several_lines() {
    let one = planning_refused("", &"cannot plan").to_string();
    assert_eq!(one, "cannot plan; nothing was written");

    let several = planning_refused("", &"rendering failed:\n  first\n  second").to_string();
    assert_eq!(
        several,
        "rendering failed:\n  first\n  second\nnothing was written"
    );
}

// catches: apply-with-presets — preset shorthand, versioned shorthand, or comma/repeated -p flags
// misparsed.
#[test]
fn template_with_presets_parses_shorthand_flags_and_versions() {
    let shorthand = TemplateWithPresets::parse("agent(claude,rust)@1.0", &[]).unwrap();
    assert_eq!(shorthand.reference.to_string(), "agent@1.0");
    assert_eq!(shorthand.presets, vec!["claude", "rust"]);

    let flags =
        TemplateWithPresets::parse("agent", &["claude,rust".to_string(), "extra".to_string()])
            .unwrap();
    assert_eq!(flags.reference.to_string(), "agent");
    assert_eq!(flags.presets, vec!["claude", "rust", "extra"]);
}

// catches: apply-with-presets — combining template(p1) shorthand with -p, malformed parens, or
// empty/duplicate/invalid preset lists accepted.
#[test]
fn template_with_presets_refuses_combined_shorthand_and_invalid_lists() {
    let cases = [
        ("agent(claude)", vec!["rust".to_string()]),
        ("agent()", vec![]),
        ("agent(a,a)", vec![]),
        ("agent(../evil)", vec![]),
        ("agent(claude", vec![]),
        ("agent", vec!["a".to_string(), "a".to_string()]),
        ("agent", vec!["".to_string()]),
        ("agent", vec!["a,".to_string()]),
    ];
    for (text, flags) in cases {
        assert!(
            TemplateWithPresets::parse(text, &flags).is_err(),
            "{text} {flags:?}"
        );
    }
}
