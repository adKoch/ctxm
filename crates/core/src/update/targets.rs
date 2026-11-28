//! The pin each template of the project has after an update (REQ-010 A1.3, A1.4, h, j; D7/Q1 c).
//! A template moved to its latest version records that version with the commit its release
//! names; one never released is pinned to the commit the library is opened at; one moved to a
//! commit records the commit's full id. A template that is not moved keeps its pin. Every
//! recorded version pin, of a template that moves or stays, must still be what its release
//! names before anything is chosen: a moved or deleted tag is refused, never followed.

use std::fmt;

use crate::history::{check_version_pins, AppliedTemplate, History, TemplatePin};
use crate::library::{
    escaped, Library, LibraryError, OpenCommitError, Release, Releases, TemplateName,
    TemplateReference, Version,
};

use super::{ScopedUpdate, UpdateError, UpdateTo};

/// A template moved to an older version than the one it was at (REQ-010 h).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Downgrade {
    pub template: String,
    pub from: Version,
    pub to: Version,
}

impl fmt::Display for Downgrade {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "template `{}` goes down from version {} to version {}",
            escaped(&self.template),
            self.from,
            self.to
        )
    }
}

/// The project's templates in order with the pins the update records, and the moves to an older
/// version among them.
#[derive(Debug, Clone, Default)]
pub(crate) struct Chosen {
    pub pins: Vec<AppliedTemplate>,
    pub downgrades: Vec<Downgrade>,
}

/// The pins `scoped` records for the templates of `before`. Every version pin recorded must
/// still name the commit its release names (`check_version_pins`, REQ-010 §3): one that stays is
/// read there, and one that moves is where its move starts, so a downgrade is told from it.
pub(super) fn choose(
    library: Library<'_>,
    before: &History,
    scoped: &ScopedUpdate,
) -> Result<Chosen, UpdateError> {
    check_version_pins(library.releases, &before.templates)?;
    let mover = Mover {
        library,
        opened: scoped.request.commit,
    };
    let mut chosen = Chosen::default();
    for template in &before.templates {
        match scoped.destination_of(&template.name) {
            Some(to) => chosen.move_to(&mover, template, &to)?,
            None => chosen.pins.push(template.clone()),
        }
    }
    Ok(chosen)
}

/// The library an update is planned in: its releases, and the commit it is opened at.
struct Mover<'a> {
    library: Library<'a>,
    opened: &'a str,
}

impl Chosen {
    fn move_to(
        &mut self,
        mover: &Mover<'_>,
        template: &AppliedTemplate,
        to: &UpdateTo,
    ) -> Result<(), UpdateError> {
        let name = TemplateName::parse(&template.name)?;
        let releases = Releases::of_template(mover.library.releases, &name)?;
        let pin = match to {
            UpdateTo::Latest => latest_pin(&releases, mover.opened),
            UpdateTo::Version(version) => version_pin(&releases, &template.name, version)?,
            UpdateTo::Commit(text) => commit_pin(mover.library, text)?,
        };
        self.downgrades.extend(downgrade(&releases, template, &pin));
        self.pins.push(AppliedTemplate {
            pin,
            ..template.clone()
        });
        Ok(())
    }
}

fn latest_pin(releases: &Releases, library_commit: &str) -> TemplatePin {
    match releases.latest() {
        Some(release) => pinned_to(release),
        None => TemplatePin::Commit(library_commit.to_string()),
    }
}

fn pinned_to(release: &Release) -> TemplatePin {
    TemplatePin::Version {
        version: release.version.clone(),
        commit: release.commit.clone(),
    }
}

fn version_pin(
    releases: &Releases,
    template: &str,
    version: &Version,
) -> Result<TemplatePin, UpdateError> {
    match releases.find(version) {
        Some(release) => Ok(pinned_to(release)),
        None => Err(LibraryError::UnknownVersion {
            reference: TemplateReference::at(template, version.clone())?,
            linked_from: None,
        }
        .into()),
    }
}

/// The commit `text` names, by its full id: a branch, a tag or a revision names none.
fn commit_pin(library: Library<'_>, text: &str) -> Result<TemplatePin, UpdateError> {
    match library.releases.open_commit(text) {
        Ok(Some(opened)) => Ok(TemplatePin::Commit(opened.commit)),
        Ok(None) => Err(UpdateError::UnknownCommit(text.to_string())),
        Err(OpenCommitError::Store(error)) => Err(error.into()),
        Err(ambiguous) => Err(UpdateError::Commit(ambiguous)),
    }
}

/// The move from `template`'s version to the older version `pin` names, if it is one; a move
/// from or to a commit pin names no order.
fn downgrade(
    releases: &Releases,
    template: &AppliedTemplate,
    pin: &TemplatePin,
) -> Option<Downgrade> {
    let (from, to) = (template.pin.version()?, pin.version()?);
    let place = |version: &Version| {
        let mut listed = releases.latest_first().iter();
        listed.position(|release| &release.version == version)
    };
    (place(to)? > place(from)?).then(|| Downgrade {
        template: template.name.clone(),
        from: from.clone(),
        to: to.clone(),
    })
}
