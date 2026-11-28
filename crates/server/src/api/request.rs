//! What a request carries, read into typed values; anything malformed is the contract's error
//! response, never a plain-text rejection.

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{FromRequest, FromRequestParts, Query, Request};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::Json;
use ctxm_core::library::escaped;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use super::ApiError;

/// The query parameters, raw and percent-decoded (`docs/api/README.md`, Operations). Every
/// operation reads its query through one, of a type with `deny_unknown_fields`, so a field its
/// contract entry does not declare is refused before the operation runs, never ignored.
pub struct Params<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequestParts<S> for Params<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let query = Query::<T>::from_request_parts(parts, state).await;
        query
            .map(|Query(params)| Self(params))
            .map_err(malformed_query)
    }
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
