use super::*;

// catches: an answer other than `y` or `yes` (a typo, `yy`, a language word) counted as agreement
// before a write.
#[test]
fn only_y_or_yes_agrees_and_d_asks_for_the_diff() {
    assert_eq!(answer(Some("y")), Answer::Yes);
    assert_eq!(answer(Some(" YES \r")), Answer::Yes);
    assert_eq!(answer(Some("d")), Answer::ShowDiff);
    for other in ["", "n", "no", "yy", "ja", "diff"] {
        assert_eq!(answer(Some(other)), Answer::No, "{other:?}");
    }
    assert_eq!(answer(None), Answer::No);
}
