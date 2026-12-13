//! REQ-011 §2: values given with one apply of the draft join the draft's for that plan.

use super::game_draft;
use crate::draft::DraftError;
use crate::library::VariableProblem;

fn given(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()));
    owned.collect()
}

/// catches: the draft's value wins over one given with the apply, an earlier given value wins
/// over a later one, or a given value drops the draft's other values.
#[test]
fn a_given_value_wins_over_the_drafts_and_a_later_one_over_an_earlier_one() {
    let values = given(&[("engine", "unity"), ("team", "core"), ("engine", "bevy")]);

    let planned = game_draft().with_given_values(&values).unwrap();

    let expected = given(&[("engine", "bevy"), ("team", "core")]);
    assert_eq!(planned.values, expected.into_iter().collect());
    assert_eq!(planned.instances, game_draft().instances);
}

/// catches: a given name no template could reach is planned, or refused as the draft's value,
/// which the draft does not hold.
#[test]
fn a_given_name_no_template_could_reach_is_refused_as_a_given_value() {
    let refused = game_draft().with_given_values(&given(&[("bad-name", "x")]));

    assert_eq!(
        refused.unwrap_err(),
        DraftError::InvalidGivenValue {
            name: "bad-name".to_string(),
            problem: VariableProblem::NotIdentifier,
        }
    );
}
