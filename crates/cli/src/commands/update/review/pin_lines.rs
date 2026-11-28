//! The lines of an update's review that name the pin each template moves from and to, as
//! `coding@2.1-b` or `commit <c>`, and mark a move to an older version `!! DOWNGRADE`
//! (REQ-010 A1.3 h): what the heading's one commit pair cannot say.

use ctxm_core::history::{AppliedTemplate, TemplatePin};
use ctxm_core::library::escaped;
use ctxm_core::update::UpdatePlan;

use super::Review;
use crate::style::Style;

const INDENT: &str = "  ";

/// One template whose pin the update changes.
struct Moved<'a> {
    name: &'a str,
    from: &'a TemplatePin,
    to: &'a TemplatePin,
}

/// A line per template that moves, unless the heading already tells every move: all of them
/// from one commit to another commit, the two commits it names.
pub fn lines(review: &Review, plan: &UpdatePlan, style: Style) -> Vec<String> {
    let pins = &review.pins;
    let heading = [&pins.previous[0].pin, &pins.target[0].pin];
    let moved = moved(review.before, &plan.history().templates);
    if moved.iter().all(|one| told_by(heading, one)) {
        return Vec::new();
    }
    moved.iter().map(|one| line(one, plan, style)).collect()
}

fn moved<'a>(before: &'a [AppliedTemplate], after: &'a [AppliedTemplate]) -> Vec<Moved<'a>> {
    let changed = |(from, to): &(&'a AppliedTemplate, &'a AppliedTemplate)| from.pin != to.pin;
    let pairs = before.iter().filter_map(|from| {
        let to = after.iter().find(|to| to.name == from.name)?;
        Some((from, to))
    });
    pairs
        .filter(changed)
        .map(|(from, to)| Moved {
            name: &from.name,
            from: &from.pin,
            to: &to.pin,
        })
        .collect()
}

fn told_by([from, to]: [&TemplatePin; 2], one: &Moved) -> bool {
    matches!(
        (one.from, one.to, from, to),
        (
            TemplatePin::Commit(a),
            TemplatePin::Commit(b),
            TemplatePin::Commit(c),
            TemplatePin::Commit(d)
        ) if a == c && b == d
    )
}

fn line(one: &Moved, plan: &UpdatePlan, style: Style) -> String {
    let name = escaped(one.name);
    let text = format!(
        "{INDENT}template {name}: {} -> {}",
        pin_named(one.name, one.from),
        pin_named(one.name, one.to)
    );
    match plan
        .downgrades()
        .iter()
        .find(|down| down.template == one.name)
    {
        Some(downgrade) => {
            style.red(&style.bold(&format!("{text}  !! {}", downgrade.name().to_uppercase())))
        }
        None => text,
    }
}

/// `coding@2.1-b` for a version, `commit <c>` for a commit.
fn pin_named(name: &str, pin: &TemplatePin) -> String {
    match pin {
        TemplatePin::Version { version, .. } => format!("{}@{version}", escaped(name)),
        TemplatePin::Commit(commit) => format!("commit {}", escaped(commit)),
    }
}
