//! A strict JSON parser (RFC 8259) that records where each value sits. Hand-written, as no crate
//! in the workspace keeps byte positions; it is small because JSON is. A key twice in one object
//! makes the text invalid (ADR-020, Consequences).

use std::collections::HashSet;

use super::syntax::{Kind, Member, Node};

/// Deeper nesting is refused rather than risking the stack, as `serde_json` does.
const MAX_DEPTH: usize = 128;

/// The text is not valid JSON.
pub(super) struct Invalid;

pub(super) type Parsed<T> = Result<T, Invalid>;

/// The document's value, or `None` when `text` is not one valid JSON value.
pub(super) fn parse(text: &str) -> Option<Node> {
    let mut parser = Parser {
        text,
        at: 0,
        depth: 0,
    };
    parser.document().ok()
}

pub(super) struct Parser<'a> {
    pub text: &'a str,
    pub at: usize,
    depth: usize,
}

impl Parser<'_> {
    fn document(&mut self) -> Parsed<Node> {
        let node = self.value()?;
        self.skip_whitespace();
        match self.peek() {
            None => Ok(node),
            Some(_) => Err(Invalid),
        }
    }

    fn value(&mut self) -> Parsed<Node> {
        self.skip_whitespace();
        let start = self.at;
        let kind = match self.peek() {
            Some(b'{') => self.nested(Self::object)?,
            Some(b'[') => self.nested(Self::array)?,
            _ => Kind::Scalar(self.scalar()?),
        };
        Ok(Node {
            span: start..self.at,
            kind,
        })
    }

    fn nested(&mut self, container: fn(&mut Self) -> Parsed<Kind>) -> Parsed<Kind> {
        if self.depth == MAX_DEPTH {
            return Err(Invalid);
        }
        self.depth += 1;
        let kind = container(self)?;
        self.depth -= 1;
        Ok(kind)
    }

    fn object(&mut self) -> Parsed<Kind> {
        let mut members = Vec::new();
        let mut keys = HashSet::new();
        self.entries(b'{', b'}', |parser| {
            let member = parser.member()?;
            if !keys.insert(member.key.clone()) {
                return Err(Invalid);
            }
            members.push(member);
            Ok(())
        })?;
        Ok(Kind::Object(members))
    }

    fn array(&mut self) -> Parsed<Kind> {
        let mut entries = Vec::new();
        self.entries(b'[', b']', |parser| {
            entries.push(parser.value()?);
            Ok(())
        })?;
        Ok(Kind::Array(entries))
    }

    /// Reads `open`, entries separated by commas, and `close`; `entry` reads one entry.
    fn entries(
        &mut self,
        open: u8,
        close: u8,
        mut entry: impl FnMut(&mut Self) -> Parsed<()>,
    ) -> Parsed<()> {
        self.expect(open)?;
        self.skip_whitespace();
        if self.eat(close) {
            return Ok(());
        }
        loop {
            entry(self)?;
            self.skip_whitespace();
            if self.eat(close) {
                return Ok(());
            }
            self.expect(b',')?;
        }
    }

    fn member(&mut self) -> Parsed<Member> {
        self.skip_whitespace();
        let start = self.at;
        let key = self.string()?;
        let key_span = start..self.at;
        self.skip_whitespace();
        self.expect(b':')?;
        let value = self.value()?;
        Ok(Member {
            key,
            key_span,
            value,
        })
    }

    pub fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    pub fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    /// Moves past `byte` when it comes next; says whether it did.
    pub fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.at += 1;
        }
        found
    }

    pub fn expect(&mut self, byte: u8) -> Parsed<()> {
        match self.eat(byte) {
            true => Ok(()),
            false => Err(Invalid),
        }
    }
}
