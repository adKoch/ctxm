use ctxm_core::apply::LineMark;
use ctxm_core::library::OWN_LAYER;
use serde_json::json;

use super::LineSource;

#[test]
fn a_template_line_names_its_template() {
    let source = LineSource::of(&LineMark::Layer("nix".to_string()));
    assert_eq!(
        serde_json::to_value(source).unwrap(),
        json!({ "origin": "template", "template": { "raw": "nix", "shown": "nix" } })
    );
}

#[test]
fn an_own_line_has_its_own_word_and_no_template_name() {
    let source = LineSource::of(&LineMark::Layer(OWN_LAYER.to_string()));
    assert_eq!(
        serde_json::to_value(source).unwrap(),
        json!({ "origin": "own" })
    );
}

#[test]
fn a_line_already_in_the_file_says_so() {
    let source = LineSource::of(&LineMark::Existing);
    assert_eq!(
        serde_json::to_value(source).unwrap(),
        json!({ "origin": "existing" })
    );
}
