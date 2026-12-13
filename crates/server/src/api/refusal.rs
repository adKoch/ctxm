//! The core's and the adapters' errors as API errors: each gets the contract's word and status
//! (`docs/api/README.md`, Errors) and keeps the core's message, which is already escaped.

use axum::http::StatusCode;
use ctxm_core::draft::{DraftError, PreviewError};
use ctxm_core::history::HistoryError;
use ctxm_core::library::{
    escaped, AuthorError, ComposeError, CopyError, LibraryError, StoreError, VersionError,
    WriteError,
};
use ctxm_core::resolve::ResolveError;
use ctxm_core::update::UpdateError;
use ctxm_library_git::OpenError;

use super::ApiError;

const CONFLICT: StatusCode = StatusCode::CONFLICT;
const NOT_FOUND: StatusCode = StatusCode::NOT_FOUND;
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;
const SERVER: StatusCode = StatusCode::INTERNAL_SERVER_ERROR;

pub fn library(error: LibraryError) -> ApiError {
    let message = error.to_string();
    match error {
        // A recorded pin the library cannot open was the store's failure until it named its
        // template; its word stays, so no operation of the contract answers differently. A pin
        // asked for now is the same variant, but no route that maps here opens a pin: the update
        // and the draft preview, which do, refuse every pin as a plan (`update`, `preview`).
        LibraryError::Store(_) | LibraryError::CommitPin(_) => {
            ApiError::new(SERVER, "library-unreadable", message)
        }
        LibraryError::InvalidName { .. } => {
            ApiError::new(StatusCode::BAD_REQUEST, "invalid-name", message)
        }
        LibraryError::UnknownTemplate {
            linked_from: None, ..
        } => ApiError::new(NOT_FOUND, "template-not-found", message),
        LibraryError::UnknownVersion {
            linked_from: None, ..
        } => ApiError::new(NOT_FOUND, "version-not-found", message),
        _ => ApiError::new(UNPROCESSABLE, "library-error", message),
    }
}

pub fn store(error: StoreError) -> ApiError {
    library(LibraryError::Store(error))
}

/// A version a request names that the grammar refuses: malformed, as a name is, before the
/// library is read (REQ-010 A1.1).
pub fn version(error: VersionError) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        "invalid-version",
        error.to_string(),
    )
}

pub fn opening(error: OpenError) -> ApiError {
    ApiError::new(SERVER, "library-unreadable", error.to_string())
}

// One match over every variant reads better than splitting it (clean-code, Exceptions).
pub fn copy(error: CopyError) -> ApiError {
    let message = error.to_string();
    match error {
        CopyError::Library(error) => library(error),
        CopyError::NoSources => ApiError::new(StatusCode::BAD_REQUEST, "no-sources", message),
        CopyError::DuplicateSource(_) => {
            ApiError::new(StatusCode::BAD_REQUEST, "duplicate-source", message)
        }
        CopyError::TemplateExists(_) => ApiError::new(CONFLICT, "template-exists", message),
        CopyError::FragmentExists(_) => ApiError::new(CONFLICT, "fragment-exists", message),
        CopyError::ConflictingFragment(_) => {
            ApiError::new(CONFLICT, "conflicting-fragment", message)
        }
        CopyError::NothingToCopy(_) => ApiError::new(UNPROCESSABLE, "nothing-to-copy", message),
    }
}

/// A clash between a copied and a followed source is a state of the sources the request cannot
/// be composed from, as two different contents for one copied path are (ADR-017).
pub fn compose(error: ComposeError) -> ApiError {
    let message = error.to_string();
    match error {
        ComposeError::Refused(error) => copy(error),
        ComposeError::VariableClash { .. } => ApiError::new(CONFLICT, "variable-clash", message),
        ComposeError::EntryClash { .. } => ApiError::new(CONFLICT, "entry-clash", message),
    }
}

