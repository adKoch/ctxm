use super::*;

fn combination(strategy: Option<Strategy>) -> Combination<'static> {
    Combination {
        target: "logo.bin",
        existing: "old",
        fragment: "new",
        strategy,
    }
}

#[test]
fn replace_gives_the_fragment() {
    let combined = WholeFileHandler.combine(&combination(Some(Strategy::Replace)));
    assert_eq!(combined.unwrap().content, "new");
}

#[test]
fn skip_if_exists_keeps_the_file_and_warns() {
    let combined = WholeFileHandler
        .combine(&combination(Some(Strategy::SkipIfExists)))
        .unwrap();
    assert_eq!(combined.content, "old");
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn no_strategy_never_overwrites_and_the_warning_names_the_file() {
    let combined = WholeFileHandler.combine(&combination(None)).unwrap();
    assert_eq!(combined.content, "old");
    assert!(combined.warnings[0].to_string().contains("logo.bin"));
}

#[test]
fn append_is_not_supported() {
    let result = WholeFileHandler.combine(&combination(Some(Strategy::Append)));
    assert!(matches!(
        result,
        Err(HandlerError::UnsupportedStrategy { .. })
    ));
}
