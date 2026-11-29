use serde::Deserialize;

use super::first_missing_field;

#[derive(Deserialize)]
#[allow(dead_code)]
struct Named {
    project: String,
    template: String,
    #[serde(rename = "file")]
    path: Option<String>,
}

fn given(names: &[&str]) -> Vec<(String, String)> {
    names
        .iter()
        .map(|n| (n.to_string(), "x".to_string()))
        .collect()
}

/// catches: a required field left out not being named, or an optional one being named, so a
/// missing field is refused as an unreadable value or not at all.
#[test]
fn the_first_required_field_left_out_is_named_in_the_types_order() {
    assert_eq!(first_missing_field::<Named>(&given(&[])), Some("project"));
    assert_eq!(
        first_missing_field::<Named>(&given(&["project"])),
        Some("template")
    );
    assert_eq!(
        first_missing_field::<Named>(&given(&["template"])),
        Some("project")
    );
}

/// catches: an optional field counted as missing, or a complete query reported as missing.
#[test]
fn a_query_with_every_required_field_misses_none() {
    assert_eq!(
        first_missing_field::<Named>(&given(&["project", "template"])),
        None
    );
}
