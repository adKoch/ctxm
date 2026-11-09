//! How a fragment is combined with an existing file: the merge-type catalogue (ADR-011).

use std::fmt;
use std::str::FromStr;

/// One named way to combine a fragment with an existing file. Each format handler supports the
/// subset that fits its format; any other merge type is an error before anything is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeType {
    Replace,
    SkipIfExists,
    Append,
    Prepend,
    AppendUnique,
    MarkdownMerge,
    MarkdownReplace,
    TomlMerge,
    TomlOverride,
    JsonMerge,
    JsonOverride,
}

const ALL: [MergeType; 11] = [
    MergeType::Replace,
    MergeType::SkipIfExists,
    MergeType::Append,
    MergeType::Prepend,
    MergeType::AppendUnique,
    MergeType::MarkdownMerge,
    MergeType::MarkdownReplace,
    MergeType::TomlMerge,
    MergeType::TomlOverride,
    MergeType::JsonMerge,
    MergeType::JsonOverride,
];

impl MergeType {
    pub fn name(self) -> &'static str {
        match self {
            MergeType::Replace => "replace",
            MergeType::SkipIfExists => "skip-if-exists",
            MergeType::Append => "append",
            MergeType::Prepend => "prepend",
            MergeType::AppendUnique => "append-unique",
            MergeType::MarkdownMerge => "markdown-merge",
            MergeType::MarkdownReplace => "markdown-replace",
            MergeType::TomlMerge => "toml-merge",
            MergeType::TomlOverride => "toml-override",
            MergeType::JsonMerge => "json-merge",
            MergeType::JsonOverride => "json-override",
        }
    }
}

impl fmt::Display for MergeType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

impl FromStr for MergeType {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        ALL.into_iter()
            .find(|merge_type| merge_type.name() == name)
            .ok_or_else(|| format!("unknown merge type `{name}`"))
    }
}
