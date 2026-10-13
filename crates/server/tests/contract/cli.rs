//! What the CLI printed, in the form the replies are compared with.

use std::process::Output;

use ctxm_e2e::cli_sandbox::stdout_of;
use serde_json::Value;

/// The fields of every porcelain record of `kind`, in order (escaped, as printed).
pub fn records(output: &Output, kind: &str) -> Vec<Vec<String>> {
    let stdout = stdout_of(output);
    let fields = stdout.lines().map(|line| line.split('\t'));
    let fields = fields.map(|mut fields| (fields.next().map(str::to_string), fields));
    fields
        .filter(|(first, _)| first.as_deref() == Some(kind))
        .map(|(_, rest)| rest.map(str::to_string).collect())
        .collect()
}

/// The lines printed on stdout.
pub fn lines(output: &Output) -> Vec<String> {
    stdout_of(output).lines().map(str::to_string).collect()
}

/// The `shown` text of `field` in every element of `list`: what the CLI prints for a label.
pub fn shown(list: &Value, field: &str) -> Vec<String> {
    let elements = list.as_array().expect("a list");
    let each = elements.iter().map(|element| &element[field]["shown"]);
    each.map(|text| text.as_str().expect("text").to_string())
        .collect()
}

/// A JSON list of strings.
pub fn strings(list: &Value) -> Vec<String> {
    let elements = list.as_array().expect("a list").iter();
    elements
        .map(|element| element.as_str().expect("text").to_string())
        .collect()
}
