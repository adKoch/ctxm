//! Join by copy keeps the executable bit of each source file (TSK-025).

use super::copying::request;
use super::memory_store::MemoryStore;
use crate::library::compose_copy;

fn uses(fragment: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"t/{fragment}\"\n")
}

#[test]
fn a_copied_file_and_a_directory_helper_stay_executable() {
    let template = format!("{}{}", uses("hooks/check.sh"), uses("skills/s"));
    let store = MemoryStore::default()
        .with_template("a", &template)
        .with_directory("hooks")
        .with_fragment_bytes("hooks/check.sh", b"#!/bin/sh")
        .with_executable("hooks/check.sh")
        .with_directory("skills")
        .with_directory("skills/s")
        .with_fragment_bytes("skills/s/SKILL.md", b"skill")
        .with_fragment_bytes("skills/s/run.sh", b"#!/bin/sh")
        .with_executable("skills/s/run.sh");

    let plan = compose_copy(&store, &request("new", &["a"])).unwrap();

    let modes: Vec<_> = plan
        .fragments
        .iter()
        .map(|fragment| (fragment.path.as_str(), fragment.executable))
        .collect();
    assert_eq!(
        modes,
        [
            ("new/hooks/check.sh", true),
            ("new/skills/s/SKILL.md", false),
            ("new/skills/s/run.sh", true),
        ]
    );
}
