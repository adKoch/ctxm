//! The words of a refused query: one line, never a value. Only a parameter name is ever shown:
//! one the contract declares as it is, one the request made up escaped, quoted and cut, so a
//! backtick, a quote or a long name cannot break or flood the line (network-security rule 3).
//! The UI's stub says the same (`web/stub/parameters.ts`); the words of an unknown `evil` and of
//! an unreadable value are the contract's `BadRequest` examples, which both sides' tests compare.

use ctxm_core::library::escaped;

use super::super::ApiError;

/// The longest an unknown parameter's name prints, its escapes counted.
const SHOWN_NAME_LENGTH: usize = 40;

pub fn unknown_parameter(name: &str) -> ApiError {
    let shown = escaped_within(name, SHOWN_NAME_LENGTH);
    ApiError::bad_request(format!("unknown query parameter \"{shown}\""))
}

pub fn repeated_parameter() -> ApiError {
    ApiError::bad_request("a query parameter is given twice".to_string())
}

/// `name` is one the contract declares, so it is shown as written.
pub fn missing_parameter(name: &str) -> ApiError {
    ApiError::bad_request(format!("missing query parameter \"{name}\""))
}

pub fn unreadable_value() -> ApiError {
    let message = "a query parameter has a value the operation cannot read";
    ApiError::bad_request(message.to_string())
}

/// The text escaped, cut with `...` where it would print more than `length` characters; an
/// escape is kept whole or left out.
fn escaped_within(text: &str, length: usize) -> String {
    let mut shown = String::new();
    let mut printed = 0;
    for character in text.chars() {
        let next = escaped(character.encode_utf8(&mut [0; 4]));
        printed += next.chars().count();
        if printed > length {
            return format!("{shown}...");
        }
        shown.push_str(&next);
    }
    shown
}

#[cfg(test)]
mod tests;
