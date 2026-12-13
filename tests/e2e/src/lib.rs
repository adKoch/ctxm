//! Helpers shared by the end-to-end tests: sandboxes around the `ctxm` binary, and libraries and
//! projects built with `git2` and the public API of `ctxm-core`.

pub mod apply_sandbox;
pub mod claude_library;
pub mod cli_sandbox;
pub mod copy_support;
pub mod draft_sandbox;
pub mod expected_runs;
pub mod json_sandbox;
pub mod legacy_sandbox;
pub mod library_repo;
pub mod lock_pins;
pub mod managed_project;
pub mod merge_support;
pub mod object_ids;
pub mod planted_run;
pub mod presets_sandbox;
pub mod release_tags;
pub mod release_writing;
pub mod released_templates;
pub mod rendering_support;
pub mod served_machine;
pub mod server_sandbox;
pub mod two_versions;
pub mod unapply_sandbox;
pub mod unread_clashes;
pub mod unreleased_at_head;
pub mod update_all_sandbox;
pub mod update_pins_sandbox;
pub mod update_sandbox;

use ctxm_core::{Combination, Combined, FormatHandler, MergeOutcome, MergeType};

/// Combines `fragment` into `existing` with `merge_type`.
pub fn combine_bytes(
    handler: &dyn FormatHandler,
    existing: &[u8],
    fragment: &[u8],
    merge_type: Option<MergeType>,
) -> Combined {
    let combination = Combination {
        target: "target",
        existing,
        fragment,
        merge_type,
    };
    handler
        .combine(&combination)
        .expect("merge_type is supported")
}

/// Combines text and returns the resulting text; warnings are dropped.
pub fn combine_text(
    handler: &dyn FormatHandler,
    existing: &str,
    fragment: &str,
    merge_type: Option<MergeType>,
) -> String {
    let combined = combine_bytes(
        handler,
        existing.as_bytes(),
        fragment.as_bytes(),
        merge_type,
    );
    content_of(&combined)
}

pub fn content_of(combined: &Combined) -> String {
    String::from_utf8(combined.content.clone()).expect("result is UTF-8")
}

/// The merged text of a clean 3-way merge; fails the test on a conflict.
pub fn clean(outcome: MergeOutcome) -> String {
    match outcome {
        MergeOutcome::Clean(text) => text,
        MergeOutcome::Conflicted(text) => panic!("unexpected conflict:\n{text}"),
    }
}

/// The marked text of a conflicted 3-way merge; fails the test when it merged cleanly.
pub fn conflicted(outcome: MergeOutcome) -> String {
    match outcome {
        MergeOutcome::Conflicted(text) => text,
        MergeOutcome::Clean(text) => panic!("expected a conflict, merged silently to:\n{text}"),
    }
}

/// Counts the occurrences of `needle` in `haystack`.
pub fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}
