//! The web UI's files, from the binary itself (ADR-009; embedded by `build.rs`). The page gets
//! the contract's CSP with a new style nonce per response, written into its
//! `<meta name="ctxm-csp-nonce">` for CodeMirror (`docs/api/README.md`, Security).

use axum::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE, X_FRAME_OPTIONS};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;

use crate::secret::{random_hex, NONCE_BYTES};
use crate::state::AppState;

include!(concat!(env!("OUT_DIR"), "/web_ui.rs"));

/// What the built page holds where the server writes the nonce (`web/index.html`).
const NONCE_PLACEHOLDER: &str = "__CTXM_CSP_NONCE__";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(page))
        .route("/index.html", get(page))
        .fallback(asset)
}

pub fn is_built() -> bool {
    file("/index.html").is_some()
}

fn file(url: &str) -> Option<&'static [u8]> {
    FILES
        .iter()
        .find(|(path, _)| *path == url)
        .map(|(_, bytes)| *bytes)
}

async fn page() -> Response {
    let Some(html) = file("/index.html") else {
        return not_built();
    };
    let Some(nonce) = random_hex(NONCE_BYTES) else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "no random bytes for the page",
        )
            .into_response();
    };
    let html = String::from_utf8_lossy(html).replace(NONCE_PLACEHOLDER, &nonce);
    (page_headers(&nonce), html).into_response()
}

/// The contract's CSP with this response's nonce, and no framing.
fn page_headers(nonce: &str) -> [(HeaderName, HeaderValue); 3] {
    let policy =
        format!("default-src 'self'; style-src 'self' 'nonce-{nonce}'; frame-ancestors 'none'");
    [
        (
            CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=utf-8"),
        ),
        (CONTENT_SECURITY_POLICY, header_value(&policy)),
        (X_FRAME_OPTIONS, HeaderValue::from_static("DENY")),
    ]
}

/// Only hex and fixed text go into the policy, so it is always a valid header value.
fn header_value(text: &str) -> HeaderValue {
    HeaderValue::from_str(text).expect("the policy holds only visible ASCII")
}

fn not_built() -> Response {
    let text =
        "this ctxm was built without its web UI: run scripts/build.sh, which builds web/ first";
    (StatusCode::NOT_FOUND, text).into_response()
}

/// Any other path: a file of the built UI, read with GET.
async fn asset(method: Method, uri: Uri) -> Response {
    let found = file(uri.path()).filter(|_| method == Method::GET);
    match found {
        Some(bytes) => ([(CONTENT_TYPE, content_type(uri.path()))], bytes).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

fn content_type(path: &str) -> HeaderValue {
    let extension = path.rsplit('.').next().unwrap_or_default();
    HeaderValue::from_static(match extension {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "json" => "application/json",
        _ => "application/octet-stream",
    })
}
