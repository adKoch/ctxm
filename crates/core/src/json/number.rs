//! A JSON number by its value, not its spelling: `1`, `1.0` and `10e-1` are one number. Kept as
//! decimal digits and an exponent, so large integers never lose precision as an `f64` would. The
//! exponent is itself kept as decimal digits, so one too large for 64 bits still compares exactly.

use std::cmp::Ordering;

/// `digits` has no leading or trailing zeros; zero is the empty digits, without a sign.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Number {
    negative: bool,
    digits: String,
    exponent: Integer,
}

impl Number {
    /// `literal` is a number the parser accepted (RFC 8259 §6).
    pub fn from_literal(literal: &str) -> Self {
        let (negative, unsigned) = match literal.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, literal),
        };
        let (mantissa, exponent) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
        let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let exponent = Integer::parse(exponent).minus(Integer::count(fraction.len()));
        normalised(negative, &format!("{integer}{fraction}"), exponent)
    }
}

fn normalised(negative: bool, digits: &str, exponent: Integer) -> Number {
    let significant = digits.trim_start_matches('0');
    let trimmed = significant.trim_end_matches('0');
    if trimmed.is_empty() {
        return Number {
            negative: false,
            digits: String::new(),
            exponent: Integer::ZERO,
        };
    }
    let trailing_zeros = significant.len() - trimmed.len();
    Number {
        negative,
        digits: trimmed.to_string(),
        exponent: exponent.plus(Integer::count(trailing_zeros)),
    }
}

/// A signed integer of any size, as decimal digits: `magnitude` has no leading zeros; zero is the
/// empty magnitude, without a sign.
#[derive(Debug, PartialEq, Eq)]
struct Integer {
    negative: bool,
    magnitude: String,
}

impl Integer {
    const ZERO: Integer = Integer {
        negative: false,
        magnitude: String::new(),
    };

    /// `text` is an exponent the parser accepted: an optional sign, then digits.
    fn parse(text: &str) -> Self {
        let (negative, digits) = match text.as_bytes().first() {
            Some(b'-') => (true, &text[1..]),
            Some(b'+') => (false, &text[1..]),
            _ => (false, text),
        };
        Self::signed(negative, digits.trim_start_matches('0').to_string())
    }

    fn count(count: usize) -> Self {
        Self::parse(&count.to_string())
    }

    fn signed(negative: bool, magnitude: String) -> Self {
        Self {
            negative: negative && !magnitude.is_empty(),
            magnitude,
        }
    }

    fn minus(self, other: Integer) -> Integer {
        self.plus(Self::signed(!other.negative, other.magnitude))
    }

    fn plus(self, other: Integer) -> Integer {
        if self.negative == other.negative {
            return Self::signed(self.negative, added(&self.magnitude, &other.magnitude));
        }
        let (larger, smaller) = match compared(&self.magnitude, &other.magnitude) {
            Ordering::Less => (other, self),
            _ => (self, other),
        };
        let magnitude = subtracted(&larger.magnitude, &smaller.magnitude);
        Self::signed(larger.negative, magnitude)
    }
}

/// Magnitudes without leading zeros: the longer is larger, else the digits decide.
fn compared(one: &str, two: &str) -> Ordering {
    one.len().cmp(&two.len()).then_with(|| one.cmp(two))
}

fn added(one: &str, two: &str) -> String {
    let (mut one, mut two) = (one.bytes().rev(), two.bytes().rev());
    let mut sum = Vec::new();
    let mut carry = 0;
    loop {
        let (a, b) = (one.next(), two.next());
        if a.is_none() && b.is_none() {
            break;
        }
        let total = digit(a) + digit(b) + carry;
        sum.push(b'0' + total % 10);
        carry = total / 10;
    }
    if carry > 0 {
        sum.push(b'0' + carry);
    }
    from_reversed(sum)
}

/// `larger` is at least `smaller`.
fn subtracted(larger: &str, smaller: &str) -> String {
    let mut smaller = smaller.bytes().rev();
    let mut difference = Vec::new();
    let mut borrow = 0;
    for byte in larger.bytes().rev() {
        let taken = digit(smaller.next()) + borrow;
        let minuend = byte - b'0';
        borrow = u8::from(minuend < taken);
        difference.push(b'0' + minuend + 10 * borrow - taken);
    }
    from_reversed(difference)
}

fn digit(byte: Option<u8>) -> u8 {
    byte.map_or(0, |byte| byte - b'0')
}

/// Digits written least significant first, as the column arithmetic makes them.
fn from_reversed(mut digits: Vec<u8>) -> String {
    while digits.last() == Some(&b'0') {
        digits.pop();
    }
    digits.reverse();
    String::from_utf8(digits).expect("ASCII digits")
}
