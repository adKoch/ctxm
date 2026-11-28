use ctxm_core::history::{AppliedTemplate, TemplatePin};
use ctxm_core::library::Version;

use super::pins_told;

fn at(name: &str, pin: TemplatePin) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        pin,
    }
}

fn commit(id: &str) -> TemplatePin {
    TemplatePin::Commit(id.to_string())
}

// catches: a whole held at several pins is said to be all at one commit.
#[test]
fn templates_at_the_one_commit_are_all_at_it_and_others_name_their_pins() {
    let same = [at("a", commit("c1")), at("b", commit("c1"))];
    assert_eq!(pins_told(&same, "c1"), "all at commit c1");
    let version = TemplatePin::Version {
        version: Version::parse("2.0").unwrap(),
        commit: "c0".to_string(),
    };
    let mixed = [at("a", version), at("b", commit("c1"))];
    assert_eq!(
        pins_told(&mixed, "c1"),
        "each at its pin (a@2.0; b commit c1)"
    );
}
