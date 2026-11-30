//! Why a query could not be read, told by structure: the query's own reader (axum's `Query`) reads
//! `T` through a wrapper whose error type keeps serde's `missing_field` call, so a required field
//! left out is named without reading any deserializer's wording. Every value is still read by that
//! reader, by its rules, so a field it reads (an `Option`, a number) cannot be taken for one it
//! cannot, and a value it cannot read wins over a missing field, as it is met first.

use std::fmt;

use serde::de::{DeserializeSeed, Error, MapAccess, Visitor};
use serde::{forward_to_deserialize_any, Deserialize, Deserializer};

/// `T` as the query's reader read it, or why it could not.
pub struct Classified<T>(pub Result<T, QueryFailure>);

/// Why a query could not be read into its parameter type.
#[derive(Debug, PartialEq)]
pub enum QueryFailure {
    /// A field the type requires was left out: its name as the type declares it.
    Missing(&'static str),
    /// Anything else, which is never told: the reader's own text would quote the value.
    Unreadable,
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Classified<T> {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        Ok(Self(T::deserialize(Structural(reader))))
    }
}

/// The query's reader, with its failures turned into `QueryFailure`.
struct Structural<D>(D);

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Structural<D> {
    type Error = QueryFailure;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, QueryFailure> {
        told(self.0.deserialize_any(Told(visitor)))
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, QueryFailure> {
        told(self.0.deserialize_map(Told(visitor)))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, QueryFailure> {
        told(self.0.deserialize_struct(name, fields, Told(visitor)))
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct enum identifier ignored_any
    }
}

/// What the type's visitor answered, or `Unreadable` for a failure of the reader itself.
fn told<T, E>(read: Result<Result<T, QueryFailure>, E>) -> Result<T, QueryFailure> {
    read.unwrap_or(Err(QueryFailure::Unreadable))
}

/// The type's visitor, handed the query's fields with errors of its own kind, its answer kept as
/// the value so the reader passes it back whole.
struct Told<V>(V);

impl<'de, V: Visitor<'de>> Visitor<'de> for Told<V> {
    type Value = Result<V::Value, QueryFailure>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.expecting(formatter)
    }

    fn visit_map<A: MapAccess<'de>>(self, fields: A) -> Result<Self::Value, A::Error> {
        Ok(self.0.visit_map(Fields(fields)))
    }
}

/// The query's fields, each key and value read by the reader; any failure is `Unreadable`.
struct Fields<A>(A);

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Fields<A> {
    type Error = QueryFailure;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, QueryFailure> {
        self.0
            .next_key_seed(seed)
            .map_err(|_| QueryFailure::Unreadable)
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(
        &mut self,
        seed: S,
    ) -> Result<S::Value, QueryFailure> {
        self.0
            .next_value_seed(seed)
            .map_err(|_| QueryFailure::Unreadable)
    }

    fn size_hint(&self) -> Option<usize> {
        self.0.size_hint()
    }
}

impl fmt::Display for QueryFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(_) => formatter.write_str("a required query field was left out"),
            Self::Unreadable => formatter.write_str("a query field could not be read"),
        }
    }
}

impl std::error::Error for QueryFailure {}

impl Error for QueryFailure {
    fn custom<M: fmt::Display>(_message: M) -> Self {
        Self::Unreadable
    }

    fn missing_field(field: &'static str) -> Self {
        Self::Missing(field)
    }
}

#[cfg(test)]
mod tests;
