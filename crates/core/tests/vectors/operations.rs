//! Maps a case's `operation:` to calls into the core. Warnings are not part of a case's output;
//! unit tests of the handlers cover them.

use ctxm_core::{
    Combination, FormatHandler, MarkdownHandler, MergeOutcome, Strategy, TextHandler, TomlHandler,
    WholeFileHandler,
};

use crate::case::{Case, Outcome};

pub fn run(case: &Case) -> Result<Outcome, String> {
    match case.operation.as_str() {
        "combine-text" => combine(case, &TextHandler::new()),
        "combine-text-skip-duplicates" => combine(case, &TextHandler::skipping_duplicate_lines()),
        "combine-whole-file" => combine(case, &WholeFileHandler),
        "combine-markdown" => combine(case, &MarkdownHandler),
        "three-way-merge" => three_way_merge(case, &TextHandler::new()),
        "three-way-merge-markdown" => three_way_merge(case, &MarkdownHandler),
        "combine-toml" => combine(case, &TomlHandler::new()),
        "combine-toml-override" => combine(case, &TomlHandler::overriding()),
        "three-way-merge-toml" => three_way_merge(case, &TomlHandler::new()),
        other => Err(format!("unknown operation `{other}`")),
    }
}

fn combine(case: &Case, handler: &dyn FormatHandler) -> Result<Outcome, String> {
    let combination = Combination {
        target: "target",
        existing: input(case, "existing")?.as_bytes(),
        fragment: input(case, "fragment")?.as_bytes(),
        strategy: strategy(case)?,
    };
    let combined = handler
        .combine(&combination)
        .map_err(|error| error.to_string())?;
    let content = String::from_utf8(combined.content).map_err(|error| error.to_string())?;
    Ok(Outcome::Merged(content))
}

fn three_way_merge(case: &Case, handler: &dyn FormatHandler) -> Result<Outcome, String> {
    let (base, ours, theirs) = (
        input(case, "base")?,
        input(case, "ours")?,
        input(case, "theirs")?,
    );
    Ok(match handler.merge(base, ours, theirs) {
        MergeOutcome::Clean(merged) => Outcome::Merged(merged),
        MergeOutcome::Conflicted(marked) => Outcome::Conflicted(marked),
    })
}

fn strategy(case: &Case) -> Result<Option<Strategy>, String> {
    case.strategy.as_deref().map(str::parse).transpose()
}

fn input<'a>(case: &'a Case, name: &str) -> Result<&'a str, String> {
    case.inputs.get(name).map(String::as_str).ok_or_else(|| {
        format!(
            "operation `{}` needs the input file `{name}`",
            case.operation
        )
    })
}
