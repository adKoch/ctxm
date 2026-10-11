//! Maps a case's `operation:` to code. The two placeholder operations only prove the harness; the
//! first format task (TSK-002) replaces them with calls into the core.

use crate::case::{Case, Outcome};

pub fn run(case: &Case) -> Result<Outcome, String> {
    match case.operation.as_str() {
        "placeholder-append" => placeholder_append(case),
        "placeholder-three-way" => placeholder_three_way(case),
        other => Err(format!("unknown operation `{other}`")),
    }
}

fn placeholder_append(case: &Case) -> Result<Outcome, String> {
    let existing = input(case, "existing")?;
    let fragment = input(case, "fragment")?;
    Ok(Outcome::Merged(format!("{existing}{fragment}")))
}

fn placeholder_three_way(case: &Case) -> Result<Outcome, String> {
    let (base, ours, theirs) = (
        input(case, "base")?,
        input(case, "ours")?,
        input(case, "theirs")?,
    );
    if ours == theirs || theirs == base {
        return Ok(Outcome::Merged(ours.to_string()));
    }
    if ours == base {
        return Ok(Outcome::Merged(theirs.to_string()));
    }
    if case.strategy.as_deref() == Some("prefer-theirs") {
        return Ok(Outcome::Merged(theirs.to_string()));
    }
    Ok(Outcome::Conflicted(format!(
        "<<<<<<< ours\n{ours}=======\n{theirs}>>>>>>> theirs\n"
    )))
}

fn input<'a>(case: &'a Case, name: &str) -> Result<&'a str, String> {
    case.inputs.get(name).map(String::as_str).ok_or_else(|| {
        format!(
            "operation `{}` needs the input file `{name}`",
            case.operation
        )
    })
}
