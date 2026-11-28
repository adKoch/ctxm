//! The records of the versions (D4): what the library's status and a project's status warn of,
//! and the versions of a template that `show` lists. The human lines are the core's
//! (`LibraryWarning`'s and `ProjectWarning`'s words) and `commands/templates.rs`'s.

use ctxm_core::library::{
    ClashGroup, LayerPin, LibraryWarning, PlanClashes, Release, Releases, Remedy,
};
use ctxm_core::status::ProjectWarning;

use super::record;

/// `library-warning <word> <template> [<field>...]`: one finding of `library status`. The word
/// is `unreleased`, `unversioned`, `links-older` or `unreadable`; the trailing fields follow it:
/// - `unversioned`: the latest version the template has, then how it differs from it
///   (`ChangeSinceLatest`'s word: `edited` or `newer-links`);
/// - `links-older`: the template linked, the version linked, its latest version;
/// - `unreadable`: why the status could not read the template, the core's message with its names
///   unescaped (`LibraryError::raw_message`), so `record` escapes it once, as every field.
pub fn library_warning(warning: &LibraryWarning) -> String {
    let mut fields = vec![warning.name().to_string(), template_of(warning).to_string()];
    fields.extend(details(warning));
    let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
    record("library-warning", &fields)
}

/// The `version` records `show` ends with: one per release of the template, the latest first.
pub fn versions(template: &str, releases: &Releases) -> Vec<String> {
    releases
        .latest_first()
        .iter()
        .map(|release| version(template, release))
        .collect()
}

/// `version <template> <version> <commit> <released at, in seconds since the Unix epoch>`.
fn version(template: &str, release: &Release) -> String {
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
        LibraryWarning::Unversioned { latest, change, .. } => {
            vec![latest.to_string(), change.name().to_string()]
        }
        LibraryWarning::LinksOlder {
            linked,
            links,
            latest,
            ..
        } => vec![linked.clone(), links.to_string(), latest.to_string()],
        LibraryWarning::Unreadable { error, .. } => vec![error.raw_message()],
    }
}

/// `version-warning <word> <template> [<field>...]`: one version fact of `status`. The word is
/// `newer-version`, `links-older` or `unreleased`; the trailing fields follow it:
/// - `newer-version`: the version pinned, the latest version;
/// - `links-older`: the template linked, the version linked, its latest version;
/// - `unreleased`: the commit the project uses the template at.
pub fn version_warning(warning: &ProjectWarning) -> String {
    let (template, details) = match warning {
        ProjectWarning::Unreleased { template, commit } => (template, vec![commit.clone()]),
        ProjectWarning::NewerVersion {
            template,
            pinned,
            latest,
        } => (template, vec![pinned.to_string(), latest.to_string()]),
        ProjectWarning::LinksOlder {
            template,
            linked,
            links,
            latest,
        } => (
            template,
            vec![linked.clone(), links.to_string(), latest.to_string()],
        ),
    };
    let mut fields = vec![warning.name(), template];
    fields.extend(details.iter().map(String::as_str));
    record("version-warning", &fields)
}

/// `clash <template> <replaced word> <replaced pin> <used word> <used pin> <remedy release>
/// <remedy links> [<fragment> <target>]...`: two pins of one template writing the entries that
/// follow, in pairs. The pin words are `version`, `commit` or `now`; a pin is its version, its
/// commit or empty for `now`. The remedy fields are empty when no release removes the clash.
pub fn clash(group: &ClashGroup) -> String {
    let replaced = pin_fields(&group.replaced);
    let used = pin_fields(&group.used);
    let remedy = remedy_fields(group.removed_by.as_ref());
    let mut fields = vec![group.template.as_str()];
    fields.extend(
        replaced
            .iter()
            .chain(&used)
            .chain(&remedy)
            .map(String::as_str),
    );
    for entry in &group.entries {
        fields.extend([entry.fragment.as_str(), entry.target.as_str()]);
    }
    record("clash", &fields)
}

fn pin_fields(pin: &LayerPin) -> [String; 2] {
    let value = match pin {
        LayerPin::Version(release) => release.version.to_string(),
        LayerPin::Commit(commit) => commit.clone(),
        LayerPin::Now => String::new(),
    };
    [pin.name().to_string(), value]
}

fn remedy_fields(remedy: Option<&Remedy>) -> [String; 2] {
    match remedy {
        Some(remedy) => [remedy.release.to_string(), remedy.links.to_string()],
        None => [String::new(), String::new()],
    }
}

/// The `clash` records of a plan's review, one per group in the plan's order; none when the
/// plan's clashes could not be read (the review says so in a note).
pub fn plan_clashes(clashes: &PlanClashes) -> Vec<String> {
    match clashes {
        PlanClashes::Read(groups) => groups.iter().map(clash).collect(),
        PlanClashes::Unread(_) => Vec::new(),
    }
}
