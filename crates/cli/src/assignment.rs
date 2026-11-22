//! The `NAME=VALUE` argument that `apply --var`, `update --var` and `draft set-var` all take.

/// `name=value`, split at the first `=`; the core checks the name.
pub(crate) fn variable_value(text: &str) -> Result<(String, String), String> {
    match text.split_once('=') {
        Some((name, value)) => Ok((name.to_string(), value.to_string())),
        None => Err("expected NAME=VALUE".to_string()),
    }
}
