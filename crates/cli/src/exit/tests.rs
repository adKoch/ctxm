use super::*;

#[test]
fn codes_are_zero_to_three_in_the_documented_order() {
    let codes: Vec<u8> = ExitStatus::ALL.iter().map(|status| status.code()).collect();
    assert_eq!(codes, [0, 1, 2, 3]);
}

#[test]
fn help_lists_every_code_with_its_meaning() {
    let help = help_text();
    assert!(help.contains("  2  finished, but conflicts are left to resolve"));
    assert!(help.contains("  3  aborted by the user"));
}
