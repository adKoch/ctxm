//! The line ending a text keeps (ADR-006): inserted text takes the file's, whatever the fragment uses.

const CRLF: &str = "\r\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineEnding {
    Lf,
    CrLf,
}

impl LineEnding {
    /// The style of the first line break in `bytes`; a mixed file keeps its first one.
    pub fn of_first_break(bytes: &[u8]) -> Option<Self> {
        let at = bytes.iter().position(|&byte| byte == b'\n')?;
        let crlf = at > 0 && bytes[at - 1] == b'\r';
        Some(if crlf { Self::CrLf } else { Self::Lf })
    }

    /// The file's style; a file with no line break yet takes the fragment's, else `\n`.
    pub fn of_file_or_fragment(file: &[u8], fragment: &[u8]) -> Self {
        Self::of_first_break(file)
            .or_else(|| Self::of_first_break(fragment))
            .unwrap_or(Self::Lf)
    }

    pub fn as_bytes(self) -> &'static [u8] {
        self.as_str().as_bytes()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => CRLF,
        }
    }

    /// The break to put after `text`: a lone `\r` at its end is not a line break, but it is
    /// completed to one instead of getting a second `\r`.
    pub fn break_after(self, text: &[u8]) -> &'static str {
        match self {
            Self::CrLf if text.ends_with(b"\r") => "\n",
            _ => self.as_str(),
        }
    }

    /// Every line break of `text` written in this style.
    pub fn apply_to_str(self, text: &str) -> String {
        let written = self.apply_to_bytes(text.as_bytes());
        String::from_utf8(written).expect("only ASCII bytes change, so UTF-8 stays valid")
    }

    /// Every line break of `bytes` written in this style; other bytes are kept as they are.
    pub fn apply_to_bytes(self, bytes: &[u8]) -> Vec<u8> {
        let mut written = Vec::with_capacity(bytes.len());
        for (index, &byte) in bytes.iter().enumerate() {
            match byte {
                b'\r' if bytes.get(index + 1) == Some(&b'\n') => {}
                b'\n' => written.extend_from_slice(self.as_bytes()),
                other => written.push(other),
            }
        }
        written
    }
}
