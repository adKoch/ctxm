//! Helpers shared by the end-to-end tests. Everything goes through the public API of `ctxm-core`.

use ctxm_core::{Combination, Combined, FormatHandler, MergeOutcome, Strategy};

/// Combines `fragment` into `existing` with `strategy`.
pub fn combine_bytes(
    handler: &dyn FormatHandler,
    existing: &[u8],
    fragment: &[u8],
    strategy: Option<Strategy>,
) -> Combined {
    let combination = Combination {
        target: "target",
        existing,
        fragment,
        strategy,
    };
    handler
        .combine(&combination)
        .expect("strategy is supported")
}

/// Combines text and returns the resulting text; warnings are dropped.
pub fn combine_text(
    handler: &dyn FormatHandler,
    existing: &str,
    fragment: &str,
    strategy: Option<Strategy>,
) -> String {
    let combined = combine_bytes(handler, existing.as_bytes(), fragment.as_bytes(), strategy);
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
