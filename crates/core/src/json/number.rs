//! A JSON number by its value, not its spelling: `1`, `1.0` and `10e-1` are one number. Kept as
//! decimal digits and an exponent, so large integers never lose precision as an `f64` would.

/// `digits` has no leading or trailing zeros; zero is the empty digits, without a sign.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Number {
    negative: bool,
    digits: String,
    exponent: i64,
}

impl Number {
    /// `literal` is a number the parser accepted (RFC 8259 §6).
    pub fn from_literal(literal: &str) -> Self {
        let (negative, unsigned) = match literal.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, literal),
        };
        let (mantissa, exponent) = split_exponent(unsigned);
        let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let exponent = exponent.saturating_sub(fraction.len() as i64);
        normalised(negative, format!("{integer}{fraction}"), exponent)
    }
}

fn split_exponent(unsigned: &str) -> (&str, i64) {
    match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent_value(exponent)),
        None => (unsigned, 0),
    }
}

/// An exponent too large for `i64` saturates: such numbers are equal only to themselves anyway.
fn exponent_value(exponent: &str) -> i64 {
    let exponent = exponent.strip_prefix('+').unwrap_or(exponent);
    exponent.parse().unwrap_or(if exponent.starts_with('-') {
        i64::MIN / 2
    } else {
        i64::MAX / 2
    })
}

fn normalised(negative: bool, digits: String, exponent: i64) -> Number {
    let significant = digits.trim_start_matches('0');
    let trimmed = significant.trim_end_matches('0');
    if trimmed.is_empty() {
        return Number {
            negative: false,
            digits: String::new(),
            exponent: 0,
        };
    }
    let trailing_zeros = (significant.len() - trimmed.len()) as i64;
    Number {
        negative,
        digits: trimmed.to_string(),
        exponent: exponent.saturating_add(trailing_zeros),
    }
}
