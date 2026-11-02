//! The records of `template new` and `template add`: the entry `add` appended with its code
//! marks, and the library commit that holds the step.

use ctxm_core::apply::CodeRisk;

use super::record;

/// The entry `template add` appended to the template, as the plan stores it.
pub struct Added<'a> {
    pub template: &'a str,
    pub fragment: &'a str,
    pub target: &'a str,
    pub merge_type: &'a str,
    pub render: bool,
    pub executable: bool,
    pub risks: &'a [CodeRisk],
}

/// `added <fragment> <target> <merge-type> <rendered|plain> <executable|plain>`, a
/// `mark <target> <reason>` per reason it can run code, then `stored`.
pub fn added(added: &Added, commit: &str) -> Vec<String> {
    let rendering = if added.render { "rendered" } else { "plain" };
    let mode = if added.executable {
        "executable"
    } else {
        "plain"
    };
    let fields = [
        added.fragment,
        added.target,
        added.merge_type,
        rendering,
        mode,
    ];
    let mut lines = vec![record("added", &fields)];
    let marks = added.risks.iter();
    lines.extend(marks.map(|risk| record("mark", &[added.target, risk.name()])));
    lines.push(stored(added.template, "changed", commit));
    lines
}

/// `stored <template> <created|changed> <commit>`: the library commit that holds the step.
pub fn stored(template: &str, step: &str, commit: &str) -> String {
    record("stored", &[template, step, commit])
}

#[cfg(test)]
mod tests;
