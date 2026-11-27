//! The records of the versions (D4): what the library's status warns of, and the versions of a
//! template that `show` lists. The human lines are the core's (`LibraryWarning`'s words) and
//! `commands/templates.rs`'s.

use ctxm_core::library::{LibraryWarning, Release};

use super::record;

/// `library-warning <word> <template> [<field>...]`: one finding of `library status`. The word
/// is `unreleased`, `unversioned`, `links-older` or `unreadable`; the trailing fields follow it:
/// - `unversioned`: the latest version the template has;
/// - `links-older`: the template linked, the version linked, its latest version;
/// - `unreadable`: why the status could not read the template.
///
/// What an `unversioned` template changed (`ChangeSinceLatest`) has no fixed word in the core,
/// so it is not a field.
pub fn library_warning(warning: &LibraryWarning) -> String {
    let mut fields = vec![warning.name().to_string(), template_of(warning).to_string()];
    fields.extend(details(warning));
    let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
    record("library-warning", &fields)
}

/// `version <template> <version> <commit> <released at, in seconds since the Unix epoch>`: one
/// release of the template `show` prints, the latest first.
pub fn version(template: &str, release: &Release) -> String {
    let version = release.version.to_string();
    let released_at = release.released_at.unix_seconds().to_string();
    record(
        "version",
        &[template, &version, &release.commit, &released_at],
    )
}

fn template_of(warning: &LibraryWarning) -> &str {
    match warning {
        LibraryWarning::Unreleased { template }
        | LibraryWarning::Unversioned { template, .. }
        | LibraryWarning::LinksOlder { template, .. }
        | LibraryWarning::Unreadable { template, .. } => template,
    }
}

fn details(warning: &LibraryWarning) -> Vec<String> {
    match warning {
        LibraryWarning::Unreleased { .. } => Vec::new(),
        LibraryWarning::Unversioned { latest, .. } => vec![latest.to_string()],
        LibraryWarning::LinksOlder {
            linked,
            links,
            latest,
            ..
        } => vec![linked.clone(), links.to_string(), latest.to_string()],
        LibraryWarning::Unreadable { error, .. } => vec![error.to_string()],
    }
}
