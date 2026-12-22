pub mod event_log;
pub mod user;

pub enum Error {
    ValidationError(String),
    NotFound(String),
    Unexpected(String),
}
