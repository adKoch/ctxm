use ctxm_core::apply::CodeRisk;

use super::{added, stored, Added};

#[test]
fn records_escape_every_field_and_mark_each_reason_before_stored() {
    let entry = Added {
        template: "no\ttes",
        fragment: "no\ttes/a\nb.sh",
        target: ".envrc",
        merge_type: "replace",
        render: true,
        executable: true,
        risks: &[CodeRisk::Executable, CodeRisk::Envrc],
    };
    let expected = [
        "added\tno\\ttes/a\\nb.sh\t.envrc\treplace\trendered\texecutable",
        "mark\t.envrc\texecutable",
        "mark\t.envrc\tenvrc",
        "stored\tno\\ttes\tchanged\tabc",
    ];
    assert_eq!(added(&entry, "abc"), expected);
}

#[test]
fn a_created_template_is_one_stored_record() {
    assert_eq!(
        stored("notes", "created", "abc"),
        "stored\tnotes\tcreated\tabc"
    );
}
