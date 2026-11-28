//! Text ctxm writes into a `template.toml` itself (a link's source, a released version).

/// A name written as a TOML string, so no name can add keys or entries.
pub(super) fn toml_string(text: &str) -> String {
    toml_edit::Value::from(text).to_string()
}
