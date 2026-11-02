use ctxm_core::apply::CodeRisk;

use super::{added_records, added_summary, Added};

fn hostile() -> Added<'static> {
    Added {
        template: "no\ttes",
        fragment: "no\ttes/a\nb.sh",
        target: ".envrc",
        merge_type: "replace",
        render: true,
        executable: true,
        risks: &[CodeRisk::Executable, CodeRisk::Envrc],
    }
}

#[test]
fn records_escape_every_field_and_mark_each_reason_before_stored() {
    let records = added_records(&hostile(), "abc");
    let expected = [
        "added\tno\\ttes/a\\nb.sh\t.envrc\treplace\trendered\texecutable",
        "mark\t.envrc\texecutable",
        "mark\t.envrc\tenvrc",
        "stored\tno\\ttes\tchanged\tabc",
    ];
    assert_eq!(records, expected);
}

#[test]
fn the_summary_names_rendering_and_the_executable_bit() {
    let summary = added_summary(&hostile());
    assert_eq!(
        summary,
        "add        .envrc (replace, rendered, EXECUTABLE) from no\\ttes/a\\nb.sh"
    );
}
