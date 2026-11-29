//! Which declared field a query left out, found by reading the query's own fields into the
//! parameter type with an error that keeps the field's name, so no deserializer's wording is read.

use std::fmt;

use serde::de::value::MapDeserializer;
use serde::de::{DeserializeOwned, Error};

/// The first field `T` requires that `fields` do not carry, in the order `T` reads them; none when
/// `T` is built, or fails on a value it cannot read.
pub fn first_missing_field<T: DeserializeOwned>(
    fields: &[(String, String)],
) -> Option<&'static str> {
    let reader = MapDeserializer::<_, FieldFailure>::new(fields.iter().cloned());
    match T::deserialize(reader) {
        Err(FieldFailure::Missing(field)) => Some(field),
        _ => None,
    }
}

/// Why reading a field failed: it was left out, or anything else, which is never told.
#[derive(Debug)]
enum FieldFailure {
    Missing(&'static str),
    Unreadable,
}

impl fmt::Display for FieldFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a field could not be read")
    }
}

impl std::error::Error for FieldFailure {}

impl Error for FieldFailure {
    fn custom<M: fmt::Display>(_message: M) -> Self {
        Self::Unreadable
    }

    fn missing_field(field: &'static str) -> Self {
        Self::Missing(field)
    }
}

#[cfg(test)]
mod tests;
