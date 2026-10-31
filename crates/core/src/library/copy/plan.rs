//! The result of composing a template by copy, by link or both: everything the writer has to
//! store, nothing yet stored.

use super::{ComposeRequest, ComposeSource, CopyRequest};

/// One new fragment file, at a path relative to the section's fragments (`local/fragments/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFragment {
    pub path: String,
    pub bytes: Vec<u8>,
    /// Kept from the source file: a copied hook script stays runnable.
    pub executable: bool,
}

/// A new template and the fragments it owns, to be stored as one library commit. A template
/// composed by link owns no fragment: `fragments` is empty.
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
            message: message_for("Copy", &request.sources, &request.name),
        }
    }

    /// A template that links its sources and owns nothing else.
    pub(super) fn linked(name: &str, sources: &[String], manifest: String) -> Self {
        Self {
            template: name.to_string(),
            manifest,
            fragments: Vec::new(),
            message: message_for("Link", sources, name),
        }
    }

    /// A template that follows some sources and copies others; the message says which.
    pub(super) fn composed(
        request: &ComposeRequest,
        manifest: String,
        fragments: Vec<NewFragment>,
    ) -> Self {
        Self {
            template: request.name.clone(),
            manifest,
            fragments,
            message: composed_message(request),
        }
    }
}

/// `Link …` when every source is followed, `Copy …` when every one is copied, and otherwise
/// `Link <followed> and copy <copied> …`.
fn composed_message(request: &ComposeRequest) -> String {
    let (followed, copied): (Vec<&ComposeSource>, Vec<&ComposeSource>) =
        request.sources.iter().partition(|source| source.follow);
    let names = |sources: &[&ComposeSource]| -> Vec<String> {
        sources
            .iter()
            .map(|source| source.template.clone())
            .collect()
    };
    match (followed.is_empty(), copied.is_empty()) {
        (false, true) => message_for("Link", &names(&followed), &request.name),
        (true, _) => message_for("Copy", &names(&copied), &request.name),
        (false, false) => format!(
            "Link {} and copy {} into template {}",
            names(&followed).join(", "),
            names(&copied).join(", "),
            request.name
        ),
    }
}

fn message_for(verb: &str, sources: &[String], name: &str) -> String {
    format!("{verb} {} into template {name}", sources.join(", "))
}
