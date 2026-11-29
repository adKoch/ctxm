//! Which templates of a project an update moves, and to which pin (REQ-010 §2.6, A1.3, A1.4;
//! decided h, j): every template to its latest version, or one template to its latest, to a
//! version it names, or to a library commit.

use crate::history::{read_own_layer, ProjectFiles};
use crate::library::{Library, ListedOnce, Version};

use super::targets::choose;
use super::whole::{plan_whole, Recording, Whole};
use super::{applied_history, template_names, UpdateError, UpdatePlan, UpdateRequest};

/// The pin one template moves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateTo {
    /// Its latest version; a template never released goes to the request's commit.
    Latest,
    /// A version it has been released at, also an older one.
    Version(Version),
    /// A library commit, named by its id (4 to 40 hex digits); the pin records the full id.
    Commit(String),
}

/// The templates an update moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateScope {
    /// Every template of the project, each to its latest version (`ctxm update`).
    Every,
    /// Only the request's template; the others keep the pins they have.
    Only(UpdateTo),
}

/// An update request and the templates it moves.
#[derive(Debug, Clone)]
pub struct ScopedUpdate<'a> {
    pub request: UpdateRequest<'a>,
    pub scope: UpdateScope,
}

impl ScopedUpdate<'_> {
    /// Where the project's template `name` moves to; `None` when it keeps its pin.
    pub(super) fn destination_of(&self, name: &str) -> Option<UpdateTo> {
        match &self.scope {
            UpdateScope::Every => Some(UpdateTo::Latest),
            UpdateScope::Only(to) if name == self.request.template => Some(to.clone()),
            UpdateScope::Only(_) => None,
        }
    }
}

/// The plan of updating every template of the project that applied `request.template`, each to
/// its latest version, or the one reason it cannot be planned. Nothing is written: the project
/// is only read.
pub fn plan_update(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &UpdateRequest,
) -> Result<UpdatePlan, UpdateError> {
    let scoped = ScopedUpdate {
        request: *request,
        scope: UpdateScope::Every,
    };
    plan_scoped_update(library, project, &scoped)
}

/// The plan of moving the templates `scoped.scope` names. The library is opened at
/// `request.commit`; a template pinned elsewhere is read at its own pin. Moving every template
/// reads the store's releases once (`ListedOnce`). Nothing is written.
pub fn plan_scoped_update(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    scoped: &ScopedUpdate,
) -> Result<UpdatePlan, UpdateError> {
    match &scoped.scope {
        UpdateScope::Every => {
            let listed = ListedOnce::of(library.releases);
            let library = Library {
                releases: &listed,
                ..library
            };
            plan_moves(library, project, scoped)
        }
        UpdateScope::Only(_) => plan_moves(library, project, scoped),
    }
}

fn plan_moves(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    scoped: &ScopedUpdate,
) -> Result<UpdatePlan, UpdateError> {
    let request = &scoped.request;
    let before = applied_history(project, request.template)?;
    let chosen = choose(library, &before, scoped)?;
    let templates = template_names(&before);
    let own = read_own_layer(project, &before)?;
    let whole = Whole {
        before,
        templates,
        own: &own,
        request,
        recording: Recording::Update(chosen),
    };
    Ok(plan_whole(library, project, whole)?)
}
