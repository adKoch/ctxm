//! `toml_edit` writes every line break as `\n`; a file that used `\r\n` gets them back.

const CRLF: &str = "\r\n";

pub(super) fn restore(original: &str, written: String) -> String {
    if original.contains(CRLF) {
        written.replace(CRLF, "\n").replace('\n', CRLF)
    } else {
        written
    }
}
