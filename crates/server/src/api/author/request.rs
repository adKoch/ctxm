//! The body of `createTemplate` and `saveTemplate`: the whole template after the save (REQ-004,
//! ADR-019), read into the core's `AuthorRequest`. A malformed body is `bad-request`; content for
//! a denylisted path is never accepted (`docs/api/README.md`, Denylist).

use std::collections::BTreeMap;

use ctxm_core::library::{
    escaped, AuthorRequest, AuthoredEntry, AuthoredFile, FragmentSource, WrittenFragment,
};
use serde::Deserialize;

use super::super::text::Content;
use super::super::{refusal, ApiError};
use crate::denylist::is_denied;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AuthorBody {
    name: String,
    read_at: String,
    #[serde(default)]
    description: Option<String>,
    variables: Vec<VariableBody>,
    entries: Vec<EntryBody>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VariableBody {
    name: String,
    value: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum EntryBody {
    Link(LinkBody),
    Written(WrittenBody),
    Kept(KeptBody),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkBody {
    template: String,
}

/// Content the author gives, stored under the template's own folder at `path` (ADR-019 §1).
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct WrittenBody {
    path: String,
    content: Content,
    executable: bool,
    target: String,
    #[serde(default)]
    merge_type: Option<String>,
    render: bool,
}

/// A fragment the edited template already uses, left where and as it is.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct KeptBody {
    fragment: String,
    target: String,
    #[serde(default)]
    merge_type: Option<String>,
    render: bool,
}

/// A save as the core plans it, and the library commit the page read it at.
pub struct Authoring {
    pub request: AuthorRequest,
    pub read_at: String,
}

impl AuthorBody {
    pub fn authoring(self) -> Result<Authoring, ApiError> {
        let entries = self.entries.into_iter().map(EntryBody::authored);
        let request = AuthorRequest {
            name: self.name,
            description: self.description,
            variables: defaults(self.variables)?,
            entries: entries.collect::<Result<_, _>>()?,
        };
        Ok(Authoring {
            request,
            read_at: self.read_at,
        })
    }
}

/// A variable named twice is a malformed body, not a choice the server makes.
fn defaults(variables: Vec<VariableBody>) -> Result<BTreeMap<String, String>, ApiError> {
    let mut defaults = BTreeMap::new();
    for variable in variables {
        if defaults.contains_key(&variable.name) {
            return Err(variable_twice(&variable.name));
        }
        defaults.insert(variable.name, variable.value);
    }
    Ok(defaults)
}

fn variable_twice(name: &str) -> ApiError {
    ApiError::bad_request(format!("the variable `{}` is given twice", escaped(name)))
}

impl EntryBody {
    fn authored(self) -> Result<AuthoredEntry, ApiError> {
        match self {
            Self::Link(link) => Ok(AuthoredEntry::Link(link.template)),
            Self::Written(written) => written.authored(),
            Self::Kept(kept) => Ok(kept.authored()),
        }
    }
}

impl WrittenBody {
    fn authored(self) -> Result<AuthoredEntry, ApiError> {
        let fragment = WrittenFragment {
            path: self.path,
            bytes: self.content.bytes()?,
            executable: self.executable,
        };
        Ok(AuthoredEntry::File(AuthoredFile {
            target: self.target,
            merge_type: self.merge_type,
            render: self.render,
            fragment: FragmentSource::Written(fragment),
        }))
    }
}

impl KeptBody {
    fn authored(self) -> AuthoredEntry {
        AuthoredEntry::File(AuthoredFile {
            target: self.target,
            merge_type: self.merge_type,
            render: self.render,
            fragment: FragmentSource::Kept(self.fragment),
        })
    }
}

/// Written content whose fragment path or target is denylisted is refused before the library is
/// read; a kept fragment carries no content, so it may be denylisted.
pub fn check_denied(request: &AuthorRequest) -> Result<(), ApiError> {
    let mut written = request.entries.iter().filter_map(written_paths).flatten();
    match written.find(|path| is_denied(path)) {
        Some(path) => Err(refusal::denied_path(path)),
        None => Ok(()),
    }
}

/// The fragment path and the target of an entry with written content.
fn written_paths(entry: &AuthoredEntry) -> Option<[&String; 2]> {
    let AuthoredEntry::File(file) = entry else {
        return None;
    };
    match &file.fragment {
        FragmentSource::Written(written) => Some([&written.path, &file.target]),
        FragmentSource::Kept(_) => None,
    }
}
