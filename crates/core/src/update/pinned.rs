//! Where each template of a project is read: at the pin the project records for it (REQ-010
//! §2.6), so a template left at a version or a commit is not read as the library is now. Plans
//! and the project's status both list their templates here. In status a commit pin is always
//! resolved to the full lower-case id the store holds, so a hand-written short or capitalised pin
//! is never a second layer. A plan reads a pin spelled as the commit it opened (in any case) as
//! the library it holds, and resolves any other spelling, so there a short pin of the opened
//! commit is a layer of its own.

use crate::history::{AppliedTemplate, TemplatePin};
use crate::library::{full_commit_id, Library, LibraryError, Listed, ReadFrom};

/// `templates` in order, each with the state of the library its pin names. The library is
/// opened at `opened`: a commit pin spelled as `opened`, in any case, is read from it as the
/// caller holds it (`ReadFrom::Now`); a short spelling of the same commit is resolved and read
/// as that commit, a layer apart.
pub(crate) fn listed_at(
    library: Library<'_>,
    templates: &[AppliedTemplate],
    opened: &str,
) -> Result<Vec<Listed>, LibraryError> {
    list(library, templates, Some(opened))
}

/// `templates` in order, each read at its pin. A commit pin is read as that commit even when it
/// is the commit the library is opened at, so a version released there is the same layer
/// (`LayerKey` keys by commit) and the project's clash names a commit, never "now" (A1.4).
pub(crate) fn listed_at_pins(
    library: Library<'_>,
    templates: &[AppliedTemplate],
) -> Result<Vec<Listed>, LibraryError> {
    list(library, templates, None)
}

fn list(
    library: Library<'_>,
    templates: &[AppliedTemplate],
    held: Option<&str>,
) -> Result<Vec<Listed>, LibraryError> {
    let read = |template: &AppliedTemplate| {
        let from = read_from(library, template, held)?;
        Ok(Listed {
            name: template.name.clone(),
            from,
        })
    };
    templates.iter().map(read).collect()
}

/// A version is read at its release even when the release is the held commit: a link to the
/// same version reads it there too, so the two are one layer, never two layers of one version.
fn read_from(
    library: Library<'_>,
    template: &AppliedTemplate,
    held: Option<&str>,
) -> Result<ReadFrom, LibraryError> {
    match &template.pin {
        TemplatePin::Version { version, .. } => {
            ReadFrom::at_version(library.releases, &template.name, version)
        }
        TemplatePin::Commit(commit)
            if held.is_some_and(|held| commit.eq_ignore_ascii_case(held)) =>
        {
            Ok(ReadFrom::Now)
        }
        TemplatePin::Commit(commit) => {
            let full = full_commit_id(library.releases, &template.name, commit)?;
            Ok(ReadFrom::Commit(full))
        }
    }
}
