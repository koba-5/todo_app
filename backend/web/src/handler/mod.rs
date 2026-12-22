use crate::model;
use crate::model::Error::{NotFound, Unexpected, ValidationError};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

pub(crate) mod event_log;
pub(crate) mod user;

pub(crate) enum Error {
    BadRequest(String),
    NotFound(String),
    InternalServerError(String),
}

impl Error {
    pub(super) fn info(self) -> (StatusCode, String) {
        match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            Self::InternalServerError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        }
    }
}

impl From<model::Error> for Error {
    fn from(e: model::Error) -> Self {
        match e {
            ValidationError(msg) => Self::BadRequest(msg),
            NotFound(msg) => Self::NotFound(msg),
            Unexpected(_) => Self::InternalServerError("想定外エラー".to_string()),
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        self.info().into_response()
    }
}
