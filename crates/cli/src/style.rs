//! Colours: only on a terminal, never with `NO_COLOR` or `--porcelain` (ADR-014).

/// Paints text for one output stream, or leaves it plain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    enabled: bool,
}

impl Style {
    /// `no_color` is the `NO_COLOR` convention: set and not empty.
    pub fn for_stream(is_terminal: bool, no_color: bool, porcelain: bool) -> Self {
        Self {
            enabled: is_terminal && !no_color && !porcelain,
        }
    }

    pub fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }

    pub fn red(&self, text: &str) -> String {
        self.paint("31", text)
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.enabled {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.to_string()
        }
    }
}

#[cfg(test)]
mod tests;
