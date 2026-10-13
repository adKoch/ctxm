//! Finding the markers ctxm writes, and only those.

use super::find_marker;

fn found(text: &str) -> Option<(usize, &'static str)> {
    find_marker(text.as_bytes()).map(|marker| (marker.line, marker.text))
}

#[test]
fn each_marker_ctxm_writes_is_found_on_its_line() {
    let marked =
        "# Rules\n<<<<<<< ours\nmake\n||||||| original\ncargo\n=======\nnix\n>>>>>>> theirs\n";

    assert_eq!(found(marked), Some((2, "<<<<<<< ours")));
    assert_eq!(
        found("a\n||||||| original\n"),
        Some((2, "||||||| original"))
    );
    assert_eq!(
        found("a\r\nb\r\n>>>>>>> theirs\r\n"),
        Some((3, ">>>>>>> theirs"))
    );
    assert_eq!(found("\u{feff}<<<<<<< ours\n"), Some((1, "<<<<<<< ours")));
}

/// Markers in a CRLF file end in CRLF since TSK-048; files marked before have LF markers between
/// CRLF lines. Each marker left alone is found on its line.
#[test]
fn crlf_markers_and_earlier_lf_markers_in_a_crlf_file_are_found() {
    let crlf =
        "a\r\n<<<<<<< ours\r\nb\r\n||||||| original\r\nc\r\n=======\r\nd\r\n>>>>>>> theirs\r\n";
    let lf_in_crlf =
        "a\r\n<<<<<<< ours\nb\r\n||||||| original\nc\r\n=======\nd\r\n>>>>>>> theirs\n";
    for marked in [crlf, lf_in_crlf] {
        let lines: Vec<&str> = marked.split_inclusive('\n').collect();
        let without = |gone: &[usize]| -> String {
            let kept = lines.iter().enumerate();
            let kept = kept.filter(|(index, _)| !gone.contains(index));
            kept.map(|(_, line)| *line).collect()
        };

        assert_eq!(found(marked), Some((2, "<<<<<<< ours")), "{marked:?}");
        assert_eq!(found(&without(&[1])), Some((3, "||||||| original")));
        assert_eq!(found(&without(&[1, 3])), Some((6, ">>>>>>> theirs")));
    }
}

/// `diffy::merge("a\nc", "a\nb", "a\nd")` marks a conflict at the end of files without a final
/// newline as `a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n`.
#[test]
fn trailing_markers_glued_to_text_without_a_final_newline_are_found() {
    let opening_removed = "a\nb||||||| original\nc=======\nd>>>>>>> theirs\n";

    assert_eq!(found(opening_removed), Some((2, "||||||| original")));
    assert_eq!(found("a\nd>>>>>>> theirs\n"), Some((2, ">>>>>>> theirs")));
}

#[test]
fn lines_that_only_look_like_markers_are_not_markers() {
    let clean = [
        "Title\n=======\n",
        "<<<<<<< HEAD\n",
        " <<<<<<< ours\n",
        "<<<<<<< ours \n",
        "x<<<<<<< ours\n",
        ">>>>>>> theirs-and-more\n",
        "||||||| original \n",
        "",
    ];
    for text in clean {
        assert_eq!(find_marker(text.as_bytes()), None, "{text:?}");
    }
}

#[test]
fn markers_are_found_in_bytes_that_are_not_utf8() {
    let bytes = b"\xff\xfe\n<<<<<<< ours\n";

    assert_eq!(find_marker(bytes).map(|marker| marker.line), Some(2));
}
