use super::*;

const OLD_BINARY: &[u8] = &[0xff, 0x00, 0xfe, 0x80];
const NEW_BINARY: &[u8] = &[0x89, 0x50, 0x00, 0xc3];

fn combination(merge_type: Option<MergeType>) -> Combination<'static> {
    Combination {
        target: "logo.bin",
        existing: OLD_BINARY,
        fragment: NEW_BINARY,
        merge_type,
    }
}

#[test]
fn replace_gives_the_fragment_bytes() {
    let combined = WholeFileHandler.combine(&combination(Some(MergeType::Replace)));
    assert_eq!(combined.unwrap().content, NEW_BINARY);
}

#[test]
fn skip_if_exists_keeps_the_binary_file_and_warns() {
    let combined = WholeFileHandler
        .combine(&combination(Some(MergeType::SkipIfExists)))
        .unwrap();
    assert_eq!(combined.content, OLD_BINARY);
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn no_merge_type_never_overwrites_and_the_warning_names_the_file() {
    let combined = WholeFileHandler.combine(&combination(None)).unwrap();
    assert_eq!(combined.content, OLD_BINARY);
    assert!(combined.warnings[0].to_string().contains("logo.bin"));
}

#[test]
fn append_is_not_supported() {
    let result = WholeFileHandler.combine(&combination(Some(MergeType::Append)));
    assert!(matches!(
        result,
        Err(HandlerError::UnsupportedMergeType { .. })
    ));
}
