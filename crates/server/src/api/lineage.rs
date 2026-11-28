//! What a template inherits from (REQ-006): `library::lineage` as `listTemplates` and
//! `getTemplate` answer it, for a template read now or at one of its versions alike.

use ctxm_core::library::{lineage, Ancestor, AncestorKind, Library, Manifest};
use serde::Serialize;

use super::text::Label;
use super::{refusal, ApiError};

#[derive(Serialize)]
pub(super) struct LineageAnswer {
    ancestors: Vec<AncestorAnswer>,
    problem: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AncestorAnswer {
    #[serde(flatten)]
    kind: KindAnswer,
    template: Label,
    in_library: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum KindAnswer {
    Direct,
    Indirect { via: Label },
    Forked { commit: Option<Label> },
}

/// A broken link or a cycle is the answer's `problem`, never a refusal.
pub(super) fn lineage_answer(
    library: Library<'_>,
    name: &str,
    manifest: &Manifest,
) -> Result<LineageAnswer, ApiError> {
    let found = lineage(library, name, manifest).map_err(refusal::store)?;
    Ok(LineageAnswer {
        ancestors: found.ancestors.iter().map(ancestor_answer).collect(),
        problem: found.problem.map(|problem| problem.to_string()),
    })
}

fn ancestor_answer(ancestor: &Ancestor) -> AncestorAnswer {
    let kind = match &ancestor.kind {
        AncestorKind::Direct => KindAnswer::Direct,
        AncestorKind::Indirect { via } => KindAnswer::Indirect {
            via: Label::of(via),
        },
        AncestorKind::Forked { commit } => KindAnswer::Forked {
            commit: commit.as_deref().map(Label::of),
        },
    };
    AncestorAnswer {
        kind,
        template: Label::of(&ancestor.template),
        in_library: ancestor.in_library,
    }
}
