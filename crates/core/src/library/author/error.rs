//! Why an authored template cannot be planned. Names are printed escaped (ADR-008).

use std::fmt;

use crate::library::paths::escaped;
use crate::library::{LibraryError, StoreError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorError {
    /// The name, an entry, a variable or a linked template is refused, or the store failed.
    Library(LibraryError),
    /// A new template's name is taken.
    TemplateExists(String),
    /// An edited template is not in the library.
    UnknownTemplate(String),
    /// An entry keeps a fragment the edited template does not use.
    NotKept { entry: String, fragment: String },
    /// A written fragment would land on a path the library uses for something it may not change: a
    /// folder, a file standing where a folder is needed, or a file the template does not use.
    FragmentExists(String),
    /// Two different contents for one written path.
    ConflictingFragment(String),
    /// One written path is a folder of another.
    OverlappingFragments { file: String, folder: String },
    /// A written fragment would change a file another template uses too.
    SharedFragment { path: String, template: String },
}

impl From<LibraryError> for AuthorError {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<StoreError> for AuthorError {
    fn from(error: StoreError) -> Self {
        Self::Library(LibraryError::Store(error))
    }
}

impl fmt::Display for AuthorError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library(error) => error.fmt(formatter),
            Self::TemplateExists(name) => {
                write!(formatter, "template `{}` already exists", escaped(name))
            }
            Self::UnknownTemplate(name) => {
                write!(formatter, "template `{}` does not exist", escaped(name))
            }
            Self::NotKept { entry, fragment } => write!(
                formatter,
                "{entry} keeps the fragment `{}`, which the template does not use",
                escaped(fragment)
            ),
            Self::FragmentExists(path) => write!(
                formatter,
                "the library already uses the fragment path `{}`",
                escaped(path)
            ),
            Self::ConflictingFragment(path) => write!(
                formatter,
                "the fragment `{}` is given two different contents",
                escaped(path)
            ),
            Self::OverlappingFragments { file, folder } => write!(
                formatter,
                "the fragment `{}` is inside the fragment `{}`; a path is a file or a folder",
                escaped(file),
                escaped(folder)
            ),
            Self::SharedFragment { path, template } => write!(
                formatter,
                "the fragment `{}` is used by template `{}` too; write the content under another \
                 path",
                escaped(path),
                escaped(template)
            ),
        }
    }
}

impl std::error::Error for AuthorError {}
