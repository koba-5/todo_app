pub mod event_log;
pub mod user;

pub enum Error {
    NotFound(String),
    Unexpected(String),
}
