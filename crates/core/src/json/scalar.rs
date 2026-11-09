//! Reading JSON's scalars: literals, numbers and strings with their escapes (RFC 8259 §3, §6, §7).

use super::number::Number;
use super::parse::{Invalid, Parsed, Parser};
use super::syntax::Scalar;

impl Parser<'_> {
    pub(super) fn scalar(&mut self) -> Parsed<Scalar> {
        match self.peek() {
            Some(b'"') => Ok(Scalar::String(self.string()?)),
            Some(b'-' | b'0'..=b'9') => Ok(Scalar::Number(self.number()?)),
            Some(b't') => self.literal("true", Scalar::True),
            Some(b'f') => self.literal("false", Scalar::False),
            Some(b'n') => self.literal("null", Scalar::Null),
            _ => Err(Invalid),
        }
    }

    fn literal(&mut self, word: &str, scalar: Scalar) -> Parsed<Scalar> {
        if !self.text[self.at..].starts_with(word) {
            return Err(Invalid);
        }
        self.at += word.len();
        Ok(scalar)
    }

    fn number(&mut self) -> Parsed<Number> {
        let start = self.at;
        self.eat(b'-');
        if !self.eat(b'0') {
            self.digits()?;
        }
        if self.eat(b'.') {
            self.digits()?;
        }
        if self.eat(b'e') || self.eat(b'E') {
            let _signed = self.eat(b'+') || self.eat(b'-');
            self.digits()?;
        }
        Ok(Number::from_literal(&self.text[start..self.at]))
    }

    /// One or more decimal digits.
    fn digits(&mut self) -> Parsed<()> {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        match self.at > start {
            true => Ok(()),
            false => Err(Invalid),
        }
    }

    /// The decoded text of a quoted string.
    pub(super) fn string(&mut self) -> Parsed<String> {
        self.expect(b'"')?;
        let mut decoded = String::new();
        loop {
            decoded.push_str(self.plain_run());
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(decoded);
                }
                Some(b'\\') => {
                    self.at += 1;
                    decoded.push(self.escape()?);
                }
                _ => return Err(Invalid),
            }
        }
    }

    /// Characters that stand for themselves; stops at an ASCII byte, so on a character boundary.
    fn plain_run(&mut self) -> &str {
        let start = self.at;
        while matches!(self.peek(), Some(byte) if byte >= 0x20 && byte != b'"' && byte != b'\\') {
            self.at += 1;
        }
        &self.text[start..self.at]
    }

    fn escape(&mut self) -> Parsed<char> {
        let escaped = self.peek().ok_or(Invalid)?;
        self.at += 1;
        match escaped {
            b'"' | b'\\' | b'/' => Ok(char::from(escaped)),
            b'b' => Ok('\u{8}'),
            b'f' => Ok('\u{c}'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => self.unicode_escape(),
            _ => Err(Invalid),
        }
    }

    /// A `\u` escape; a surrogate pair is one character. A lone surrogate is valid JSON but no
    /// character, so it compares as U+FFFD.
    fn unicode_escape(&mut self) -> Parsed<char> {
        let first = self.hex_code()?;
        if (0xD800..0xDC00).contains(&first) && self.text[self.at..].starts_with("\\u") {
            let before = self.at;
            self.at += 2;
            let second = self.hex_code()?;
            if (0xDC00..0xE000).contains(&second) {
                return Ok(character(
                    0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00),
                ));
            }
            self.at = before;
        }
        Ok(character(first))
    }

    fn hex_code(&mut self) -> Parsed<u32> {
        let digits = self.text.get(self.at..self.at + 4).ok_or(Invalid)?;
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Invalid);
        }
        self.at += 4;
        u32::from_str_radix(digits, 16).map_err(|_| Invalid)
    }
}

fn character(code: u32) -> char {
    char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
}
