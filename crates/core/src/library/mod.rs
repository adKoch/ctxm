//! The library model: `template.toml`, flattening with join by link (one template or an ordered
//! list as one whole, ADR-022, with a project's own layer on top), what a template inherits
//! from (REQ-006), composing a template by link, by copy or both (ADR-017), authoring one from
//! scratch (ADR-019), template versions and how a template is named at one (REQ-010), and the
//! ports that read and write the library (ADR-003, ADR-008, ADR-011).
//! The core reads templates only through `LibraryStore`, and their releases and the library's
//! past only through `ReleaseStore`; it stores a release only through `ReleaseWriter`. An
//! adapter implements the ports. The `rendering` module fills the variables this one declares.

mod author;
mod clash;
mod copy;
mod entry;
mod error;
mod flatten;
mod flattened;
mod handle;
mod landing;
mod layer;
mod lineage;
mod manifest;
mod names;
mod opened_once;
mod overlay;
mod own;
mod paths;
mod presets;
mod reading;
mod release_plan;
mod releases;
mod status;
mod store;
mod toml_text;
mod variables;
mod version;
mod writer;

// Its test doubles are shared test support for every core test module.
#[cfg(test)]
pub(crate) mod tests;

pub use author::{
    plan_new_template, plan_template_edit, AuthorError, AuthorKind, AuthorPlan, AuthorRequest,
    AuthoredEntry, AuthoredFile, FragmentSource, PlannedEntry, WrittenFragment,
};
pub use clash::{clashes, clashes_listed, Clash, ClashEntry, ClashGroup, PlanClashes, Remedy};
pub(crate) use clash::{
    clashes_of_instances, clashes_of_plan, group_clashes, ClashContext, ClashInstance,
    PlanClashRequest,
};
pub use copy::{
    compose, compose_copy, compose_link, ComposeError, ComposeRequest, ComposeSource, CopyError,
    CopyPlan, CopyRequest, LinkRequest, NewFragment,
};
pub use error::{EntryProblem, LibraryError};
pub use flatten::{flatten, flatten_at, flatten_list, flatten_listed, FlattenedAt, Listed};
pub use flattened::{FlatEntry, Flattened, PreviewEntry};
pub use handle::Library;
pub use layer::LayerPin;
pub use lineage::{lineage, Ancestor, AncestorKind, Lineage};
pub use manifest::{FragmentItem, Item, Manifest, TemplateFormat};
pub(crate) use opened_once::OpenedOnce;
pub(crate) use own::own_entries;
pub use own::{flatten_listed_with_own, flatten_with_own, OwnLayer, OWN_LAYER};
pub use paths::{check_relative, check_storable, escaped, escaped_within, PathProblem};
pub use presets::{
    check_preset_list, check_preset_name, parse_preset_list, PresetError, PresetFile,
    PresetNameProblem, PresetScope, PresetSource, PresetSummary,
};
pub use reading::ReadFrom;
pub use release_plan::{
    plan_release, CodeMark, FileState, ReleaseChange, ReleasePlan, ReleasePlanError,
    ReleaseRequest, ReviewedFile, TemplateFile,
};
pub(crate) use releases::{full_commit_id, read_listed_once, PinOpenError};
pub use releases::{
    open_release, open_version, AllReleases, CommitPin, CommitPinRefusal, CommitProblem,
    LeftBehind, LibraryAtCommit, NameRefusal, NewRelease, OpenCommitError, PinOrigin, Release,
    ReleaseError, ReleaseStore, ReleaseWriter, Releases, TemplateName, Unfinished,
};
pub use status::{library_warnings, ChangeSinceLatest, LibraryWarning};
pub use store::{LibraryStore, StoreError};
pub(crate) use variables::problem_with;
pub use variables::{check_variable_name, VariableProblem};
pub use version::{
    ReleaseRank, ReleaseTime, TemplateReference, Version, VersionError, VersionProblem,
};
pub use writer::{LibraryWriter, WriteError};

/// Like `escaped`, but keeps line breaks and prints quotes and backslashes as they are: the
/// grammar of file content (`ctxm diff`, `ctxm draft show <file>`) and of messages that have
/// lines of their own. Public so the CLI reuses it instead of repeating it (ADR-014).
pub fn escaped_keeping_lines(text: &str) -> String {
    paths::escaped_keeping_lines(text)
}
