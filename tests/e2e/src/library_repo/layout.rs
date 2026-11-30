//! Where the library keeps its templates and fragments, as repository paths: the layout spelled
//! once for every test.

/// The library's folder of templates, as a repository path.
pub const TEMPLATES_FOLDER: &str = "local/templates";

/// The library's folder of fragments, as a repository path.
pub const FRAGMENTS_FOLDER: &str = "local/fragments";

/// Where the library keeps a template's files, as a repository path.
pub fn template_folder(template: &str) -> String {
    format!("{TEMPLATES_FOLDER}/{template}")
}

/// Where the library keeps a template's `template.toml`, as a repository path.
pub fn manifest_path(template: &str) -> String {
    format!("{}/template.toml", template_folder(template))
}

/// Where the library keeps a fragment, `path` taken from the fragments folder, as a repository
/// path.
pub fn fragment_path(path: &str) -> String {
    format!("{FRAGMENTS_FOLDER}/{path}")
}