/// An authored template the core will not plan (ADR-019). A kept fragment the template does not
/// use, one written path inside another, and a file another template uses are states of the
/// library the request does not fit, as a taken name is.
// One match over every variant reads better than splitting it (clean-code, Exceptions).
pub fn authoring(error: AuthorError) -> ApiError {
    let message = error.to_string();
    match error {
        AuthorError::Library(error) => library(error),
        AuthorError::TemplateExists(_) => ApiError::new(CONFLICT, "template-exists", message),
        AuthorError::UnknownTemplate(_) => ApiError::new(NOT_FOUND, "template-not-found", message),
        AuthorError::NotKept { .. } => ApiError::new(CONFLICT, "not-kept", message),
        AuthorError::FragmentExists(_) => ApiError::new(CONFLICT, "fragment-exists", message),
        AuthorError::ConflictingFragment(_) => {
            ApiError::new(CONFLICT, "conflicting-fragment", message)
        }
        AuthorError::OverlappingFragments { .. } => {
            ApiError::new(CONFLICT, "overlapping-fragments", message)
        }
        AuthorError::SharedFragment { .. } => ApiError::new(CONFLICT, "shared-fragment", message),
    }
}

// One match over every variant reads better than splitting it (clean-code, Exceptions).
pub fn writing(error: WriteError) -> ApiError {
    let message = error.to_string();
    match error {
        WriteError::Occupied(_) => ApiError::new(CONFLICT, "occupied", message),
        WriteError::DetachedHead => ApiError::new(CONFLICT, "detached-head", message),
        WriteError::Stale { .. } => ApiError::new(CONFLICT, "library-changed", message),
        WriteError::UnknownTemplate(_) => ApiError::new(NOT_FOUND, "template-not-found", message),
        WriteError::Unsaved(_) => ApiError::new(CONFLICT, "unsaved-changes", message),
        WriteError::Template(error) => library(error),
        WriteError::Failed(_) => ApiError::new(SERVER, "write-failed", message),
    }
}

pub fn history(error: HistoryError) -> ApiError {
    ApiError::new(SERVER, "history-broken", error.to_string())
}

// One match over every variant reads better than splitting it (clean-code, Exceptions).
pub fn resolve(error: ResolveError) -> ApiError {
    let message = error.to_string();
    match error {
        ResolveError::NotManaged => ApiError::new(CONFLICT, "not-managed", message),
        ResolveError::NotListed(_) => ApiError::new(NOT_FOUND, "not-listed", message),
        ResolveError::NotConflicted(_) => ApiError::new(CONFLICT, "not-conflicted", message),
        ResolveError::MarkersLeft { .. } => ApiError::new(CONFLICT, "markers-left", message),
        ResolveError::Unreadable(_) => ApiError::new(CONFLICT, "unreadable", message),
        ResolveError::History(error) => history(error),
    }
}

/// An update that cannot be planned, as `ctxm update --dry-run` refuses it: a recorded version
/// whose release moved or is gone (`Pin`), a template not applied, a plan that fails (`Plan`),
/// a commit pin the library cannot open among them (`LibraryError::CommitPin`). Each variant is
/// named, so a new one fails to build here until it has its word.
pub fn update(error: UpdateError) -> ApiError {
    match &error {
        UpdateError::Pin(_)
        | UpdateError::NotApplied(_)
        | UpdateError::Ambiguous(_)
        | UpdateError::Plan(_) => plan_refused(error.to_string()),
    }
}

/// A project state the update or the draft cannot be planned from.
pub fn plan_refused(message: String) -> ApiError {
    ApiError::new(UNPROCESSABLE, "plan-refused", message)
}

/// A stored draft that does not read, or breaks a rule a draft is held to: a state of the
/// project the preview cannot plan from, as `ctxm draft show` refuses it.
pub fn draft(error: DraftError) -> ApiError {
    ApiError::new(CONFLICT, "draft-unreadable", error.to_string())
}

/// A draft that cannot be previewed: unreadable (a pin the draft does not hold, a refused pin, a
/// format it cannot read), without templates, or not planned (a template never released, a pin
/// whose commit the library lacks or whose release moved, as `ctxm draft show` refuses it). Each
/// variant is named, so a new one fails to build here until it has its word.
pub fn preview(error: PreviewError) -> ApiError {
    match error {
        PreviewError::Draft(error) => draft(error),
        PreviewError::NoTemplate | PreviewError::Plan(_) => plan_refused(error.to_string()),
    }
}

/// A denylisted path's content is never sent or accepted (`docs/api/README.md`, Denylist).
pub fn denied_path(path: &str) -> ApiError {
    let message = format!(
        "`{}` is on the denylist; use the ctxm command line for it",
        escaped(path)
    );
    ApiError::new(StatusCode::FORBIDDEN, "denied-path", message)
}

pub fn not_listed(message: String) -> ApiError {
    ApiError::new(NOT_FOUND, "not-listed", message)
}
