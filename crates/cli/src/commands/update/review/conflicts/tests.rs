use super::*;

#[test]
fn the_resolve_hint_says_it_for_one_file_and_them_for_several() {
    let one = Conflicts {
        line: "1 file left with conflicts: a.md.".to_string(),
        one: true,
    };
    assert!(one.with_resolve_hint().contains(" Edit it, then"));
    let two = Conflicts {
        line: "2 files left with conflicts: a.md, b.md.".to_string(),
        one: false,
    };
    assert!(two.with_resolve_hint().contains(" Edit them, then"));
}
