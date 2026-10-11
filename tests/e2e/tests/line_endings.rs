//! Text and Markdown keep the file's own line ending (TSK-006), also across the probe matrix of file shapes.

use ctxm_core::{FormatHandler, MarkdownHandler, MergeType, TextHandler};
use ctxm_e2e::combine_bytes;

const TEXT_TYPES: [MergeType; 3] = [
    MergeType::Append,
    MergeType::Prepend,
    MergeType::AppendUnique,
];
const MARKDOWN_TYPES: [MergeType; 2] = [MergeType::MarkdownMerge, MergeType::MarkdownReplace];

fn combine(
    handler: &dyn FormatHandler,
    existing: &str,
    fragment: &str,
    merge_type: MergeType,
) -> Vec<u8> {
    combine_bytes(
        handler,
        existing.as_bytes(),
        fragment.as_bytes(),
        Some(merge_type),
    )
    .content
}

fn has_bare_lf(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .enumerate()
        .any(|(at, byte)| *byte == b'\n' && (at == 0 || bytes[at - 1] != b'\r'))
}

fn has_crlf(bytes: &[u8]) -> bool {
    bytes.windows(2).any(|pair| pair == b"\r\n")
}

fn assert_all_crlf(bytes: &[u8], what: &str) {
    assert!(
        !has_bare_lf(bytes),
        "{what}: a bare LF in {:?}",
        String::from_utf8_lossy(bytes)
    );
    assert!(
        !bytes.windows(2).any(|pair| pair == b"\r\r"),
        "{what}: \\r\\r in {bytes:?}"
    );
}

#[test]
fn text_insertions_take_a_crlf_files_ending() {
    let file = "one\r\ntwo\r\n";
    for merge_type in TEXT_TYPES {
        let result = combine(&TextHandler, file, "three\nfour\n", merge_type);
        assert_all_crlf(&result, merge_type.name());
        assert!(String::from_utf8_lossy(&result).contains("three\r\nfour\r\n"));
    }
}

#[test]
fn a_prepended_crlf_fragment_takes_an_lf_files_ending() {
    let result = combine(
        &TextHandler,
        "one\ntwo\n",
        "zero\r\nzero2\r\n",
        MergeType::Prepend,
    );
    assert_eq!(result, b"zero\nzero2\none\ntwo\n");
}

#[test]
fn markdown_insertions_take_a_crlf_files_ending() {
    let file = "# T\r\n\r\n## A\r\nx\r\n";
    let fragment = "## A\ny\n\n## B\nz\n";
    for merge_type in MARKDOWN_TYPES {
        let result = combine(&MarkdownHandler, file, fragment, merge_type);
        assert_all_crlf(&result, merge_type.name());
        assert!(String::from_utf8_lossy(&result).contains("## B\r\nz\r\n"));
    }
}

#[test]
fn a_crlf_file_without_a_final_break_gets_a_crlf_separator() {
    let result = combine(&TextHandler, "one\r\ntwo", "three\n", MergeType::Append);
    assert_eq!(result, b"one\r\ntwo\r\nthree\r\n");
}

#[test]
fn replace_keeps_the_fragment_exactly() {
    let result = combine(&TextHandler, "a\r\nb\r\n", "x\ny\n", MergeType::Replace);
    assert_eq!(result, b"x\ny\n");
}

#[test]
fn a_file_with_no_break_yet_takes_the_fragments_ending() {
    let result = combine(
        &TextHandler,
        "only line",
        "next\r\nlast\r\n",
        MergeType::Append,
    );
    assert_eq!(result, b"only line\r\nnext\r\nlast\r\n");
}

#[test]
fn append_keeps_the_files_bytes_as_a_prefix_and_prepend_as_a_suffix() {
    let shapes = [
        "a\r\nb",
        "a\nb\n",
        "a\r\nb\nc\r\n",
        "\u{feff}a\r\nb\r\n",
        "a\r\nb\r",
    ];
    for file in shapes {
        for fragment in ["x\n", "x\r\ny\r\n", "x"] {
            let appended = combine(&TextHandler, file, fragment, MergeType::Append);
            let prepended = combine(&TextHandler, file, fragment, MergeType::Prepend);
            assert!(
                appended.starts_with(file.as_bytes()),
                "append {file:?}+{fragment:?}"
            );
            let mark = if file.starts_with('\u{feff}') {
                "\u{feff}"
            } else {
                ""
            };
            let after_mark = &file.as_bytes()[mark.len()..];
            assert!(
                prepended.starts_with(mark.as_bytes()) && prepended.ends_with(after_mark),
                "prepend {file:?}+{fragment:?}"
            );
        }
    }
}

#[test]
fn a_lone_cr_at_the_end_never_becomes_cr_cr_lf() {
    for merge_type in TEXT_TYPES {
        let result = combine(&TextHandler, "a\r\nb\r", "c\r\n", merge_type);
        assert!(
            !result.windows(3).any(|triple| triple == b"\r\r\n"),
            "{merge_type}: {result:?}"
        );
    }
    for merge_type in MARKDOWN_TYPES {
        let result = combine(
            &MarkdownHandler,
            "## A\r\nx\r",
            "## A\ny\n\n## B\nz\n",
            merge_type,
        );
        assert!(
            !result.windows(3).any(|triple| triple == b"\r\r\n"),
            "{merge_type}: {result:?}"
        );
    }
}

#[test]
fn a_bom_stays_first_and_the_crlf_file_stays_crlf() {
    let file = "\u{feff}# T\r\n\r\n## A\r\nx\r\n";
    for merge_type in MARKDOWN_TYPES {
        let result = combine(
            &MarkdownHandler,
            file,
            "## A\nmore\n\n## B\nz\n",
            merge_type,
        );
        assert!(
            result.starts_with("\u{feff}# T\r\n".as_bytes()),
            "{merge_type}"
        );
        assert_all_crlf(&result, merge_type.name());
    }
}

#[test]
fn an_lf_file_stays_free_of_crlf_whatever_the_fragment_uses() {
    let crlf_fragment = "x\r\ny\r\n";
    for merge_type in TEXT_TYPES {
        let result = combine(&TextHandler, "a\nb\n", crlf_fragment, merge_type);
        assert!(!has_crlf(&result), "{merge_type}: {result:?}");
    }
    let markdown = combine(
        &MarkdownHandler,
        "## A\nx\n",
        "## A\r\ny\r\n\r\n## B\r\nz\r\n",
        MergeType::MarkdownMerge,
    );
    assert!(!has_crlf(&markdown), "{markdown:?}");
}
