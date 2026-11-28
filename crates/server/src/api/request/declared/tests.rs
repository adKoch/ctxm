use serde::Deserialize;

use super::declared_fields;

#[derive(Deserialize)]
#[allow(dead_code)]
struct Named {
    project: String,
    #[serde(rename = "file")]
    path: Option<String>,
}

#[derive(Deserialize)]
struct Empty {}

/// catches: a parameter type whose fields are not read, so its declared fields are refused as
/// undeclared, or a renamed one is refused under the name the query uses.
#[test]
fn a_struct_declares_its_fields_by_the_names_a_query_uses() {
    assert_eq!(declared_fields::<Named>(), ["project", "file"]);
    assert!(declared_fields::<Empty>().is_empty());
}
