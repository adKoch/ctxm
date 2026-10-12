use super::*;

#[test]
fn a_label_shows_the_escaped_form_and_keeps_the_raw_one() {
    let label = serde_json::to_value(Label::of("game\u{a0}art\n")).expect("serialises");
    assert_eq!(label["raw"], "game\u{a0}art\n");
    assert_eq!(label["shown"], escaped("game\u{a0}art\n"));
    assert_ne!(label["shown"], label["raw"]);
}

#[test]
fn utf8_content_travels_as_text_and_other_bytes_as_base64() {
    let text = serde_json::to_value(Content::of(b"# Rules\n")).expect("serialises");
    assert_eq!(text["encoding"], "utf-8");
    assert_eq!(text["text"], "# Rules\n");
    let binary = Content::of(&[0xff, 0x00, 0x41]);
    assert_eq!(
        serde_json::to_value(&binary).expect("serialises")["encoding"],
        "base64"
    );
    assert_eq!(binary.bytes().expect("decodes"), vec![0xff, 0x00, 0x41]);
}

#[test]
fn content_that_is_not_base64_is_a_bad_request() {
    let content: Content =
        serde_json::from_str(r#"{"encoding":"base64","text":"%%%"}"#).expect("parses");
    assert_eq!(content.bytes().expect_err("refused").word, "bad-request");
}

#[test]
fn content_with_an_unknown_encoding_or_field_does_not_parse() {
    let unknown = serde_json::from_str::<Content>(r#"{"encoding":"latin-1","text":"a"}"#);
    let extra = serde_json::from_str::<Content>(r#"{"encoding":"utf-8","text":"a","x":1}"#);
    assert!(unknown.is_err());
    assert!(extra.is_err());
}
