//! The lines of an update's review that name the pin each template moves from and to, as
//! `coding@2.1-b` or `nix (commit <c>)`, and mark a move to an older version `!! DOWNGRADE`
//! (REQ-010 A1.3 h): what the heading's one commit pair cannot say.

use ctxm_core::history::{AppliedTemplate, TemplatePin};
use ctxm_core::library::escaped;
use ctxm_core::update::UpdatePlan;

use super::Review;
use crate::commands::named::pin_named;
use crate::style::Style;

const INDENT: &str = "  ";

/// One template instance whose pin the update changes.
struct Moved<'a> {
    label: String,
    from: &'a TemplatePin,
    to: &'a TemplatePin,
}

/// A line per template that moves, unless the heading already tells every move: all of them
/// from one commit to another commit, the two commits it names.
pub fn lines(review: &Review, plan: &UpdatePlan, style: Style) -> Vec<String> {
    let pins = &review.pins;
    let previous = pins
        .previous
        .first()
        .expect("an update moves only a template the project had");
    let target = pins
        .target
        .first()
        .expect("the core plans only a template the project has");
    let heading = [&previous.pin, &target.pin];
    let moved = moved(review.before, &plan.history().templates);
    if moved.iter().all(|one| told_by(heading, one)) {
        return Vec::new();
    }
    moved.iter().map(|one| line(one, plan, style)).collect()
}

fn moved<'a>(before: &'a [AppliedTemplate], after: &'a [AppliedTemplate]) -> Vec<Moved<'a>> {
    let changed = |(from, to): &(&'a AppliedTemplate, &'a AppliedTemplate)| from.pin != to.pin;
    let pairs = before.iter().filter_map(|from| {
        let to = after
            .iter()
            .find(|to| to.matches_instance(&from.instance()))?;
        Some((from, to))
    });
    pairs
        .filter(changed)
        .map(|(from, to)| Moved {
            label: from.label(),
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
    let name = escaped(&one.label);
    let text = format!(
        "{INDENT}template {name}: {} -> {}",
        pin_named(&one.label, one.from),
        pin_named(&one.label, one.to)
    );
    match plan
        .downgrades()
        .iter()
        .find(|down| down.template == one.label)
    {
        Some(downgrade) => {
            style.red(&style.bold(&format!("{text}  !! {}", downgrade.name().to_uppercase())))
        }
        None => text,
    }
}
