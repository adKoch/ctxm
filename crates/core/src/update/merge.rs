//! The 3-way merge of one managed file: the stored `rendered` copy is the base, the file on disk
//! is ours, the new render is theirs (ADR-004); an unapply has the stored base as theirs
//! (`crate::unapply`). Text goes to the format handler's `merge`; conflicts are kept and marked,
//! never resolved (ADR-004).

use crate::apply::format::handler_for;
use crate::merge::MergeOutcome;

/// The file after the merge; `content` is `None` when it stays absent.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Merged {
    pub content: Option<Vec<u8>>,
    pub conflicted: bool,
}

/// The three sides of one managed file.
pub(crate) struct Sides<'a> {
    pub path: &'a str,
    pub base: &'a [u8],
    /// `None`: the user deleted the file.
    pub ours: Option<&'a [u8]>,
    pub theirs: &'a [u8],
}

pub(crate) fn merge_file(sides: &Sides) -> Merged {
    let Some(ours) = sides.ours else {
        return deleted_by_user(sides);
    };
    if ours == sides.base || ours == sides.theirs {
        return clean(sides.theirs);
    }
    if sides.theirs == sides.base {
        return clean(ours);
    }
    merge_both_changed(sides, ours)
}

/// The file stays deleted; a template change to it is a conflict (modify/delete), as the change
/// would otherwise be dropped silently.
fn deleted_by_user(sides: &Sides) -> Merged {
    Merged {
        content: None,
        conflicted: sides.theirs != sides.base,
    }
}

/// Both sides changed. A file that is not UTF-8 on every side has no lines to mark, so it stays
/// as the user has it and is recorded conflicted.
fn merge_both_changed(sides: &Sides, ours: &[u8]) -> Merged {
    let texts = (
        std::str::from_utf8(sides.base),
        std::str::from_utf8(ours),
        std::str::from_utf8(sides.theirs),
    );
    let (Ok(base), Ok(ours_text), Ok(theirs)) = texts else {
        return Merged {
            content: Some(ours.to_vec()),
            conflicted: true,
        };
    };
    let handler = handler_for(sides.path, ours, sides.theirs);
    match handler.merge(base, ours_text, theirs) {
        MergeOutcome::Clean(text) => clean(text.as_bytes()),
        MergeOutcome::Conflicted(text) => Merged {
            content: Some(text.into_bytes()),
            conflicted: true,
        },
    }
}

fn clean(bytes: &[u8]) -> Merged {
    Merged {
        content: Some(bytes.to_vec()),
        conflicted: false,
    }
}
