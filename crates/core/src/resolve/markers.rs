//! The conflict markers an update writes (diff3 style, `plans/update-plan.md`), found again in a
//! file the user says is fixed.

#[cfg(test)]
mod tests;

/// Always a whole line.
const OPENING: &str = "<<<<<<< ours";

/// The merge writes these on their own lines (`conflict-markers.md`), but a line merely ending
/// with one still counts: files marked before TSK-041 have them glued to a side's last line
/// (`b||||||| original`), and text the user types before a marker leaves it in place.
/// The `=======` line between the sides is left out on purpose: a whole line of it is also a
/// Markdown heading underline, and a conflict always has the two trailing markers around it.
const TRAILING: [&str; 2] = ["||||||| original", ">>>>>>> theirs"];

const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

/// A marker still in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    /// Counted from 1.
    pub line: usize,
    pub text: &'static str,
}

/// The first line that is the opening marker, or that ends with a trailing one, ignoring a `\r\n`
/// line ending and a byte order mark before the first line. Works on any bytes: the markers are
/// ASCII.
pub fn find_marker(bytes: &[u8]) -> Option<Marker> {
    let bytes = bytes.strip_prefix(BYTE_ORDER_MARK).unwrap_or(bytes);
    let mut lines = bytes.split(|byte| *byte == b'\n').enumerate();
    lines.find_map(|(index, line)| {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let text = marker_in(line)?;
        Some(Marker {
            line: index + 1,
            text,
        })
    })
}

fn marker_in(line: &[u8]) -> Option<&'static str> {
    if line == OPENING.as_bytes() {
        return Some(OPENING);
    }
    let mut trailing = TRAILING.into_iter();
    trailing.find(|marker| line.ends_with(marker.as_bytes()))
}
