//! Read through axum's `Query`, the reader the server uses, so the value rules are its own.

use axum::extract::Query;
use axum::http::Uri;
use serde::Deserialize;

use super::{Classified, QueryFailure};

#[derive(Deserialize, Debug, PartialEq)]
struct Named {
    project: String,
    template: String,
    #[serde(rename = "file")]
    path: Option<String>,
    line: Option<u32>,
}

/// `query` read as the server reads a query into `Named`.
fn read(query: &str) -> Result<Named, QueryFailure> {
    let target: Uri = format!("/?{query}").parse().expect("a target");
    match Query::<Classified<Named>>::try_from_uri(&target) {
        Ok(Query(Classified(read))) => read,
        Err(_) => Err(QueryFailure::Unreadable),
    }
}

/// catches: a required field left out not being named, or another field named in its place.
#[test]
fn the_first_required_field_left_out_is_named_in_the_types_order() {
    assert_eq!(read(""), Err(QueryFailure::Missing("project")));
    assert_eq!(read("project=x"), Err(QueryFailure::Missing("template")));
    assert_eq!(read("template=x"), Err(QueryFailure::Missing("project")));
}

/// catches: a given optional or typed field read by other rules than the query's reader, so a
/// required field left out beside it is refused as an unreadable value (`?file=a` on a diff).
#[test]
fn a_required_field_left_out_is_named_beside_given_optional_and_typed_fields() {
    assert_eq!(read("file=a"), Err(QueryFailure::Missing("project")));
    assert_eq!(read("line=3"), Err(QueryFailure::Missing("project")));
    assert_eq!(
        read("project=x&file=a&line=3"),
        Err(QueryFailure::Missing("template"))
    );
}

/// catches: a missing field named where the reader met a value it cannot read first, so the
/// refusal changes from v0.8.0's.
#[test]
fn a_value_the_reader_cannot_read_wins_over_a_missing_field() {
    assert_eq!(read("line=x"), Err(QueryFailure::Unreadable));
    assert_eq!(read("project=x&line=-1"), Err(QueryFailure::Unreadable));
}

/// catches: a complete query refused, an optional field counted as missing, or a renamed one not
/// read under the name the query uses.
#[test]
fn a_complete_query_is_read_with_its_optional_fields_or_without_them() {
    let given = read("project=p&template=t&file=f&line=3");
    let named = |path: Option<&str>, line| Named {
        project: "p".to_string(),
        template: "t".to_string(),
        path: path.map(str::to_string),
        line,
    };
    assert_eq!(given, Ok(named(Some("f"), Some(3))));
    assert_eq!(read("project=p&template=t"), Ok(named(None, None)));
}
