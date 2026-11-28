use ctxm_core::history::{AppliedTemplate, TemplatePin};
use ctxm_core::library::Version;

use super::{pins_told, read_at};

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

fn mixed() -> [AppliedTemplate; 2] {
    let version = TemplatePin::Version {
        version: Version::parse("2.0").unwrap(),
        commit: "c0".to_string(),
    };
    [at("a", version), at("b", commit("c1"))]
}

// catches: templates all at the planned commit named one by one instead of by that commit.
#[test]
fn templates_at_the_one_commit_are_said_to_be_all_at_it() {
    let same = [at("a", commit("c1")), at("b", commit("c1"))];
    assert_eq!(pins_told(&same, "c1"), "all at commit c1");
}

// catches: a whole held at several pins is said to be all at one commit.
#[test]
fn templates_at_several_pins_name_each_pin() {
    assert_eq!(
        pins_told(&mixed(), "c1"),
        "each at its pin (a@2.0, b (commit c1))"
    );
}

// catches: a whole held only at the planned commit read as `a (commit c1)` instead of `commit c1`.
#[test]
fn a_whole_at_one_commit_is_read_at_that_commit() {
    let same = [at("a", commit("c1"))];
    assert_eq!(read_at(&same, "c1"), "commit c1");
}

// catches: a draft's heading or written line naming only the library commit while a template
// is held at a version, so the version hides which library state is read.
#[test]
fn a_whole_with_a_version_pin_is_read_at_its_pins() {
    assert_eq!(read_at(&mixed(), "c1"), "a@2.0, b (commit c1)");
}
