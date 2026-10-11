//! Escaping of text that came from a template (ADR-014): it must not put control sequences or
//! forged lines on the user's terminal, nor break the tab-separated porcelain lines.

/// The text with control characters, tabs, line breaks, quotes, backslashes and invisible
/// Unicode characters written as escapes.
pub fn escaped(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for character in text.chars() {
        push_escaped(&mut result, character);
    }
    result
}

fn push_escaped(result: &mut String, character: char) {
    if is_invisible(character) {
        result.extend(character.escape_unicode());
    } else {
        result.extend(character.escape_debug());
    }
}

/// The characters `escape_debug` leaves alone although they hide or reorder text (Unicode
/// Cf and the line and paragraph separators); the Debug form covers control characters.
fn is_invisible(character: char) -> bool {
    matches!(
        character,
        '\u{AD}'
            | '\u{600}'..='\u{605}'
            | '\u{61C}'
            | '\u{6DD}'
            | '\u{70F}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
    )
}

#[cfg(test)]
mod tests;
