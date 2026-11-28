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

/// The query parameters, raw and percent-decoded (`docs/api/README.md`, Operations). Every
/// operation reads its query through one, so a field its contract entry does not declare, or one
/// given twice, is refused before the operation runs, never ignored. The types keep
/// `deny_unknown_fields` too, so the deserializer refuses what this check would.
pub struct Params<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequestParts<S> for Params<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let fields = Query::<Vec<(String, String)>>::from_request_parts(parts, state).await;
        let Query(fields) = fields.map_err(malformed_query)?;
        check_declared(&fields, declared_fields::<T>())?;
        let query = Query::<T>::from_request_parts(parts, state).await;
        query
            .map(|Query(params)| Self(params))
            .map_err(malformed_query)
    }
}

/// Refuses the first field not in `declared`, named escaped and its value left out, then a field
/// given twice; the same words as the UI's stub (`web/stub/parameters.ts`).
fn check_declared(fields: &[(String, String)], declared: &[&str]) -> Result<(), ApiError> {
    let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
    if let Some(unknown) = names.iter().find(|name| !declared.contains(name)) {
        let message = format!("unknown query parameter `{}`", escaped(unknown));
        return Err(ApiError::bad_request(message));
    }
    let distinct: BTreeSet<&str> = names.iter().copied().collect();
    if distinct.len() != names.len() {
        let message = "a query parameter is given twice".to_string();
        return Err(ApiError::bad_request(message));
    }
    Ok(())
}

fn malformed_query(rejection: QueryRejection) -> ApiError {
    ApiError::bad_request(escaped(&rejection.body_text()))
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
