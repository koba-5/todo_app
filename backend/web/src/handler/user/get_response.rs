use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct GetResponse {
    pub(crate) name: String,
    pub(crate) email: String,
}

impl GetResponse {
    pub(crate) fn new(name: String, email: String) -> Self {
        Self { name, email }
    }
}
