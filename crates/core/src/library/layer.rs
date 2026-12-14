//! A layer: one template read at one state of the library. What tells two versions of a template
//! side by side (two layers, REQ-010 §2.4a, g) from one template reached twice (a diamond, one
//! layer), for flattening, the lineage and the clash warning alike.
//! The page: `wiki/pages/core/library/versions/two-versions/README.md`.

use std::collections::HashSet;

use super::manifest::TemplateFormat;
use super::reading::ReadFrom;
use super::releases::Release;

/// Which state of the library a layer's template is read at, as a clash warning names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerPin {
    /// The library as the caller opened it, without a version: unreleased work for a template
    /// shown on its own, a project's commit pin for its plans (the project records that commit).
    Now,
    /// A released version of the template, named by a link (`coding@2.0`).
    Version(Release),
    /// A commit: the one a project pinned the template to, or the commit of another template's
    /// release, which the template was reached inside by a link without a version.
    Commit(String),
}

impl LayerPin {
    /// The pin of `template` read at `from`.
    pub(crate) fn of(template: &str, from: &ReadFrom) -> Self {
        match from {
            ReadFrom::Now => Self::Now,
            ReadFrom::Release { reference, release } if reference.name() == template => {
                Self::Version(release.clone())
            }
            ReadFrom::Release { release, .. } => Self::Commit(release.commit.clone()),
            ReadFrom::Commit(commit) => Self::Commit(commit.clone()),
        }
    }

    /// The release read, for a version; `None` for any other pin.
    pub fn release(&self) -> Option<&Release> {
        match self {
            Self::Version(release) => Some(release),
            Self::Now | Self::Commit(_) => None,
        }
    }

    /// The commit the template is read at; `None` for the library as the caller opened it.
    pub fn commit(&self) -> Option<&str> {
        match self {
            Self::Now => None,
            Self::Version(release) => Some(&release.commit),
            Self::Commit(commit) => Some(commit),
        }
    }
}

/// A template at the state it is read: two links reaching one key are a diamond, one layer.
/// Two pins naming one commit read the same files, so they are one layer too, named by the pin
/// met first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LayerKey {
    template: String,
    commit: Option<String>,
}

impl LayerKey {
    pub(crate) fn of(template: &str, from: &ReadFrom) -> Self {
        Self::at(template, &LayerPin::of(template, from))
    }

    fn at(template: &str, pin: &LayerPin) -> Self {
        Self {
            template: template.to_string(),
            commit: pin.commit().map(str::to_string),
        }
    }
}

/// The fragment and target of an entry: what makes two entries the same (REQ-010 k).
pub(crate) type EntryKey = (String, String);

/// One layer as a flattening read it, for the clash warning: the template, its pin, who
/// reached it, and the entries it writes itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Layer {
    pub template: String,
    pub pin: LayerPin,
    pub format: TemplateFormat,
    pub reached_by: Reaches,
    pub writes: HashSet<EntryKey>,
}

impl Layer {
    pub(crate) fn key(&self) -> LayerKey {
        LayerKey::at(&self.template, &self.pin)
    }

    /// Merges another instance's walk of the same `(template, commit)` layer into this one.
    pub(crate) fn merge_from(&mut self, other: Self) {
        self.reached_by.extend(other.reached_by);
        self.writes.extend(other.writes);
    }
}

/// Who reached a layer, in the order they did, each once: a linking layer, or `None` for the
/// caller naming the template. A diamond adds to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reaches(Vec<Option<Linker>>);

impl Reaches {
    /// The reach that first brought the layer in.
    pub(crate) fn first(by: Option<Linker>) -> Self {
        Self(vec![by])
    }

    /// Records that `by` reached the layer again, unless it already had.
    pub(crate) fn again(&mut self, by: Option<Linker>) {
        if !self.0.contains(&by) {
            self.0.push(by);
        }
    }

    /// Records every reach of `other` that is not already listed.
    pub(crate) fn extend(&mut self, other: Self) {
        for reach in other.0 {
            self.again(reach);
        }
    }

    /// The linking layers among them, in the order they reached it.
    pub(crate) fn linkers(&self) -> impl Iterator<Item = &Linker> {
        self.0.iter().flatten()
    }
}

/// The template whose link brought a layer, at the pin it was read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Linker {
    pub template: String,
    pub pin: LayerPin,
}

impl Linker {
    /// The linker's own layer.
    pub(crate) fn key(&self) -> LayerKey {
        LayerKey::at(&self.template, &self.pin)
    }
}
