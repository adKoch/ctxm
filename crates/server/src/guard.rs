//! What every request passes before it reaches the API or the UI (ADR-008; `docs/api/README.md`,
//! Security): the server's own `Host` and `Origin`, no CORS preflight, the start token on the
//! API, and JSON bodies of at most 16 MiB. Every response gets the headers that keep it out of
//! caches and sniffing.

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::{
    AUTHORIZATION, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, HOST, ORIGIN, REFERRER_POLICY,
    TRANSFER_ENCODING, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderValue, Method};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;

use crate::api::{self, ApiError};
use crate::secret::same_secret;
use crate::state::AppState;
use crate::web_ui;

/// The largest request body accepted.
pub const BODY_LIMIT: usize = 16 * 1024 * 1024;

/// The API under `/api/v1`, the UI's files elsewhere, both behind `guard`.
pub fn app(state: AppState) -> Router {
    Router::new()
        .nest("/api/v1", api::routes())
        .merge(web_ui::routes())
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

async fn guard(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let response = match check(&state, &request) {
        Ok(()) => next.run(request).await,
        Err(refusal) => refusal.into_response(),
    };
    with_safety_headers(response)
}

fn check(state: &AppState, request: &Request) -> Result<(), ApiError> {
    let headers = request.headers();
    check_host(headers, state.port())?;
    check_origin(headers, state.port())?;
    if request.method() == Method::OPTIONS {
        return Err(ApiError::forbidden("cross-origin requests are refused"));
    }
    if request.uri().path().starts_with("/api/") {
        check_token(headers, state.token())?;
    }
    check_body(headers)
}

/// `127.0.0.1:<port>` and `localhost:<port>`: a DNS-rebinding page comes with its own name.
fn own_hosts(port: u16) -> [String; 2] {
    [format!("127.0.0.1:{port}"), format!("localhost:{port}")]
}

fn check_host(headers: &HeaderMap, port: u16) -> Result<(), ApiError> {
    let host = text_of(headers, HOST).map(|host| host.to_ascii_lowercase());
    match host {
        Some(host) if own_hosts(port).contains(&host) => Ok(()),
        _ => Err(ApiError::forbidden("requests for another host are refused")),
    }
}

fn check_origin(headers: &HeaderMap, port: u16) -> Result<(), ApiError> {
    if !headers.contains_key(ORIGIN) {
        return Ok(());
    }
    let origin = text_of(headers, ORIGIN).map(|origin| origin.to_ascii_lowercase());
    let own = own_hosts(port).map(|host| format!("http://{host}"));
    match origin {
        Some(origin) if own.contains(&origin) => Ok(()),
        _ => Err(ApiError::forbidden(
            "requests from another origin are refused",
        )),
    }
}

fn check_token(headers: &HeaderMap, token: &str) -> Result<(), ApiError> {
    let given = text_of(headers, AUTHORIZATION).and_then(|value| value.strip_prefix("Bearer "));
    match given {
        Some(given) if same_secret(given.as_bytes(), token.as_bytes()) => Ok(()),
        _ => Err(ApiError::unauthorized()),
    }
}

/// A body must be JSON, which a plain HTML form cannot send, and at most `BODY_LIMIT`; a longer
/// body sent in chunks is stopped by `DefaultBodyLimit` when it is read.
fn check_body(headers: &HeaderMap) -> Result<(), ApiError> {
    let length = declared_length(headers);
    let has_body = headers.contains_key(TRANSFER_ENCODING) || length.is_some_and(|size| size > 0);
    if !has_body {
        return Ok(());
    }
    if !is_json(headers) {
        return Err(ApiError::unsupported_media_type());
    }
    match length {
        Some(size) if size > BODY_LIMIT => Err(ApiError::too_large()),
        _ => Ok(()),
    }
}

fn declared_length(headers: &HeaderMap) -> Option<usize> {
    text_of(headers, CONTENT_LENGTH).and_then(|length| length.trim().parse().ok())
}

fn is_json(headers: &HeaderMap) -> bool {
    let essence = text_of(headers, CONTENT_TYPE).and_then(|value| value.split(';').next());
    essence.is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"))
}

fn text_of(headers: &HeaderMap, name: axum::http::HeaderName) -> Option<&str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn with_safety_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    response
}
