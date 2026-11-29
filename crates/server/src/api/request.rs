//! What a request carries, read into typed values; anything malformed is the contract's error
//! response, never a plain-text rejection.

use std::collections::BTreeSet;

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{FromRequest, FromRequestParts, Query, Request};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::Json;
use ctxm_core::library::escaped;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use super::ApiError;
use declared::declared_fields;

mod declared;
mod words;

/// The query parameters, raw and percent-decoded (`docs/api/README.md`, Operations). Every
/// operation reads its query through one, so a field its contract entry does not declare, or one
/// given twice, is refused before the operation runs, never ignored. The types keep
/// `deny_unknown_fields` too, so the deserializer refuses what this check would.
pub struct Params<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequestParts<S> for Params<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let declared = declared_fields::<T>();
        let fields = Query::<Vec<(String, String)>>::from_request_parts(parts, state).await;
        let Query(fields) = fields.map_err(|_| words::unreadable_value())?;
        check_declared(&fields, declared)?;
        let query = Query::<T>::from_request_parts(parts, state).await;
        query
            .map(|Query(params)| Self(params))
            .map_err(|rejection| rejected_query(rejection, declared))
    }
}

/// Refuses the first field not in `declared`, then a field given twice, in the words of `words.rs`.
fn check_declared(fields: &[(String, String)], declared: &[&str]) -> Result<(), ApiError> {
    let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
    if let Some(unknown) = names.iter().find(|name| !declared.contains(name)) {
        return Err(words::unknown_parameter(unknown));
    }
    let distinct: BTreeSet<&str> = names.iter().copied().collect();
    if distinct.len() != names.len() {
        return Err(words::repeated_parameter());
    }
    Ok(())
}

/// What the deserializer refused: a declared field left out is named, anything else is a value
/// it could not read, which is never echoed (the deserializer's own text would quote it).
fn rejected_query(rejection: QueryRejection, declared: &[&str]) -> ApiError {
    let text = rejection.body_text();
    let missing = declared
        .iter()
        .find(|field| text.ends_with(&format!("missing field `{field}`")));
    match missing {
        Some(field) => words::missing_parameter(field),
        None => words::unreadable_value(),
    }
}

/// The query of an operation whose contract entry declares no parameter: any field is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoParameters {}

/// A JSON body of the operation's request schema, unknown fields refused.
pub struct Body<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Body<T> {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        let body = Json::<T>::from_request(request, state).await;
        body.map(|Json(value)| Self(value)).map_err(malformed_body)
    }
}

fn malformed_body(rejection: JsonRejection) -> ApiError {
    match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => ApiError::too_large(),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ApiError::unsupported_media_type(),
        _ => ApiError::bad_request(escaped(&rejection.body_text())),
    }
}
