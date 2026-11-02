//! What a template written in ctxm holds when it is saved (REQ-004): the whole template as the
//! author wants it, not a list of changes.

use std::collections::BTreeMap;

/// A template as written: its name, description, variable defaults and entries in order. For an
/// edit it is the whole template after the edit; what is not listed is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorRequest {
    pub name: String,
    /// Markdown, any number of lines; `None` means no description.
    pub description: Option<String>,
    pub variables: BTreeMap<String, String>,
    pub entries: Vec<AuthoredEntry>,
}

/// One `[[entry]]` of the template, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthoredEntry {
    /// A link to another template, such as one a composed template follows.
    Link(String),
    File(AuthoredFile),
}

/// A file the template puts into a project: where, how it merges, and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthoredFile {
    pub target: String,
    /// One of ADR-011's names; `None` means the handler default.
    pub merge_type: Option<String>,
    pub render: bool,
    pub fragment: FragmentSource,
}

/// Where the content of an entry comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FragmentSource {
    /// Content written by the author, stored as the template's own fragment at
    /// `local/fragments/<template>/<path>` (ADR-019 §1).
    Written(WrittenFragment),
    /// A fragment path (relative to `local/fragments/`) the template already uses, kept where and
    /// as it is: how an edit keeps the files of a hand-made template.
    Kept(String),
}

/// A fragment file's content as the author gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenFragment {
    /// Relative to the template's own folder.
    pub path: String,
    pub bytes: Vec<u8>,
    pub executable: bool,
}
