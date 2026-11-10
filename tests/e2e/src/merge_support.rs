//! Helpers for the merge-type tests: every handler, a combine that may be refused, and a CLAUDE.md.

use ctxm_core::{
    Combination, FormatHandler, HandlerError, JsonHandler, MarkdownHandler, MergeType, TextHandler,
    TomlHandler, WholeFileHandler,
};

use crate::combine_text;

/// A CLAUDE.md with a nested section, to see what a merge type touches and what it leaves.
pub const CLAUDE_MD: &str = "# acme\n\nIntro.\n\n## Testing\n\nRun tests.\n\n### Slow\n\nNightly.\n\n## Style\n\nBe terse.\n";

/// Combines for the target `CLAUDE.md`; a merge type the handler lacks is the error.
pub fn try_combine(
    handler: &dyn FormatHandler,
    existing: &[u8],
    fragment: &[u8],
    merge_type: MergeType,
) -> Result<Vec<u8>, HandlerError> {
    let combination = Combination {
        target: "CLAUDE.md",
        existing,
        fragment,
        merge_type: Some(merge_type),
    };
    handler
        .combine(&combination)
        .map(|combined| combined.content)
}

pub fn every_handler() -> [&'static dyn FormatHandler; 5] {
    [
        &TextHandler,
        &MarkdownHandler,
        &TomlHandler,
        &JsonHandler,
        &WholeFileHandler,
    ]
}

pub fn markdown(existing: &str, fragment: &str, merge_type: MergeType) -> String {
    combine_text(&MarkdownHandler, existing, fragment, Some(merge_type))
}
