//! Which template instances of a project an update moves, and to which pin (REQ-010 §2.6, A1.3,
//! A1.4; REQ-014 §3): every instance to its latest version, or one instance to its latest, to a
//! version it names, or to a library commit.

use std::collections::BTreeMap;

use crate::apply::check_value_names;
use crate::history::{load_history, read_own_layer, History, ProjectFiles, TemplateInstance};
use crate::library::{check_preset_list, read_listed_once, Library, Version};

use super::targets::choose;
use super::whole::{plan_whole, Recording, Whole};
use super::{template_names, UpdateError, UpdatePlan, UpdateRequest};

/// The pin one template instance moves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateTo {
    /// Its latest version; a template never released goes to the request's commit.
    Latest,
    /// A version it has been released at, also an older one.
    Version(Version),
    /// A library commit, named by its id (4 to 40 hex digits); the pin records the full id.
    Commit(String),
}

/// The template instances an update moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateScope {
    /// Every template instance of the project, each to its latest version (`ctxm update`).
    Every,
    /// Only the request's template instance; the others keep the pins they have.
    Only(UpdateTo),
}

/// An update request and the template instances it moves.
#[derive(Debug, Clone)]
pub struct ScopedUpdate<'a> {
    pub request: UpdateRequest<'a>,
    pub scope: UpdateScope,
    /// Ordered presets of the targeted instance; empty targets the plain instance.
    pub presets: Vec<String>,
    /// Instance-scoped variable overrides merged into the targeted instance when `scope` is
    /// `UpdateScope::Only(_)`.
    pub instance_values: BTreeMap<String, String>,
}

impl<'a> ScopedUpdate<'a> {
    /// A plain scoped update with no presets and no instance-scoped overrides.
    pub fn plain(request: UpdateRequest<'a>, scope: UpdateScope) -> Self {
        Self {
            request,
            scope,
            presets: Vec::new(),
            instance_values: BTreeMap::new(),
        }
    }

    /// The `(template, presets)` instance named by this request.
    pub fn target_instance(&self) -> TemplateInstance {
        TemplateInstance::new(self.request.template, self.presets.clone())
    }

    /// Where the project's `instance` moves to; `None` when it keeps its pin.
    pub(super) fn destination_of(&self, instance: &TemplateInstance) -> Option<UpdateTo> {
        match &self.scope {
            UpdateScope::Every => Some(UpdateTo::Latest),
            UpdateScope::Only(to) if *instance == self.target_instance() => Some(to.clone()),
            UpdateScope::Only(_) => None,
        }
    }
}

/// The plan of updating every template instance of the project that applied `request.template`,
/// each to its latest version, or the one reason it cannot be planned. Nothing is written.
pub fn plan_update(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &UpdateRequest,
) -> Result<UpdatePlan, UpdateError> {
    let scoped = ScopedUpdate::plain(*request, UpdateScope::Every);
    plan_scoped_update(library, project, &scoped)
}

/// The plan of moving the instances `scoped.scope` names. The library is opened at
/// `request.commit`; an instance pinned elsewhere is read at its own pin. Moving every instance
/// reads the store's releases once (`read_listed_once`). Nothing is written.
pub fn plan_scoped_update(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    scoped: &ScopedUpdate,
) -> Result<UpdatePlan, UpdateError> {
    match &scoped.scope {
        UpdateScope::Every => {
            read_listed_once(library, |library| plan_moves(library, project, scoped))
        }
        UpdateScope::Only(_) => plan_moves(library, project, scoped),
    }
}

fn plan_moves(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    scoped: &ScopedUpdate,
) -> Result<UpdatePlan, UpdateError> {
    if !scoped.presets.is_empty() {
        check_preset_list(&scoped.presets)?;
    }
    check_value_names(&scoped.instance_values)?;
    let before = applied_history_for(project, scoped)?;
    let chosen = choose(library, &before, scoped)?;
    let templates = template_names(&before);
    let own = read_own_layer(project, &before)?;
    let whole = Whole {
        before,
        templates,
        own: &own,
        request: &scoped.request,
        recording: Recording::Update(chosen),
    };
    Ok(plan_whole(library, project, whole)?)
}

fn applied_history_for(
    project: &dyn ProjectFiles,
    scoped: &ScopedUpdate,
) -> Result<History, UpdateError> {
    let target = scoped.target_instance();
    let Some(history) = load_history(project)? else {
        return Err(UpdateError::NotApplied(target.label()));
    };
    match &scoped.scope {
        UpdateScope::Only(_) => match history.resolve_instance(&target) {
            Ok(Some(_)) => Ok(history),
            Ok(None) => Err(UpdateError::NotApplied(target.label())),
            Err(ambiguous) => Err(UpdateError::Ambiguous(ambiguous)),
        },
        UpdateScope::Every => {
            let matched = if target.is_plain() {
                history.templates.iter().any(|t| t.name == target.template)
            } else {
                history
                    .templates
                    .iter()
                    .any(|t| t.matches_instance(&target))
            };
            match matched {
                true => Ok(history),
                false => Err(UpdateError::NotApplied(target.label())),
            }
        }
    }
}
