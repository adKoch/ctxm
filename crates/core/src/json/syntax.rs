//! A parsed JSON value that knows where it sits in its text, so a merge can change only what it
//! must and copy everything else byte for byte (ADR-020 §4).

use std::ops::Range;

use super::number::Number;

/// One value and the byte range of its text.
#[derive(Debug)]
pub(super) struct Node {
    pub span: Range<usize>,
    pub kind: Kind,
}

#[derive(Debug)]
pub(super) enum Kind {
    Object(Vec<Member>),
    Array(Vec<Node>),
    Scalar(Scalar),
}

/// A key of an object with its value; `key_span` covers the quoted key.
#[derive(Debug)]
pub(super) struct Member {
    pub key: String,
    pub key_span: Range<usize>,
    pub value: Node,
}

/// Strings are decoded and numbers normalised, so two spellings of one value compare equal.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Scalar {
    Null,
    True,
    False,
    Number(Number),
    String(String),
}

impl Node {
    /// Equal as JSON values: key order and layout do not count (ADR-020 §2).
    pub fn same_value(&self, other: &Node) -> bool {
        match (&self.kind, &other.kind) {
            (Kind::Object(members), Kind::Object(others)) => same_members(members, others),
            (Kind::Array(entries), Kind::Array(others)) => {
                entries.len() == others.len()
                    && entries
                        .iter()
                        .zip(others)
                        .all(|(one, two)| one.same_value(two))
            }
            (Kind::Scalar(scalar), Kind::Scalar(other)) => scalar == other,
            _ => false,
        }
    }

    /// The byte range of every entry: a member from its key to the end of its value.
    pub fn entry_spans(&self) -> Vec<Range<usize>> {
        match &self.kind {
            Kind::Object(members) => members
                .iter()
                .map(|member| member.key_span.start..member.value.span.end)
                .collect(),
            Kind::Array(entries) => entries.iter().map(|entry| entry.span.clone()).collect(),
            Kind::Scalar(_) => Vec::new(),
        }
    }
}

impl Member {
    pub fn find<'a>(members: &'a [Member], key: &str) -> Option<&'a Member> {
        members.iter().find(|member| member.key == key)
    }
}

fn same_members(members: &[Member], others: &[Member]) -> bool {
    members.len() == others.len()
        && members.iter().all(|member| {
            Member::find(others, &member.key)
                .is_some_and(|other| member.value.same_value(&other.value))
        })
}
