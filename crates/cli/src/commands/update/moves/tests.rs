use clap::Parser;
use ctxm_core::library::Version;

use super::*;
use crate::cli::{Cli, Command};

fn arguments(words: &[&str]) -> UpdateArguments {
    let line = [&["ctxm", "update"], words].concat();
    match Cli::try_parse_from(line).unwrap().command {
        Command::Update(arguments) => arguments,
        _ => unreachable!("an update command line"),
    }
}

// catches: a bare `update` moving one template, or an `@<version>` read as part of the name.
#[test]
fn a_bare_update_moves_every_template_and_a_name_moves_one() {
    assert_eq!(Moves::read(&arguments(&[])).unwrap(), Moves::Every);
    let version = Version::parse("2.0").unwrap();
    assert_eq!(
        Moves::read(&arguments(&["coding@2.0"])).unwrap(),
        Moves::One {
            instance: TemplateInstance::plain("coding"),
            to: UpdateTo::Version(version)
        }
    );
}

// catches: apply-with-presets — `-p` or shorthand on `ctxm update` misparsed or accepted without
// a template name.
#[test]
fn presets_select_an_instance_and_require_a_template() {
    let via_flag = Moves::read(&arguments(&["agent", "-p", "claude,rust"])).unwrap();
    assert_eq!(
        via_flag,
        Moves::One {
            instance: TemplateInstance::new("agent", vec!["claude".into(), "rust".into()]),
            to: UpdateTo::Latest,
        }
    );
    let via_shorthand = Moves::read(&arguments(&["agent(claude)"])).unwrap();
    assert_eq!(
        via_shorthand,
        Moves::One {
            instance: TemplateInstance::new("agent", vec!["claude".into()]),
            to: UpdateTo::Latest,
        }
    );
    assert!(Cli::try_parse_from(["ctxm", "update", "-p", "claude"]).is_err());
    assert!(Moves::read(&arguments(&["agent(claude)", "-p", "rust"])).is_err());
}

// catches: a version and a commit both accepted, the plan then following only one of them.
#[test]
fn a_version_and_a_commit_together_are_refused() {
    let both = arguments(&["coding@2.0", "--commit", "abcd"]);
    let refusal = Moves::read(&both).unwrap_err().to_string();
    assert!(refusal.contains("not both"), "{refusal}");
}

// catches: a commit id given without a template, which has no template to pin.
#[test]
fn a_commit_needs_a_template() {
    let line = ["ctxm", "update", "--commit", "abcd"];
    assert!(Cli::try_parse_from(line).is_err());
}
