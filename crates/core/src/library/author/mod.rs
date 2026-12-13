//! Authoring a template in ctxm (REQ-004, ADR-019): a template written from scratch, or an edit of
//! a local one, planned as one checked change that a `LibraryWriter` stores. Pure work, no IO.
//! The page: `wiki/pages/core/library/writes/authoring.md`.

mod error;
mod format_default;
mod fragments;
mod marks;
mod overlay;
mod plan;
mod removals;
mod request;
mod resolve;
mod supported;
mod text;
mod usage;

pub use error::AuthorError;
pub use plan::{AuthorKind, AuthorPlan, PlannedEntry};
pub use request::{AuthorRequest, AuthoredEntry, AuthoredFile, FragmentSource, WrittenFragment};

use fragments::Placing;
use marks::Marking;
use overlay::PlannedStore;
use removals::Removing;
use resolve::{Resolution, Resolver};
use supported::MergeTypeCheck;
use text::Stored;
use usage::Usage;

use super::flatten::flatten;
use super::paths::check_template_name;
use super::variables::check_names;
use super::{Library, Manifest};

/// Plans a new template: refused when the name is taken or malformed, or anything it holds is.
/// Its written fragments go under `local/fragments/<name>/` on paths the library does not use.
pub fn plan_new_template(
    library: Library<'_>,
    request: &AuthorRequest,
) -> Result<AuthorPlan, AuthorError> {
    check_template_name(&request.name)?;
    if library.store.read_template(&request.name)?.is_some() {
        return Err(AuthorError::TemplateExists(request.name.clone()));
    }
    let current = Manifest::parse(&request.name, "")?;
    Planner {
        library,
        request,
        kind: AuthorKind::New,
    }
    .plan(Stored {
        text: "",
        manifest: &current,
    })
}

/// Plans an edit of the local template `request.name` to what `request` holds. Only what differs
/// is written; files of other templates and fragments outside the template's own folder stay.
pub fn plan_template_edit(
    library: Library<'_>,
    request: &AuthorRequest,
) -> Result<AuthorPlan, AuthorError> {
    check_template_name(&request.name)?;
    let Some(text) = library.store.read_template(&request.name)? else {
        return Err(AuthorError::UnknownTemplate(request.name.clone()));
    };
    let current = Manifest::parse(&request.name, &text)?;
    Planner {
        library,
        request,
        kind: AuthorKind::Edit,
    }
    .plan(Stored {
        text: &text,
        manifest: &current,
    })
}

/// A request that passed every check, with what the checks worked out.
struct Checked {
    resolution: Resolution,
    /// The template after the save.
    wanted: Manifest,
    usage: Usage,
    writes: Vec<super::NewFragment>,
    manifest: String,
}

struct Planner<'a> {
    library: Library<'a>,
    request: &'a AuthorRequest,
    kind: AuthorKind,
}

impl<'a> Planner<'a> {
    fn plan(&self, stored: Stored<'_>) -> Result<AuthorPlan, AuthorError> {
        let checked = self.check(&stored)?;
        let removals = self.removing(&stored, &checked).removals()?;
        let planned = self.planned_store(&checked.manifest, &checked.resolution);
        let entries = Marking { store: &planned }.planned(&checked.wanted.items)?;
        Ok(AuthorPlan {
            template: self.request.name.clone(),
            kind: self.kind,
            manifest_changed: self.kind == AuthorKind::New || checked.manifest != stored.text,
            entries,
            manifest: checked.manifest,
            writes: checked.writes,
            removals,
            message: plan::message_for(self.kind, &self.request.name),
        })
    }

    /// Everything refused is refused here, before anything is planned.
    fn check(&self, stored: &Stored<'_>) -> Result<Checked, AuthorError> {
        let name = self.request.name.as_str();
        check_names(name, &self.request.variables)?;
        let resolver = Resolver {
            template: name,
            current: stored.manifest,
        };
        let resolution = resolver.resolve(&self.request.entries)?;
        let wanted = self.wanted(stored.manifest, &resolution);
        let usage = Usage::read(self.library.store, name)?;
        let writes = self
            .placing(stored.manifest, &usage)
            .writes(&resolution.own)?;
        let manifest = stored.edited_to(name, &wanted)?;
        self.check_reads(&manifest, &resolution)?;
        Ok(Checked {
            resolution,
            wanted,
            usage,
            writes,
            manifest,
        })
    }

    /// The template after the save; what `forked-from`, `format`, and `presets` record stays.
    fn wanted(&self, current: &Manifest, resolution: &Resolution) -> Manifest {
        Manifest {
            format: current.format,
            description: self.request.description.clone(),
            forked_from: current.forked_from.clone(),
            variables: self.request.variables.clone(),
            presets: current.presets.clone(),
            items: resolution.items.clone(),
        }
    }

    fn placing<'b>(&'b self, current: &'b Manifest, usage: &'b Usage) -> Placing<'b> {
        Placing {
            store: self.library.store,
            kind: self.kind,
            current,
            usage,
        }
    }

    /// The saved template must flatten in the library as it will be, and each own entry's merge
    /// type be one its target's handler offers, or every apply would fail.
    fn check_reads(&self, manifest: &str, resolution: &Resolution) -> Result<(), AuthorError> {
        let planned = self.planned_store(manifest, resolution);
        flatten(self.library.over(&planned), &self.request.name)?;
        MergeTypeCheck::over(&planned, &self.request.name).check(&resolution.items)
    }

    /// The library after the save: the new `template.toml` and the written fragments.
    fn planned_store<'b>(
        &'b self,
        manifest: &'b str,
        resolution: &'b Resolution,
    ) -> PlannedStore<'b> {
        PlannedStore {
            inner: self.library.store,
            template: &self.request.name,
            manifest,
            own: &resolution.own,
        }
    }

    fn removing<'b>(&'b self, stored: &'b Stored<'_>, checked: &'b Checked) -> Removing<'b> {
        Removing {
            store: self.library.store,
            template: &self.request.name,
            current: stored.manifest,
            planned: &checked.wanted,
            usage: &checked.usage,
        }
    }
}
