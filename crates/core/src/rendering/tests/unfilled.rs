//! The variables a render error names when a value is undefined: the engine names none.

use super::{context, render};

fn unfilled_of(text: &str, defaults: &[(&str, &str)]) -> Vec<String> {
    let error = render(text.as_bytes(), true, &context(defaults, &[])).unwrap_err();
    error.unfilled().to_vec()
}

/// catches: a refusal for an undefined value cannot say which variable to set.
#[test]
fn an_undefined_value_names_every_variable_nothing_fills() {
    let text = "{{ engine }} {{ team }} {{ kept }} {{ project.name }} {{ range(2) }}\n";

    assert_eq!(unfilled_of(text, &[("kept", "yes")]), ["engine", "team"]);
}

/// catches: a failure that is not an undefined value names a variable, so the unapply advice tells
/// the owner to set one that is not the problem.
#[test]
fn a_failure_other_than_an_undefined_value_names_no_variable() {
    let text = "{% if false %}{{ engine }}{% endif %}{{ \"a\" + 1 }}";

    assert_eq!(unfilled_of(text, &[]), Vec::<String>::new());
}
