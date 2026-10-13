//! `toml_edit` writes every line break as `\n`; the file's own endings are put back (ADR-006).
//! A file with one style gets it everywhere. In a mixed file each line kept from the file keeps its
//! own ending, and a line ctxm writes (a new key, a conflict marker) takes the file's style: the
//! style of its first line break, as in every other handler.

use diffy::{DiffOptions, Line};

use crate::line_ending::LineEnding;

const CRLF: &str = "\r\n";

pub(super) fn restore(original: &str, written: String) -> String {
    let has_crlf = original.contains(CRLF);
    let has_lf = original.replace(CRLF, "").contains('\n');
    match (has_crlf, has_lf) {
        (false, _) => written,
        (true, false) => LineEnding::CrLf.apply_to_str(&written),
        (true, true) => restore_mixed(original, &written),
    }
}

/// Aligns the written lines with the file's, both read with `\n` breaks: a line found in both keeps
/// the file's ending, any other line takes the file's style.
fn restore_mixed(original: &str, written: &str) -> String {
    let old = LineEnding::Lf.apply_to_str(original);
    let new = LineEnding::Lf.apply_to_str(written);
    // With unlimited context the patch is one hunk listing every line, or none when nothing changed.
    let patch = DiffOptions::new()
        .set_context_len(usize::MAX)
        .create_patch(&old, &new);
    if patch.hunks().is_empty() {
        return original.to_string();
    }
    let lines = patch.hunks().iter().flat_map(|hunk| hunk.lines());
    with_endings(original, lines)
}

/// The written lines (`Context` and `Insert`), each `\n` replaced by the ending it keeps or gets.
fn with_endings<'a>(original: &str, lines: impl Iterator<Item = &'a Line<'a, str>>) -> String {
    let style = LineEnding::of_first_break(original.as_bytes())
        .unwrap_or(LineEnding::Lf)
        .as_str();
    let mut endings = original.split_inclusive('\n').map(ending_of);
    let mut restored = String::with_capacity(original.len() * 2);
    for line in lines {
        match line {
            Line::Context(text) => {
                let ending = endings.next().flatten().unwrap_or(style);
                push_line(&mut restored, text, ending);
            }
            Line::Delete(_) => {
                endings.next();
            }
            Line::Insert(text) => push_line(&mut restored, text, style),
        }
    }
    restored
}

/// The line break that ends `line` in the file, `None` for a last line without one.
fn ending_of(line: &str) -> Option<&'static str> {
    if line.ends_with(CRLF) {
        Some(CRLF)
    } else if line.ends_with('\n') {
        Some("\n")
    } else {
        None
    }
}

/// `line` as `diffy` gives it, its `\n` written as `ending`.
fn push_line(restored: &mut String, line: &str, ending: &str) {
    match line.strip_suffix('\n') {
        Some(text) => {
            restored.push_str(text);
            restored.push_str(ending);
        }
        None => restored.push_str(line),
    }
}
