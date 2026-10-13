//! An error response: `{ error, message, cli }` (`docs/api/README.md`, Errors). The word is one
//! of the contract's fixed words, the message already escaped, and `cli` always exit 1, as the
//! matching command would fail.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: StatusCode,
    pub word: &'static str,
    /// Escaped: it comes from the core's `Display` or escapes what it quotes.
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, word: &'static str, message: String) -> Self {
        Self {
            status,
            word,
            message,
        }
    }

    pub fn bad_request(message: String) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad-request", message)
    }

    pub fn unauthorized() -> Self {
        let message = "this request does not carry the token of this server's start";
        Self::new(StatusCode::UNAUTHORIZED, "unauthorized", message.into())
    }

    pub fn forbidden(message: &str) -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", message.into())
    }

    pub fn unsupported_media_type() -> Self {
        let message = "request bodies must be application/json";
        Self::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported-media-type",
            message.into(),
        )
    }

    pub fn too_large() -> Self {
        let message = "the request body is over 16 MiB";
        Self::new(StatusCode::PAYLOAD_TOO_LARGE, "too-large", message.into())
    }

    /// A request handler panicked; writes are all or nothing, so none was left half done.
    pub fn failed_inside() -> Self {
        let message = "the request failed inside the server; nothing was left half written";
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "write-failed",
            message.into(),
        )
    }
}

/// The exit code the matching command would give, and its meaning (ADR-014 section 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CliExit {
    pub code: u8,
    pub meaning: &'static str,
}

impl CliExit {
    pub const SUCCESS: Self = Self {
        code: 0,
        meaning: "success",
    };
    pub const ERROR: Self = Self {
        code: 1,
        meaning: "error",
    };
    pub const CONFLICTS_LEFT: Self = Self {
        code: 2,
        meaning: "conflicts-left",
    };

    /// 2 while a conflict is left, as `ctxm status` and `ctxm resolve` exit; else 0.
    pub fn with_conflicts(conflicted: usize) -> Self {
        if conflicted > 0 {
            Self::CONFLICTS_LEFT
        } else {
            Self::SUCCESS
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
    message: &'a str,
    cli: CliExit,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: self.word,
            message: &self.message,
            cli: CliExit::ERROR,
        };
        (self.status, Json(body)).into_response()
    }
}
