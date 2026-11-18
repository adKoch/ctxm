//! One own fragment's settings as TOML, the same in `.ctxm/draft/draft.toml` and
//! `.ctxm/own.toml`: `target`, `merge_type` only when set, `render`. Contents are files of their
//! own.

use serde::{Deserialize, Serialize};

use crate::draft::OwnFragment;
use crate::MergeType;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OwnEntry {
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_type: Option<String>,
    #[serde(default)]
    pub render: bool,
}

impl From<&OwnFragment> for OwnEntry {
    fn from(fragment: &OwnFragment) -> Self {
        Self {
            target: fragment.target.clone(),
            merge_type: fragment
                .merge_type
                .map(|merge_type| merge_type.name().to_string()),
            render: fragment.render,
        }
    }
}

impl OwnEntry {
    /// The fragment these settings describe, its content empty; `Err` holds a merge type name
    /// that is not known.
    pub(crate) fn into_fragment(self) -> Result<OwnFragment, String> {
        let merge_type = match self.merge_type {
            Some(name) => Some(name.parse::<MergeType>().map_err(|_| name)?),
            None => None,
        };
        Ok(OwnFragment {
            target: self.target,
            merge_type,
            render: self.render,
            content: Vec::new(),
        })
    }
}
