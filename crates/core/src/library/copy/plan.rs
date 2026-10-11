//! The result of composing a copy: everything the writer has to store, nothing yet stored.

use super::CopyRequest;

/// One new fragment file, at a path relative to the section's fragments (`local/fragments/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFragment {
    pub path: String,
    pub bytes: Vec<u8>,
    /// Kept from the source file: a copied hook script stays runnable.
    pub executable: bool,
}

/// A new template and the fragments it owns, to be stored as one library commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyPlan {
    /// The new template's name; its `template.toml` is `manifest`.
    pub template: String,
    pub manifest: String,
    pub fragments: Vec<NewFragment>,
    /// The commit message; it names the sources.
    pub message: String,
}

impl CopyPlan {
    pub(super) fn new(
        request: &CopyRequest,
        manifest: String,
        fragments: Vec<NewFragment>,
    ) -> Self {
        Self {
            template: request.name.clone(),
            manifest,
            fragments,
            message: message_for(request),
        }
    }
}

fn message_for(request: &CopyRequest) -> String {
    format!(
        "Copy {} into template {}",
        request.sources.join(", "),
        request.name
    )
}
