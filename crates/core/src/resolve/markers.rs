//! The conflict markers an update writes (diff3 style, `update-plan.md`), found again in a file
//! the user says is fixed.

/// The marker lines ctxm writes around a conflict. The `=======` line between the sides is left
/// out on purpose: it is also a Markdown heading underline, and a conflict always has the other
/// three, so a file without them holds no conflict ctxm marked.
const MARKERS: [&str; 3] = ["<<<<<<< ours", "||||||| original", ">>>>>>> theirs"];

const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

/// A marker line still in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    /// Counted from 1.
    pub line: usize,
    pub text: &'static str,
}

/// The first line that is exactly one of ctxm's markers, ignoring a `\r\n` line ending and a
/// byte order mark before the first line. Works on any bytes: the markers are ASCII.
pub fn find_marker(bytes: &[u8]) -> Option<Marker> {
    let bytes = bytes.strip_prefix(BYTE_ORDER_MARK).unwrap_or(bytes);
    let mut lines = bytes.split(|byte| *byte == b'\n').enumerate();
    lines.find_map(|(index, line)| {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let text = MARKERS.iter().find(|marker| marker.as_bytes() == line)?;
        Some(Marker {
            line: index + 1,
            text,
        })
    })
}
