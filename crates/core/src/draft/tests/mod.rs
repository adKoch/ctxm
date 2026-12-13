//! Scenarios of TSK-157: a draft stored in `.ctxm/`, on the in-memory project files; of TSK-160:
//! a draft started from a project and previewed on an in-memory library; of TSK-167: a draft
//! applied, its own layer kept.

mod applying;
mod applying_dropped;
mod applying_kept;
mod applying_refusals;
mod applying_setup;
mod given;
mod instances;
mod pinned;
mod pinned_adding;
mod pinned_started;
mod pinned_storage;
mod preview;
mod preview_clashes;
mod preview_library;
mod preview_marks;
mod refusals;
mod removal;
mod round_trip;
mod start;

use crate::draft::{compose_draft, Draft, DraftInstance, OwnFragment};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::MergeType;

/// Bytes a text round trip could change: a byte order mark, CRLF, a lone CR, no final newline.
const CLAUDE_SECTION: &[u8] = b"\xEF\xBB\xBF## Project\r\nOur rules.\r\n\rlast";

fn own(target: &str, content: &[u8]) -> OwnFragment {
    OwnFragment {
        target: target.to_string(),
        merge_type: Some(MergeType::MarkdownMerge),
        render: true,
        content: content.to_vec(),
    }
}

/// Templates in an order that is not sorted, so a round trip that sorted them would show.
fn game_draft() -> Draft {
    Draft {
        instances: vec![
            DraftInstance::plain("nix", None),
            DraftInstance::plain("game-code", None),
        ],
        values: [("engine".to_string(), "godot".to_string())].into(),
        commit: "0123abc".to_string(),
        own: vec![own("CLAUDE.md", CLAUDE_SECTION)],
    }
}

fn stored(project: &mut MemoryProject, draft: &Draft) {
    let plan = compose_draft(project, draft).unwrap();
    project.write_all(&plan).unwrap();
}

fn project_with(draft: &Draft) -> MemoryProject {
    let mut project = MemoryProject::default();
    stored(&mut project, draft);
    project
}
