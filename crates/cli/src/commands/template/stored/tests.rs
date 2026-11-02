use ctxm_core::apply::CodeRisk;

use super::{added_summary, Added};

#[test]
fn the_summary_names_rendering_and_the_executable_bit() {
    let added = Added {
        template: "no\ttes",
        fragment: "no\ttes/a\nb.sh",
        target: ".envrc",
        merge_type: "replace",
        render: true,
        executable: true,
        risks: &[CodeRisk::Executable, CodeRisk::Envrc],
    };
    assert_eq!(
        added_summary(&added),
        "add        .envrc (replace, rendered, EXECUTABLE) from no\\ttes/a\\nb.sh"
    );
}
